//! Maintenance, monitoring and extensions.

#[allow(clippy::wildcard_imports)] // one module, split over files
use super::*;

impl HyperspaceService {
    pub(super) async fn monitor(
        &self,
        _request: Request<MonitorRequest>,
    ) -> Result<Response<<Self as Database>::MonitorStream>, Status> {
        // Monitor aggregates global statistics.
        let (tx, rx) = mpsc::channel(4);
        let manager = self.manager.clone();

        tokio::spawn(async move {
            let mut prev_ops = manager.total_ops();
            let mut prev_at = std::time::Instant::now();
            loop {
                // Aggregate stats
                // Use list_all for global stats
                let collections = manager.list_active_collections();
                let mut total_count = 0usize;
                let mut total_mem_bytes = 0u64;

                for (_, c) in &collections {
                    {
                        total_count += c.count();
                        let usage = c.get_usage();
                        let (_, _, graph_bytes) = c.graph_stats();
                        total_mem_bytes = total_mem_bytes
                            .saturating_add(usage.ram_usage_bytes)
                            .saturating_add(graph_bytes as u64);
                    }
                }

                let now_ops = manager.total_ops();
                let elapsed = prev_at.elapsed().as_secs_f64();
                let delta_ops = now_ops.saturating_sub(prev_ops);
                let qps = manager::CollectionManager::compute_qps(delta_ops, elapsed);
                prev_ops = now_ops;
                prev_at = std::time::Instant::now();

                let stats = SystemStats {
                    total_collections: collections.len() as u64,
                    total_vectors: total_count as u64,
                    total_memory_mb: total_mem_bytes as f64 / (1024.0 * 1024.0),
                    qps,
                };

                if tx.send(Ok(stats)).await.is_err() {
                    break;
                }
                tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
            }
        });
        Ok(Response::new(ReceiverStream::new(rx)))
    }

    pub(super) async fn trigger_snapshot(
        &self,
        _request: Request<hyperspace_proto::hyperspace::Empty>,
    ) -> Result<Response<hyperspace_proto::hyperspace::StatusResponse>, Status> {
        let active_collections = self.manager.list_active_collections();
        let mut failures = Vec::new();

        for (name, collection) in active_collections {
            if let Err(e) = collection.create_snapshot().await {
                failures.push(format!("{name}: {e}"));
            }
        }

        if !failures.is_empty() {
            return Err(Status::internal(format!(
                "Failed to create snapshots for some collections: {}",
                failures.join(", ")
            )));
        }

        Ok(Response::new(
            hyperspace_proto::hyperspace::StatusResponse {
                status: "System snapshots created successfully.".into(),
            },
        ))
    }

    pub(super) async fn trigger_vacuum(
        &self,
        _request: Request<hyperspace_proto::hyperspace::Empty>,
    ) -> Result<Response<hyperspace_proto::hyperspace::StatusResponse>, Status> {
        tracing::info!("🧹 Manual Vacuum & Semantic Compaction Triggered.");
        let collections = self.manager.list_all();
        let mut details = Vec::new();
        for col_name in collections {
            if let Some(col) = self.manager.get_internal(&col_name).await {
                match col.compact_semantic_chunks(16).await {
                    Ok(res) => details.push(format!("{col_name}: {res}")),
                    Err(e) => details.push(format!("{col_name}: failed: {e}")),
                }
            }
        }
        let msg = if details.is_empty() {
            "Vacuum completed (no chunks needed semantic compaction)".to_string()
        } else {
            details.join(" | ")
        };
        Ok(Response::new(
            hyperspace_proto::hyperspace::StatusResponse { status: msg },
        ))
    }

    pub(super) async fn trigger_reconsolidation(
        &self,
        request: Request<hyperspace_proto::hyperspace::ReconsolidationRequest>,
    ) -> Result<Response<hyperspace_proto::hyperspace::StatusResponse>, Status> {
        let user_id = get_user_id(&request);
        let req = request.into_inner();
        let col_name = if req.collection.is_empty() {
            "default".to_string()
        } else {
            req.collection
        };

        if req.target_vector.is_empty() {
            return Err(Status::invalid_argument("target_vector must not be empty"));
        }
        let lr = req.learning_rate;
        if !lr.is_finite() || lr <= 0.0 || lr > 1.0 {
            return Err(Status::invalid_argument(
                "learning_rate must be in (0.0, 1.0]",
            ));
        }

        let col = self
            .manager
            .get(&user_id, &col_name)
            .await
            .ok_or_else(|| Status::not_found(format!("Collection '{col_name}' not found")))?;

        let updated = col
            .reconsolidate(&req.target_vector, lr)
            .await
            .map_err(Status::internal)?;

        Ok(Response::new(
            hyperspace_proto::hyperspace::StatusResponse {
                status: format!("Reconsolidated {updated} vectors in '{col_name}' (lr={lr})"),
            },
        ))
    }

