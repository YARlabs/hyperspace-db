//! Creating, listing, writing and configuring collections.

#[allow(clippy::wildcard_imports)] // one module, split over files
use super::*;

#[derive(serde::Serialize)]
pub(super) struct KagGraphSummary {
    pub(super) edges: usize,
    pub(super) nodes: usize,
    pub(super) enabled: bool,
}

#[derive(serde::Serialize)]
pub(super) struct CollectionSummary {
    pub(super) name: String,
    pub(super) count: usize,
    pub(super) dimension: usize,
    /// Width of the ANN index (< `dimension` for an MRL prefix index); known for loaded
    /// collections only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) index_dimension: Option<usize>,
    pub(super) metric: String,
    pub(super) indexing_queue: u64,
    pub(super) status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) eco_tier: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) is_eco_certified: Option<bool>,
    pub(super) privilege: String,
    pub(super) is_mrl: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) mrl_cutoff_dimension: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) mrl_rerank_top_k: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) quantization: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) schema: Option<hyperspace_proto::hyperspace::CollectionSchema>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) graph_edges: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) kag_graph: Option<KagGraphSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) encrypted: Option<bool>,
}

pub(super) async fn get_cluster_status(
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
) -> Json<ClusterStatus> {
    let mut state = manager.cluster_state.read().await.clone();
    state.logical_clock = manager.get_cluster_clock();
    Json(ClusterStatus {
        state,
        replication: manager.replication.own(),
        followers: manager.replication.followers(),
    })
}

#[derive(serde::Serialize)]
pub(super) struct ClusterStatus {
    #[serde(flatten)]
    state: crate::manager::ClusterState,
    /// This node as a follower; `null` on a leader.
    replication: Option<crate::replication::OwnStatus>,
    followers: Vec<crate::replication::FollowerStatus>,
}

