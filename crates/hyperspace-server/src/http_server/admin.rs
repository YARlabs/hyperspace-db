//! Maintenance, logs, caches and cluster information.

#[allow(clippy::wildcard_imports)] // one module, split over files
use super::*;

pub(super) async fn get_logs(Extension(ctx): Extension<RequestContext>) -> Json<Vec<String>> {
    let logs = crate::audit_log::get_tenant_logs(&ctx.user_id, ctx.is_admin);
    Json(logs)
}

pub(super) async fn rebuild_collection_http(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    payload: Option<Json<RebuildPayload>>,
) -> impl IntoResponse {
    let (owner, col_name) =
        match resolve_http_collection(&ctx, &name, crate::security::UserRole::ReadWrite) {
            Ok(res) => res,
            Err(status) => return status.into_response(),
        };

    let filter =
        payload
            .and_then(|Json(p)| p.filter_query)
            .map(|f| hyperspace_core::VacuumFilterQuery {
                key: f.key,
                op: f.op.into(),
                value: f.value,
            });

    match manager
        .rebuild_collection_with_filter(&owner, &col_name, filter)
        .await
    {
        Ok(()) => StatusCode::OK.into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e).into_response(),
    }
}

#[derive(serde::Deserialize)]
pub(super) struct RebuildPayload {
    pub(super) filter_query: Option<RebuildFilterQuery>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum RebuildOp {
    Lt,
    Lte,
    Gt,
    Gte,
    Eq,
    Ne,
}

impl From<RebuildOp> for hyperspace_core::VacuumFilterOp {
    fn from(op: RebuildOp) -> Self {
        match op {
            RebuildOp::Lt => Self::Lt,
            RebuildOp::Lte => Self::Lte,
            RebuildOp::Gt => Self::Gt,
            RebuildOp::Gte => Self::Gte,
            RebuildOp::Eq => Self::Eq,
            RebuildOp::Ne => Self::Ne,
        }
    }
}

#[derive(serde::Deserialize)]
pub(super) struct RebuildFilterQuery {
    pub(super) key: String,
    pub(super) op: RebuildOp,
    pub(super) value: f64,
}

pub(super) async fn trigger_vacuum_http(
    State((_manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
) -> impl IntoResponse {
    if !ctx.is_admin {
        return (StatusCode::FORBIDDEN, "Admin access required").into_response();
    }

    // 1. Refresh jemalloc statistics (if jemalloc active)
    let _ = epoch::advance();

    // 2. Perform global purge via mallctl if active
    let _ = unsafe { tikv_jemalloc_ctl::raw::update(b"arena.4096.purge\0", ()) };

    #[cfg(target_os = "linux")]
    unsafe {
        extern "C" {
            fn malloc_trim(pad: usize) -> i32;
        }
        malloc_trim(0);
    }

    Json(serde_json::json!({
        "status": "Success",
        "message": "System memory purged and returned to OS"
    }))
    .into_response()
}

pub(super) async fn trigger_snapshot_http(
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
) -> impl IntoResponse {
    if !ctx.is_admin {
        return (StatusCode::FORBIDDEN, "Admin access required").into_response();
    }

    let active_collections = manager.list_active_collections();
    let mut successes = std::collections::HashMap::new();
    let mut failures = std::collections::HashMap::new();

    for (name, collection) in active_collections {
        match collection.create_snapshot().await {
            Ok(()) => {
                successes.insert(name, "Ok".to_string());
            }
            Err(e) => {
                failures.insert(name, e);
            }
        }
    }

    if !failures.is_empty() {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "status": "Error",
                "message": "Failed to create snapshots for some collections.",
                "errors": failures,
                "successes": successes
            })),
        )
            .into_response();
    }

    Json(serde_json::json!({
        "status": "Success",
        "message": "System snapshots created successfully.",
        "collections": successes
    }))
    .into_response()
}

pub(super) async fn get_usage_report_http(
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
) -> impl IntoResponse {
    if !ctx.is_admin {
        return (StatusCode::FORBIDDEN, "Admin access required").into_response();
    }
    let report = manager.get_usage_report();
    Json(report).into_response()
}

// ─── Delta Sync HTTP Handlers (Task 2.1) ──────────────────────────────────