    pub(super) async fn rebuild_index(
        &self,
        request: Request<hyperspace_proto::hyperspace::RebuildIndexRequest>,
    ) -> Result<Response<hyperspace_proto::hyperspace::StatusResponse>, Status> {
        let user_id = get_user_id(&request);
        let req = request.into_inner();
        tracing::info!("🔧 Rebuild Index Request for: '{}'", req.name);
        let vacuum_filter = parse_vacuum_filter(req.filter_query)?;

        let rebuild_res = if let Some(filter) = vacuum_filter {
            self.manager
                .rebuild_collection_with_filter(&user_id, &req.name, Some(filter))
                .await
        } else {
            self.manager.rebuild_collection(&user_id, &req.name).await
        };

        match rebuild_res {
            Ok(()) => Ok(Response::new(
                hyperspace_proto::hyperspace::StatusResponse {
                    status: "Index rebuilt and reloaded successfully".to_string(),
                },
            )),
            Err(e) => Err(Status::internal(e)),
        }
    }

    pub(super) async fn configure(
        &self,
        request: Request<ConfigUpdate>,
    ) -> Result<Response<hyperspace_proto::hyperspace::StatusResponse>, Status> {
        let user_id = get_user_id(&request);
        let req = request.into_inner();
        let col_name = if req.collection.is_empty() {
            "default".to_string()
        } else {
            req.collection
        };

        if let Some(col) = self.manager.get(&user_id, &col_name).await {
            let update = hyperspace_core::CollectionConfigUpdate {
                ef_search: req.ef_search.map(|v| v as usize),
                ef_construction: req.ef_construction.map(|v| v as usize),
                m: req.m.map(|v| v as usize),
            };
            match col.update_config(update) {
                Ok(()) => Ok(Response::new(
                    hyperspace_proto::hyperspace::StatusResponse {
                        status: format!("Configuration updated for '{col_name}'"),
                    },
                )),
                Err(e) => Err(Status::internal(e)),
            }
        } else {
            Err(Status::not_found(format!(
                "Collection '{col_name}' not found"
            )))
        }
    }

    pub(super) async fn health_check(
        &self,
        _request: Request<hyperspace_proto::hyperspace::Empty>,
    ) -> Result<Response<HealthCheckResponse>, Status> {
        Ok(Response::new(HealthCheckResponse {
            status: "SERVING".to_string(),
        }))
    }

    pub(super) async fn call_extension(
        &self,
        request: Request<ExtensionRequest>,
    ) -> Result<Response<ExtensionResponse>, Status> {
        let ctx = get_grpc_ctx(&request);
        let req = request.into_inner();
        let raw_col = req.collection.unwrap_or_default();
        let (owner, col_name) = if raw_col.is_empty() {
            (ctx.user_id.clone(), String::new())
        } else {
            resolve_collection(&ctx, &raw_col, security::UserRole::ReadWrite)?
        };
        let args: serde_json::Value = if req.json_payload.trim().is_empty() {
            serde_json::json!({})
        } else {
            serde_json::from_str(&req.json_payload)
                .map_err(|e| Status::invalid_argument(format!("Invalid JSON payload: {e}")))?
        };
        let col_opt = (!col_name.is_empty()).then_some(col_name.as_str());
        match self
            .manager
            .call_extension(&owner, col_opt, &req.plugin, &req.method, args)
            .await
        {
            Ok(val) => Ok(Response::new(ExtensionResponse {
                success: true,
                json_result: serde_json::to_string(&val).unwrap_or_else(|_| "{}".to_string()),
                error: String::new(),
            })),
            Err(err) => Ok(Response::new(ExtensionResponse {
                success: false,
                json_result: "{}".to_string(),
                error: err,
            })),
        }
    }

    pub(super) async fn list_extensions(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<ListExtensionsResponse>, Status> {
        let manifests = self.manager.plugins.list_manifests();
        let extensions = manifests
            .into_iter()
            .map(|m| ExtensionInfo {
                name: m.name,
                version: m.version,
                description: m.description,
                author: m.author,
                runtime: format!("{:?}", m.runtime),
                hooks: m.hooks.iter().map(|h| format!("{h:?}")).collect(),
                procedures: m
                    .procedures
                    .into_iter()
                    .map(|p| ExtensionProcedureInfo {
                        name: p.name,
                        description: p.description,
                        requires_collection: p.requires_collection,
                        input_schema_json: serde_json::to_string(&p.input_schema)
                            .unwrap_or_default(),
                        output_schema_json: serde_json::to_string(&p.output_schema)
                            .unwrap_or_default(),
                    })
                    .collect(),
            })
            .collect();
        Ok(Response::new(ListExtensionsResponse {
            pdk_version: hyperspace_pdk::PDK_VERSION.to_string(),
            supported_metrics: hyperspace_core::SUPPORTED_METRICS
                .iter()
                .map(|s| (*s).to_string())
                .collect(),
            extensions,
        }))
    }
}