pub(super) async fn list_collections(
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
) -> Json<Vec<CollectionSummary>> {
    let names = manager.list(&ctx.user_id);
    let mut summaries = Vec::new();
    for name in names {
        let meta_opt = manager.get_metadata_no_wake(&ctx.user_id, &name);
        let is_mrl = meta_opt.as_ref().map_or(false, |m| m.is_mrl());
        let mrl_cutoff_dimension = meta_opt.as_ref().and_then(|m| m.mrl_cutoff_dimension());
        let mrl_rerank_top_k = meta_opt.as_ref().and_then(|m| m.mrl_rerank_top_k());
        let quantization = meta_opt.as_ref().map(|m| m.quantization.clone());
        let schema = meta_opt.as_ref().and_then(|m| m.schema.clone());

        if manager.is_active(&ctx.user_id, &name) {
            if let Some(col) = manager.get_active_no_lru(&ctx.user_id, &name) {
                let (eco_tier, is_eco_certified) = if manager.plugins.is_plugin_enabled("eco") {
                    compute_collection_eco_badge(col.quantization_mode())
                } else {
                    (None, None)
                };

                let (nodes, edges, _) = col.graph_stats();
                summaries.push(CollectionSummary {
                    name: name.clone(),
                    count: col.count(),
                    dimension: col.dimension(),
                    index_dimension: Some(col.index_dimension()),
                    metric: col.metric_name().to_string(),
                    indexing_queue: col.queue_size(),
                    status: "active".to_string(),
                    eco_tier,
                    is_eco_certified,
                    privilege: "Admin".to_string(),
                    is_mrl,
                    mrl_cutoff_dimension,
                    mrl_rerank_top_k,
                    quantization,
                    schema,
                    graph_edges: Some(edges),
                    kag_graph: Some(KagGraphSummary {
                        edges,
                        nodes,
                        enabled: true,
                    }),
                    encrypted: meta_opt.as_ref().map(|m| m.encrypted),
                });
            }
        } else if let Some(meta) = meta_opt {
            let (eco_tier, is_eco_certified) = if manager.plugins.is_plugin_enabled("eco") {
                compute_collection_eco_badge(meta.quantization_mode())
            } else {
                (None, None)
            };

            summaries.push(CollectionSummary {
                name: name.clone(),
                count: meta.vector_count,
                dimension: meta.dimension(),
                index_dimension: None,
                metric: meta.metric_name(),
                indexing_queue: 0,
                status: "idle".to_string(),
                eco_tier,
                is_eco_certified,
                privilege: "Admin".to_string(),
                is_mrl,
                mrl_cutoff_dimension,
                mrl_rerank_top_k,
                quantization,
                schema,
                graph_edges: Some(0),
                kag_graph: None,
                encrypted: Some(meta.encrypted),
            });
        }
    }

    // Append shared collections
    let shared = crate::security::list_shared_collections(&ctx.user_id);
    for (owner, name, role) in shared {
        let meta_opt = manager.get_metadata_no_wake(&owner, &name);
        let is_mrl = meta_opt.as_ref().map_or(false, |m| m.is_mrl());
        let mrl_cutoff_dimension = meta_opt.as_ref().and_then(|m| m.mrl_cutoff_dimension());
        let mrl_rerank_top_k = meta_opt.as_ref().and_then(|m| m.mrl_rerank_top_k());
        let quantization = meta_opt.as_ref().map(|m| m.quantization.clone());
        let schema = meta_opt.as_ref().and_then(|m| m.schema.clone());

        if manager.is_active(&owner, &name) {
            if let Some(col) = manager.get_active_no_lru(&owner, &name) {
                let (eco_tier, is_eco_certified) = if manager.plugins.is_plugin_enabled("eco") {
                    compute_collection_eco_badge(col.quantization_mode())
                } else {
                    (None, None)
                };

                let (nodes, edges, _) = col.graph_stats();
                summaries.push(CollectionSummary {
                    name: format!("{owner}:{name}"),
                    count: col.count(),
                    dimension: col.dimension(),
                    index_dimension: Some(col.index_dimension()),
                    metric: col.metric_name().to_string(),
                    indexing_queue: col.queue_size(),
                    status: "active".to_string(),
                    eco_tier,
                    is_eco_certified,
                    privilege: role.as_str().to_string(),
                    is_mrl,
                    mrl_cutoff_dimension,
                    mrl_rerank_top_k,
                    quantization,
                    schema,
                    graph_edges: Some(edges),
                    kag_graph: Some(KagGraphSummary {
                        edges,
                        nodes,
                        enabled: true,
                    }),
                    encrypted: meta_opt.as_ref().map(|m| m.encrypted),
                });
            }
        } else if let Some(meta) = meta_opt {
            let (eco_tier, is_eco_certified) = if manager.plugins.is_plugin_enabled("eco") {
                compute_collection_eco_badge(meta.quantization_mode())
            } else {
                (None, None)
            };

            summaries.push(CollectionSummary {
                name: format!("{owner}:{name}"),
                count: meta.vector_count,
                dimension: meta.dimension(),
                index_dimension: None,
                metric: meta.metric_name(),
                indexing_queue: 0,
                status: "idle".to_string(),
                eco_tier,
                is_eco_certified,
                privilege: role.as_str().to_string(),
                is_mrl,
                mrl_cutoff_dimension,
                mrl_rerank_top_k,
                quantization,
                schema,
                graph_edges: Some(0),
                kag_graph: None,
                encrypted: Some(meta.encrypted),
            });
        }
    }
    Json(summaries)
}
#[derive(serde::Deserialize)]
pub(super) struct CreateCollectionRequest {
    pub(super) name: String,
    pub(super) dimension: u32,
    pub(super) metric: String,
    pub(super) mrl_cutoff_dimension: Option<u32>,
    pub(super) mrl_rerank_top_k: Option<u32>,
    pub(super) quantization: Option<String>,
    pub(super) encrypted: Option<bool>,
    /// Expected number of vectors: sets the shard count (one per ~2M, see `HS_SHARDS`).
    #[serde(default)]
    pub(super) expected_vectors: Option<u64>,
}

