//! Writing, updating and deleting points.

#[allow(clippy::wildcard_imports)] // one module, split over files
use super::*;

impl HyperspaceService {
    pub(super) async fn insert(
        &self,
        request: Request<InsertRequest>,
    ) -> Result<Response<InsertResponse>, Status> {
        self.manager.record_op();
        if self.role == "follower" {
            return Err(Status::permission_denied("Followers are read-only"));
        }
        let ctx = get_grpc_ctx(&request);
        if ctx.role == security::UserRole::ReadOnly {
            return Err(Status::permission_denied(
                "ReadOnly API key cannot insert vectors",
            ));
        }
        #[cfg(feature = "depin")]
        if self.is_full.load(std::sync::atomic::Ordering::Relaxed) {
            return Err(Status::resource_exhausted(
                "Local capacity limit reached (RAM or Disk utilization is >= 90%)",
            ));
        }

        #[cfg(feature = "depin")]
        if let Some(billing) = &self.billing {
            verify_grpc_ticket(billing, &request)?;
            if billing.metering.is_throttled(&ctx.user_id) {
                return Err(Status::resource_exhausted(
                    "Insufficient balance — top up your account to continue",
                ));
            }
        }

        let client_ip = request
            .remote_addr()
            .map(|addr| addr.ip().to_string())
            .unwrap_or_else(|| "unknown".to_string());
        let mut req = request.into_inner();
        req.normalize_vector();

        let (owner, col_name) =
            resolve_collection(&ctx, &req.collection, security::UserRole::ReadWrite)?;

        let result: Result<Response<InsertResponse>, Status> =
            async {
                let col = self.manager.get(&owner, &col_name).await.ok_or_else(|| {
                    Status::not_found(format!("Collection '{}' not found", col_name))
                })?;

                let meta = merge_metadata(
                    req.metadata.clone().into_iter().collect(),
                    req.typed_metadata.into_iter().collect(),
                );
                let mut points = vec![hyperspace_pdk::PluginPoint {
                    id: req.id,
                    vector: req.vector,
                    metadata: meta,
                    payload: req.payload,
                }];
                self.manager
                    .plugins
                    .run_before_insert(&col_name, col.metric_name(), col.dimension(), &mut points)
                    .await
                    .map_err(Status::internal)?;
                let point = points.into_iter().next().unwrap();
                let clock = self.manager.tick_cluster_clock();

                let durability =
                    match hyperspace_proto::hyperspace::DurabilityLevel::try_from(req.durability)
                        .ok()
                    {
                        Some(hyperspace_proto::hyperspace::DurabilityLevel::Strict) => {
                            hyperspace_core::Durability::Strict
                        }
                        Some(hyperspace_proto::hyperspace::DurabilityLevel::Async) => {
                            hyperspace_core::Durability::Async
                        }
                        Some(hyperspace_proto::hyperspace::DurabilityLevel::Batch) => {
                            hyperspace_core::Durability::Batch
                        }
                        _ => hyperspace_core::Durability::Default,
                    };

                col.insert(&point.vector, point.id, point.metadata, clock, durability)
                    .await
                    .map_err(Status::internal)?;

                if let Some(payload_bytes) = point.payload {
                    if !payload_bytes.is_empty() {
                        if let Err(e) = col.insert_payload(point.id, payload_bytes).await {
                            tracing::warn!("⚠️  insert_payload failed for id={}: {e}", point.id);
                        }
                    }
                }

                // --- DePIN metering hook ---
                #[cfg(feature = "depin")]
                if let Some(billing) = &self.billing {
                    // Use the authenticated user_id (from gRPC auth interceptor) as billing key.
                    if !ctx.user_id.is_empty() && ctx.user_id != "anonymous" {
                        billing.metering.record_insert(&ctx.user_id, 1);

                        // Update storage bytes so SyncWorker can bill storage rental each tick.
                        let approx_storage_bytes = col.count() as u64 * col.dimension() as u64 * 4; // f32 = 4 bytes per component
                        billing
                            .metering
                            .update_storage_bytes(&ctx.user_id, approx_storage_bytes);
                    }
                }
                Ok(Response::new(InsertResponse { success: true }))
            }
            .await;

        let audit_status = match &result {
            Ok(_) => Ok(()),
            Err(e) => Err(e.message()),
        };
        crate::audit_log::log_action(
            crate::audit_log::AuditLogLevel::Medium,
            &ctx.user_id,
            "INSERT",
            Some(&col_name),
            audit_status,
            &client_ip,
        );

        result
    }