/// GET /api/swarm/peers
///
/// Returns all currently known gossip peers with their sync status.
/// The list is derived from the live PeerRegistry (gossip engine).
/// Stale peers (not seen for >30s) are automatically excluded.
pub(super) async fn get_swarm_peers(
    Extension(registry): Extension<Arc<Option<PeerRegistry>>>,
) -> impl IntoResponse {
    #[derive(serde::Serialize)]
    struct SwarmStatus {
        peers: Vec<crate::gossip::PeerInfo>,
        peer_count: usize,
        gossip_enabled: bool,
        replication_enabled: bool,
    }

    let registry_opt = registry.as_ref();
    let (peers, gossip_enabled) = if let Some(reg) = registry_opt {
        let guard = reg.read().await;
        let peers: Vec<_> = guard.values().filter(|p| !p.is_stale()).cloned().collect();
        (peers, true)
    } else {
        (vec![], false)
    };

    let replication_enabled = SERVER_INFO.get().is_some_and(|i| i.replication_allowed);

    let count = peers.len();
    Json(SwarmStatus {
        peers,
        peer_count: count,
        gossip_enabled,
        replication_enabled,
    })
    .into_response()
}

/// Storage format, the copy from before an upgrade, and where chunks are kept.
pub(super) async fn get_storage_http() -> Response {
    let dir = crate::storage_util::data_dir();
    let info = tokio::task::spawn_blocking(move || crate::upgrade::info(&dir)).await;
    match info {
        Ok(Ok(info)) => Json(serde_json::json!({
            "storage": info,
            "tiering_compiled": cfg!(feature = "s3-tiering"),
            "backend": std::env::var("HS_STORAGE_BACKEND").unwrap_or_else(|_| "local".to_string()),
        }))
        .into_response(),
        Ok(Err(e)) => (StatusCode::INTERNAL_SERVER_ERROR, e).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

pub(super) static TRAJECTORY_HISTORY: OnceLock<tokio::sync::RwLock<Vec<serde_json::Value>>> =
    OnceLock::new();

pub(super) fn get_trajectory_history() -> &'static tokio::sync::RwLock<Vec<serde_json::Value>> {
    TRAJECTORY_HISTORY.get_or_init(|| tokio::sync::RwLock::new(Vec::with_capacity(1000)))
}

pub(super) async fn stream_trajectory_sse(
    Extension(tx): Extension<broadcast::Sender<EventMessage>>,
) -> Sse<impl tokio_stream::Stream<Item = Result<Event, std::convert::Infallible>>> {
    let mut rx = tx.subscribe();

    let stream = async_stream::stream! {
        while let Ok(msg) = rx.recv().await {
            // Save to history as JSON Value
            if let Ok(json) = serde_json::to_value(&msg) {
                let mut history = get_trajectory_history().write().await;
                if history.len() >= 1000 { history.remove(0); }
                history.push(json);
            }

            let json_str = serde_json::to_string(&msg).unwrap_or_default();
            yield Ok(Event::default().data(json_str));
        }
    };

    Sse::new(stream).keep_alive(axum::response::sse::KeepAlive::default())
}

pub(super) async fn get_trajectory_history_http() -> impl IntoResponse {
    let history = get_trajectory_history().read().await;
    Json(history.clone())
}

pub(super) async fn health_check_http() -> impl IntoResponse {
    Json(serde_json::json!({ "status": "ONLINE" }))
}

pub(super) async fn get_cache_stats_http(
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

    // Do NOT wake up idle collections just to report cache stats.
    if let Some(col) = manager.get_active_no_lru(&owner, &col_name) {
        match col.cache_stats() {
            Ok(stats_json) => {
                if let Ok(value) = serde_json::from_str::<serde_json::Value>(&stats_json) {
                    Json(value).into_response()
                } else {
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "Failed to parse cache stats",
                    )
                        .into_response()
                }
            }
            Err(e) => (StatusCode::BAD_REQUEST, e).into_response(),
        }
    } else if manager.get_metadata_no_wake(&owner, &col_name).is_some() {
        // Idle collection: cache is cold/empty, return zeros without waking up
        Json(serde_json::json!({
            "l1_size": 0,
            "l1_hit_rate": 0.0,
            "l2_index_size": 0,
            "l2_hit_rate": 0.0,
            "estimated_memory_bytes": 0,
            "tombstone_count": 0,
            "pending_rebuild": 0,
            "status": "idle"
        }))
        .into_response()
    } else {
        (StatusCode::NOT_FOUND, "Collection not found").into_response()
    }
}