#[derive(serde::Deserialize)]
pub(super) struct InsertPayload {
    pub(super) vector: Vec<f64>,
    pub(super) id: u32,
    pub(super) metadata: Option<HashMap<String, String>>,
    /// Strings, numbers and booleans that keep their type.
    pub(super) typed_metadata: Option<HashMap<String, serde_json::Value>>,
    /// Of a single insert; a batch has its own field.
    #[serde(default)]
    pub(super) durability: HttpDurability,
}

/// When a write is confirmed; the default is `HYPERSPACE_WAL_SYNC_MODE` of the server.
#[derive(Default, Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum HttpDurability {
    #[default]
    Default,
    Async,
    Batch,
    Strict,
}

impl From<HttpDurability> for hyperspace_core::Durability {
    fn from(durability: HttpDurability) -> Self {
        match durability {
            HttpDurability::Default => Self::Default,
            HttpDurability::Async => Self::Async,
            HttpDurability::Batch => Self::Batch,
            HttpDurability::Strict => Self::Strict,
        }
    }
}

pub(super) async fn create_collection(
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Json(payload): Json<CreateCollectionRequest>,
) -> impl IntoResponse {
    let mut cascade_pipeline = Vec::new();
    if let Some(cutoff) = payload.mrl_cutoff_dimension {
        cascade_pipeline.push(hyperspace_proto::hyperspace::MrlLayer {
            component_name: "default".to_string(),
            cutoff_dimension: cutoff,
            store_in_ram: true,
            rerank_top_k: payload.mrl_rerank_top_k.unwrap_or(100),
        });
    }

    let schema = hyperspace_proto::hyperspace::CollectionSchema {
        components: vec![hyperspace_proto::hyperspace::VectorComponent {
            name: "default".to_string(),
            metric: payload.metric.clone(),
            full_dimension: payload.dimension,
            weight: 1.0,
        }],
        cascade_pipeline,
        encrypted: payload.encrypted,
    };

    let result = manager
        .create_collection_with_options(
            &ctx.user_id,
            &payload.name,
            schema,
            payload.quantization,
            payload.expected_vectors,
        )
        .await;

    let audit_status = match &result {
        Ok(_) => Ok(()),
        Err(e) => Err(e.as_str()),
    };
    crate::audit_log::log_action(
        crate::audit_log::AuditLogLevel::Low,
        &ctx.user_id,
        "CREATE_COLLECTION",
        Some(&payload.name),
        audit_status,
        &ctx.client_ip,
    );

    match result {
        Ok(()) => StatusCode::CREATED.into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, e).into_response(),
    }
}

pub(super) fn resolve_http_collection(
    ctx: &RequestContext,
    req_name: &str,
    required: crate::security::UserRole,
) -> Result<(String, String), StatusCode> {
    let (owner, col_name) = if let Some((o, c)) = req_name.split_once(':') {
        (o.to_string(), c.to_string())
    } else if let Some((o, c)) = req_name.split_once('/') {
        (o.to_string(), c.to_string())
    } else {
        (ctx.user_id.clone(), req_name.to_string())
    };

    if !crate::security::check_access(&ctx.user_id, &owner, &col_name, required) {
        return Err(StatusCode::FORBIDDEN);
    }

    Ok((owner, col_name))
}

/// Opens a collection of the caller, or one shared with them (`owner:name`). `None` also
/// when they may not use it, so that names of other tenants are not revealed.
pub(super) async fn open_collection(
    manager: &CollectionManager,
    ctx: &RequestContext,
    name: &str,
    required: crate::security::UserRole,
) -> Option<Arc<dyn hyperspace_core::Collection>> {
    let (owner, name) = resolve_http_collection(ctx, name, required).ok()?;
    manager.get(&owner, &name).await
}