    pub(super) async fn batch_insert(
        &self,
        request: Request<BatchInsertRequest>,
    ) -> Result<Response<InsertResponse>, Status> {
        if self.role == "follower" {
            return Err(Status::permission_denied("Followers are read-only"));
        }
        let ctx = get_grpc_ctx(&request);
        if ctx.role == security::UserRole::ReadOnly {
            return Err(Status::permission_denied(
                "ReadOnly API key cannot insert vectors",
            ));
        }
        let client_ip = request
            .remote_addr()
            .map(|addr| addr.ip().to_string())
            .unwrap_or_else(|| "unknown".to_string());
        let req = request.into_inner();

        let (owner, col_name) =
            resolve_collection(&ctx, &req.collection, security::UserRole::ReadWrite)?;

        let result: Result<Response<InsertResponse>, Status> = async {
            let col =
                self.manager.get(&owner, &col_name).await.ok_or_else(|| {
                    Status::not_found(format!("Collection '{}' not found", col_name))
                })?;

            // Convert protos to internal plugin points and run BeforeInsert hooks
            let mut points: Vec<hyperspace_pdk::InsertPoint> = req
                .vectors
                .into_iter()
                .map(|mut v| {
                    v.normalize_vector();
                    v
                })
                .map(|v| hyperspace_pdk::InsertPoint {
                    id: v.id,
                    vector: v.vector,
                    metadata: merge_metadata(v.metadata.into_iter().collect(), v.typed_metadata),
                    payload: None,
                })
                .collect();
            self.manager
                .plugins
                .run_before_insert(&col_name, col.metric_name(), col.dimension(), &mut points)
                .await
                .map_err(Status::internal)?;

            let mut payloads_to_store = Vec::new();
            let vectors: Vec<(Vec<f64>, u32, std::collections::HashMap<String, String>)> = points
                .into_iter()
                .map(|p| {
                    if let Some(bytes) = p.payload {
                        if !bytes.is_empty() {
                            payloads_to_store.push((p.id, bytes));
                        }
                    }
                    (p.vector, p.id, p.metadata)
                })
                .collect();

            // Tick clock
            let clock = self.manager.tick_cluster_clock();

            // Durability mapping
            let durability = match hyperspace_proto::hyperspace::DurabilityLevel::try_from(
                req.durability,
            )
            .ok()
            {
                Some(hyperspace_proto::hyperspace::DurabilityLevel::Strict) => {
                    hyperspace_core::Durability::Strict
                }
                Some(hyperspace_proto::hyperspace::DurabilityLevel::Async) => {
                    hyperspace_core::Durability::Async
                }
                Some(hyperspace_proto::hyperspace::DurabilityLevel::Batch) => {
                    hyperspace_core::Durability::Batch
                }
                _ => hyperspace_core::Durability::Default,
            };

            col.insert_batch(vectors, clock, durability)
                .await
                .map_err(Status::internal)?;

            for (id, bytes) in payloads_to_store {
                let _ = col.insert_payload(id, bytes).await;
            }

            Ok(Response::new(InsertResponse { success: true }))
        }
        .await;

        let audit_status = match &result {
            Ok(_) => Ok(()),
            Err(e) => Err(e.message()),
        };
        crate::audit_log::log_action(
            crate::audit_log::AuditLogLevel::Medium,
            &ctx.user_id,
            "BATCH_INSERT",
            Some(&col_name),
            audit_status,
            &client_ip,
        );

        result
    }

    #[allow(unused_variables)]
    pub(super) async fn insert_text(
        &self,
        request: Request<InsertTextRequest>,
    ) -> Result<Response<InsertResponse>, Status> {
        let ctx = get_grpc_ctx(&request);
        if ctx.role == security::UserRole::ReadOnly {
            return Err(Status::permission_denied(
                "ReadOnly API key cannot insert vectors",
            ));
        }
        #[cfg(feature = "depin")]
        if self.is_full.load(std::sync::atomic::Ordering::Relaxed) {
            return Err(Status::resource_exhausted(
                "Local capacity limit reached (RAM or Disk utilization is >= 90%)",
            ));
        }
        let client_ip = request
            .remote_addr()
            .map(|addr| addr.ip().to_string())
            .unwrap_or_else(|| "unknown".to_string());

        let req = request.into_inner();
        let (owner, col_name) =
            resolve_collection(&ctx, &req.collection, security::UserRole::ReadWrite)?;

        let result = async {
            if self.role == "follower" {
                return Err(Status::permission_denied("Followers are read-only"));
            }
            if let Some(multi) = &self.vectorizer {
                // Get the collection once to read both metric and full dimension.
                // The dimension is passed to the vectorizer so that:
                //   - Remote API providers (OpenAI, Voyage) request an MRL-truncated
                //     vector of exactly this size, saving bandwidth and RAM.
                //   - Local ONNX models produce their full output which is then
                //     truncated to this dimension as a safety guard.
                let col = self.manager.get(&owner, &col_name).await;

                let (metric, col_dim) = if let Some(ref c) = col {
                    (c.metric_name().to_string(), c.dimension())
                } else {
                    return Err(Status::not_found(format!(
                        "Collection '{col_name}' not found"
                    )));
                };

                let vectors = multi
                    .vectorize_for_dim(vec![req.text], &metric, col_dim)
                    .await
                    .map_err(|e| Status::internal(format!("Embedding failed: {e}")))?;

                if vectors.is_empty() {
                    return Err(Status::internal("Empty vector result"));
                }
                // Safety truncation: guarantee the vector exactly matches the
                // collection dimension regardless of what the model returned.
                let mut vector = vectors.into_iter().next().unwrap();
                vector.truncate(col_dim);

                if let Some(col) = col {
                    let meta: std::collections::HashMap<String, String> =
                        req.metadata.into_iter().collect();
                    let clock = self.manager.tick_cluster_clock();

                    let durability = match hyperspace_proto::hyperspace::DurabilityLevel::try_from(
                        req.durability,
                    )
                    .ok()
                    {
                        Some(hyperspace_proto::hyperspace::DurabilityLevel::Strict) => {
                            hyperspace_core::Durability::Strict
                        }
                        Some(hyperspace_proto::hyperspace::DurabilityLevel::Async) => {
                            hyperspace_core::Durability::Async
                        }
                        Some(hyperspace_proto::hyperspace::DurabilityLevel::Batch) => {
                            hyperspace_core::Durability::Batch
                        }
                        _ => hyperspace_core::Durability::Default,
                    };

                    col.insert(&vector, req.id, meta, clock, durability)
                        .await
                        .map_err(Status::internal)?;

                    Ok(Response::new(InsertResponse { success: true }))
                } else {
                    Err(Status::not_found(format!(
                        "Collection '{col_name}' not found"
                    )))
                }
            } else {
                Err(Status::unimplemented(
                    "Server configured without embedding model",
                ))
            }
        }
        .await;

        let audit_status = match &result {
            Ok(_) => Ok(()),
            Err(e) => Err(e.message()),
        };
        crate::audit_log::log_action(
            crate::audit_log::AuditLogLevel::Medium,
            &ctx.user_id,
            "INSERT_TEXT",
            Some(&col_name),
            audit_status,
            &client_ip,
        );

        result
    }