pub(super) async fn clear_cache_http(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
) -> impl IntoResponse {
    let (owner, col_name) =
        match resolve_http_collection(&ctx, &name, crate::security::UserRole::ReadWrite) {
            Ok(res) => res,
            Err(status) => return status.into_response(),
        };

    if let Some(col) = manager.get(&owner, &col_name).await {
        match col.cache_clear() {
            Ok(()) => Json(serde_json::json!({ "status": "success" })).into_response(),
            Err(e) => (StatusCode::BAD_REQUEST, e).into_response(),
        }
    } else {
        (StatusCode::NOT_FOUND, "Collection not found").into_response()
    }
}

#[derive(serde::Deserialize)]
pub(super) struct UpdateCacheConfigReq {
    pub(super) policy: String,
    pub(super) ann_threshold: Option<f64>,
}

pub(super) async fn update_cache_config_http(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Json(payload): Json<UpdateCacheConfigReq>,
) -> impl IntoResponse {
    let (owner, col_name) =
        match resolve_http_collection(&ctx, &name, crate::security::UserRole::ReadWrite) {
            Ok(res) => res,
            Err(status) => return status.into_response(),
        };

    if let Some(col) = manager.get(&owner, &col_name).await {
        match col.cache_update_config(payload.policy, payload.ann_threshold) {
            Ok(()) => Json(serde_json::json!({ "status": "success" })).into_response(),
            Err(e) => (StatusCode::BAD_REQUEST, e).into_response(),
        }
    } else {
        (StatusCode::NOT_FOUND, "Collection not found").into_response()
    }
}

/// Backups in `HS_BACKUP_DIR`, and whether one is being made.
pub(super) async fn list_backups_http(
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
) -> Response {
    let root = crate::backup::root(manager.base_path());
    let shown = root.display().to_string();
    let backups = tokio::task::spawn_blocking(move || crate::backup::list(&root)).await;
    Json(serde_json::json!({
        "directory": shown,
        "running": manager.backups.is_running(),
        "last_error": manager.backups.last_error(),
        "backups": backups.unwrap_or_default(),
    }))
    .into_response()
}

#[derive(serde::Deserialize)]
pub(super) struct CreateBackupQuery {
    /// Answer when the backup is complete instead of at once.
    #[serde(default)]
    wait: bool,
}

pub(super) async fn create_backup_http(
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Query(query): Query<CreateBackupQuery>,
) -> Response {
    if manager.backups.is_running() {
        return (StatusCode::CONFLICT, "Another backup is running").into_response();
    }
    // Goes on when the client disconnects.
    let task = tokio::spawn(async move { crate::backup::create(&manager).await });
    if !query.wait {
        let started = serde_json::json!({ "status": "started" });
        return (StatusCode::ACCEPTED, Json(started)).into_response();
    }
    match task.await {
        Ok(Ok(info)) => Json(info).into_response(),
        Ok(Err(e)) => (StatusCode::INTERNAL_SERVER_ERROR, e).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

pub(super) async fn delete_backup_http(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
) -> Response {
    let root = crate::backup::root(manager.base_path());
    match tokio::task::spawn_blocking(move || crate::backup::delete(&root, &name)).await {
        Ok(Ok(())) => StatusCode::NO_CONTENT.into_response(),
        Ok(Err(e)) => (StatusCode::NOT_FOUND, e).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

#[derive(serde::Deserialize)]
pub(super) struct RestoreReq {
    /// Name as the backup lists it, or without the owner for one of the caller's collections.
    collection: String,
    /// Name for the restored collection; without it the old name, which must be free.
    new_name: Option<String>,
}

pub(super) async fn restore_backup_http(
    Path(backup): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Json(req): Json<RestoreReq>,
) -> Response {
    if manager.cluster_state.read().await.role == crate::manager::ClusterRole::Follower {
        let hint = "This node is a follower: restore on its leader";
        return (StatusCode::FORBIDDEN, hint).into_response();
    }
    let internal = |name: &str| {
        resolve_http_collection(&ctx, name.trim(), crate::security::UserRole::Admin)
            .map(|(owner, name)| CollectionManager::get_internal_name(&owner, &name))
    };
    let own = internal(&req.collection).unwrap_or_default();
    let source = match crate::backup::find_collection(&manager, &backup, &req.collection, &own) {
        Ok(name) => name,
        Err(e) => return (StatusCode::BAD_REQUEST, e).into_response(),
    };
    let target = match req.new_name.filter(|n| !n.trim().is_empty()) {
        None => source.clone(),
        Some(name) => match internal(&name) {
            Ok(name) => name,
            Err(status) => return status.into_response(),
        },
    };
    match crate::backup::restore_collection(&manager, &backup, &source, &target).await {
        Ok(()) => Json(serde_json::json!({ "collection": target })).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, e).into_response(),
    }
}