/// Refuses vectors that are too short. Longer ones are cut to the dimension of the collection,
/// so vectors of Matryoshka models can be sent whole.
pub(super) fn check_dimension(
    col: &Arc<dyn hyperspace_core::Collection>,
    vector: &[f64],
) -> Result<(), (StatusCode, String)> {
    if vector.len() >= col.dimension() {
        return Ok(());
    }
    let message = format!(
        "Vector dimension mismatch. Expected {}, got {}",
        col.dimension(),
        vector.len()
    );
    Err((StatusCode::BAD_REQUEST, message))
}

/// Stores typed values the way the gRPC API does.
pub(super) fn merge_typed(
    mut metadata: HashMap<String, String>,
    typed: Option<HashMap<String, serde_json::Value>>,
) -> HashMap<String, String> {
    use serde_json::Value;
    for (key, value) in typed.unwrap_or_default() {
        let (kind, text) = match &value {
            Value::String(v) => ("s", v.clone()),
            Value::Bool(v) => ("b", v.to_string()),
            Value::Number(v) if v.is_i64() => ("i", v.to_string()),
            Value::Number(v) => ("f", v.to_string()),
            _ => continue,
        };
        metadata.insert(
            format!("{TYPED_META_PREFIX}{key}"),
            serde_json::json!({"t": kind, "v": value}).to_string(),
        );
        metadata.insert(key, text);
    }
    metadata
}

pub(super) async fn insert_vector(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Json(payload): Json<InsertPayload>,
) -> impl IntoResponse {
    let (owner, col_name) =
        match resolve_http_collection(&ctx, &name, crate::security::UserRole::ReadWrite) {
            Ok(res) => res,
            Err(status) => return status.into_response(),
        };

    let result = async {
        let col = manager
            .get(&owner, &col_name)
            .await
            .ok_or_else(|| (StatusCode::NOT_FOUND, "Collection not found".to_string()))?;
        check_dimension(&col, &payload.vector)?;

        let clock = manager.tick_cluster_clock();
        let meta = merge_typed(payload.metadata.unwrap_or_default(), payload.typed_metadata);
        let mut points = vec![hyperspace_pdk::PluginPoint {
            id: payload.id,
            vector: payload.vector,
            metadata: meta,
            payload: None,
        }];
        manager
            .plugins
            .run_before_insert(&col_name, col.metric_name(), col.dimension(), &mut points)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
        let point = points.into_iter().next().unwrap();

        col.insert(
            &point.vector,
            point.id,
            point.metadata,
            clock,
            payload.durability.into(),
        )
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

        if let Some(bytes) = point.payload {
            if !bytes.is_empty() {
                let _ = col.insert_payload(point.id, bytes).await;
            }
        }

        Ok(StatusCode::OK)
    }
    .await;

    let audit_status = match &result {
        Ok(_) => Ok(()),
        Err((_, e)) => Err(e.as_ref()),
    };
    crate::audit_log::log_action(
        crate::audit_log::AuditLogLevel::Medium,
        &ctx.user_id,
        "INSERT",
        Some(&col_name),
        audit_status,
        &ctx.client_ip,
    );

    match result {
        Ok(code) => code.into_response(),
        Err((code, err)) => (code, err).into_response(),
    }
}

#[derive(serde::Deserialize)]
pub(super) struct BatchInsertReq {
    pub(super) vectors: Vec<InsertPayload>,
    #[serde(default)]
    pub(super) durability: HttpDurability,
}