    pub(super) async fn delete(
        &self,
        request: Request<DeleteRequest>,
    ) -> Result<Response<DeleteResponse>, Status> {
        let ctx = get_grpc_ctx(&request);
        if ctx.role == security::UserRole::ReadOnly {
            return Err(Status::permission_denied(
                "ReadOnly API key cannot delete vectors",
            ));
        }
        let client_ip = request
            .remote_addr()
            .map(|addr| addr.ip().to_string())
            .unwrap_or_else(|| "unknown".to_string());
        let req = request.into_inner();

        let (owner, col_name) =
            resolve_collection(&ctx, &req.collection, security::UserRole::ReadWrite)?;

        let result: Result<Response<DeleteResponse>, Status> = async {
            let col =
                self.manager.get(&owner, &col_name).await.ok_or_else(|| {
                    Status::not_found(format!("Collection '{}' not found", col_name))
                })?;

            col.delete(req.id).await.map_err(Status::internal)?;
            Ok(Response::new(DeleteResponse { success: true }))
        }
        .await;

        let audit_status = match &result {
            Ok(_) => Ok(()),
            Err(e) => Err(e.message()),
        };
        crate::audit_log::log_action(
            crate::audit_log::AuditLogLevel::Medium,
            &ctx.user_id,
            "DELETE",
            Some(&col_name),
            audit_status,
            &client_ip,
        );

        result
    }

    pub(super) async fn update_payload(
        &self,
        request: Request<UpdatePayloadRequest>,
    ) -> Result<Response<hyperspace_proto::hyperspace::StatusResponse>, Status> {
        if self.role == "follower" {
            return Err(Status::permission_denied("Followers are read-only"));
        }
        let ctx = get_grpc_ctx(&request);
        if ctx.role == security::UserRole::ReadOnly {
            return Err(Status::permission_denied(
                "ReadOnly API key cannot update payload",
            ));
        }
        let client_ip = request
            .remote_addr()
            .map(|addr| addr.ip().to_string())
            .unwrap_or_else(|| "unknown".to_string());
        let req = request.into_inner();

        let (owner, col_name) =
            resolve_collection(&ctx, &req.collection, security::UserRole::ReadWrite)?;

        let result: Result<Response<hyperspace_proto::hyperspace::StatusResponse>, Status> =
            async {
                let col = self.manager.get(&owner, &col_name).await.ok_or_else(|| {
                    Status::not_found(format!("Collection '{}' not found", col_name))
                })?;

                let patch = merge_metadata(
                    req.metadata.into_iter().collect(),
                    req.typed_metadata.into_iter().collect(),
                );
                col.update_payload(req.id, patch)
                    .await
                    .map_err(Status::not_found)?;
                Ok(Response::new(
                    hyperspace_proto::hyperspace::StatusResponse {
                        status: format!("Payload for id={} updated.", req.id),
                    },
                ))
            }
            .await;

        let audit_status = match &result {
            Ok(_) => Ok(()),
            Err(e) => Err(e.message()),
        };
        crate::audit_log::log_action(
            crate::audit_log::AuditLogLevel::Medium,
            &ctx.user_id,
            "UPDATE_PAYLOAD",
            Some(&col_name),
            audit_status,
            &client_ip,
        );

        result
    }
}