pub(super) async fn batch_insert_http(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Json(payload): Json<BatchInsertReq>,
) -> impl IntoResponse {
    let (owner, col_name) =
        match resolve_http_collection(&ctx, &name, crate::security::UserRole::ReadWrite) {
            Ok(res) => res,
            Err(status) => return status.into_response(),
        };

    let result = async {
        let col = manager
            .get(&owner, &col_name)
            .await
            .ok_or_else(|| (StatusCode::NOT_FOUND, "Collection not found".to_string()))?;
        for point in &payload.vectors {
            check_dimension(&col, &point.vector)?;
        }

        let clock = manager.tick_cluster_clock();
        let mut points: Vec<hyperspace_pdk::PluginPoint> = payload
            .vectors
            .into_iter()
            .map(|p| hyperspace_pdk::PluginPoint {
                id: p.id,
                vector: p.vector,
                metadata: merge_typed(p.metadata.unwrap_or_default(), p.typed_metadata),
                payload: None,
            })
            .collect();
        manager
            .plugins
            .run_before_insert(&col_name, col.metric_name(), col.dimension(), &mut points)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
        let mut payloads_to_store = Vec::new();
        let vectors: Vec<_> = points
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

        col.insert_batch(vectors, clock, payload.durability.into())
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

        for (id, bytes) in payloads_to_store {
            let _ = col.insert_payload(id, bytes).await;
        }

        Ok(StatusCode::OK)
    }
    .await;

    let audit_status = match &result {
        Ok(_) => Ok(()),
        Err((_, e)) => Err(e.as_ref()),
    };
    crate::audit_log::log_action(
        crate::audit_log::AuditLogLevel::Medium,
        &ctx.user_id,
        "BATCH_INSERT",
        Some(&col_name),
        audit_status,
        &ctx.client_ip,
    );

    match result {
        Ok(code) => code.into_response(),
        Err((code, err)) => (code, err).into_response(),
    }
}

pub(super) async fn collection_exists_http(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
) -> impl IntoResponse {
    let (owner, col_name) =
        match resolve_http_collection(&ctx, &name, crate::security::UserRole::ReadOnly) {
            Ok(res) => res,
            Err(status) => return status.into_response(),
        };

    if manager.get(&owner, &col_name).await.is_some() {
        StatusCode::OK.into_response()
    } else {
        StatusCode::NOT_FOUND.into_response()
    }
}

pub(super) async fn delete_collection(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
) -> impl IntoResponse {
    let (owner, col_name) =
        match resolve_http_collection(&ctx, &name, crate::security::UserRole::Admin) {
            Ok(res) => res,
            Err(status) => return status.into_response(),
        };

    let result = manager.delete_collection(&owner, &col_name).await;

    let audit_status = match &result {
        Ok(_) => Ok(()),
        Err(e) => Err(e.as_str()),
    };
    crate::audit_log::log_action(
        crate::audit_log::AuditLogLevel::Low,
        &ctx.user_id,
        "DELETE_COLLECTION",
        Some(&col_name),
        audit_status,
        &ctx.client_ip,
    );

    match result {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => (StatusCode::NOT_FOUND, e).into_response(),
    }
}

pub(super) async fn freeze_collection_http(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
) -> impl IntoResponse {
    let (owner, col_name) =
        match resolve_http_collection(&ctx, &name, crate::security::UserRole::Admin) {
            Ok(res) => res,
            Err(status) => return status.into_response(),
        };

    let result = manager.freeze_collection(&owner, &col_name).await;

    let audit_status = match &result {
        Ok(_) => Ok(()),
        Err(e) => Err(e.as_str()),
    };
    crate::audit_log::log_action(
        crate::audit_log::AuditLogLevel::Low,
        &ctx.user_id,
        "FREEZE_COLLECTION",
        Some(&col_name),
        audit_status,
        &ctx.client_ip,
    );

    match result {
        Ok(()) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "status": format!("Collection '{}' frozen.", col_name)
            })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({
                "error": e
            })),
        )
            .into_response(),
    }
}

pub(super) async fn unfreeze_collection_http(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
) -> impl IntoResponse {
    let (owner, col_name) =
        match resolve_http_collection(&ctx, &name, crate::security::UserRole::Admin) {
            Ok(res) => res,
            Err(status) => return status.into_response(),
        };

    let result = manager.unfreeze_collection(&owner, &col_name).await;

    let audit_status = match &result {
        Ok(_) => Ok(()),
        Err(e) => Err(e.as_str()),
    };
    crate::audit_log::log_action(
        crate::audit_log::AuditLogLevel::Low,
        &ctx.user_id,
        "UNFREEZE_COLLECTION",
        Some(&col_name),
        audit_status,
        &ctx.client_ip,
    );

    match result {
        Ok(()) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "status": format!("Collection '{}' unfrozen.", col_name)
            })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({
                "error": e
            })),
        )
            .into_response(),
    }
}

pub(super) async fn get_stats(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
) -> impl IntoResponse {
    let (owner, col_name) =
        match resolve_http_collection(&ctx, &name, crate::security::UserRole::ReadOnly) {
            Ok(res) => res,
            Err(status) => return status.into_response(),
        };

    if let Some(col) = manager.get(&owner, &col_name).await {
        let usage = col.get_usage();
        let hnsw = col.get_hnsw_config();
        let meta_opt = manager.get_metadata_no_wake(&owner, &col_name);
        let is_mrl = meta_opt.as_ref().map_or(false, |m| m.is_mrl());
        let mrl_cutoff_dimension = meta_opt.as_ref().and_then(|m| m.mrl_cutoff_dimension());
        let mrl_rerank_top_k = meta_opt.as_ref().and_then(|m| m.mrl_rerank_top_k());
        let schema = meta_opt.as_ref().and_then(|m| m.schema.clone());
        let (g_nodes, g_edges, g_ram) = col.graph_stats();
        Json(serde_json::json!({
            "count": col.count(),
            "dimension": col.dimension(),
            "index_dimension": col.index_dimension(),
            "metric": col.metric_name(),
            "quantization": format!("{:?}", col.quantization_mode()),
            "indexing_queue": col.queue_size(),
            "write_buffer_size": col.write_buffer_size(),
            "quantizer_calibrated": !col.needs_calibration(),
            "active_tasks": usage.active_indexing_tasks,
            "ef_search": hnsw.ef_search,
            "ef_construction": hnsw.ef_construction,
            "m": hnsw.m,
            "usage": {
                "disk_bytes": usage.disk_usage_bytes,
                "ram_bytes": usage.ram_usage_bytes,
            },
            "is_mrl": is_mrl,
            "mrl_cutoff_dimension": mrl_cutoff_dimension,
            "mrl_rerank_top_k": mrl_rerank_top_k,
            "schema": schema,
            "kag_graph": {
                "edges": g_edges,
                "nodes": g_nodes,
                "memory_bytes": g_ram,
                "enabled": true,
            },
        }))
        .into_response()
    } else {
        (StatusCode::NOT_FOUND, "Collection not found").into_response()
    }
}

pub(super) async fn update_collection_config(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Json(update): Json<hyperspace_core::CollectionConfigUpdate>,
) -> impl IntoResponse {
    let (owner, col_name) =
        match resolve_http_collection(&ctx, &name, crate::security::UserRole::ReadWrite) {
            Ok(res) => res,
            Err(status) => return status.into_response(),
        };

    if let Some(col) = manager.get(&owner, &col_name).await {
        match col.update_config(update) {
            Ok(()) => StatusCode::OK.into_response(),
            Err(e) => (StatusCode::BAD_REQUEST, e).into_response(),
        }
    } else {
        (StatusCode::NOT_FOUND, "Collection not found").into_response()
    }
}

pub(super) async fn get_collection_digest(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
) -> impl IntoResponse {
    let (owner, col_name) =
        match resolve_http_collection(&ctx, &name, crate::security::UserRole::ReadOnly) {
            Ok(res) => res,
            Err(status) => return status.into_response(),
        };

    if let Some(col) = manager.get(&owner, &col_name).await {
        let clock = manager.tick_cluster_clock();
        let digest =
            crate::sync::CollectionDigest::new(col_name, clock, col.count(), col.buckets());
        Json(digest).into_response()
    } else {
        (StatusCode::NOT_FOUND, "Collection not found").into_response()
    }
}
