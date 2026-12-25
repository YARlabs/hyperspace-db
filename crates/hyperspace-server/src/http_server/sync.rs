//! Delta synchronization for clients.

#[allow(clippy::wildcard_imports)] // one module, split over files
use super::*;

// The `client_` prefix on all fields mirrors the JSON API schema where all peer
// fields are named client_* to distinguish them from server_* counterparts.
#[allow(clippy::struct_field_names)]
#[derive(serde::Deserialize)]
pub(super) struct SyncHandshakeHttpRequest {
    /// Raw bucket hashes from the client (256 entries).
    pub(super) client_buckets: Vec<u64>,
    /// Client's Lamport clock at time of handshake.
    #[serde(default)]
    pub(super) client_logical_clock: u64,
    /// Total vector count on client side (reserved for future quota checks).
    #[serde(default)]
    #[allow(dead_code)]
    pub(super) client_count: u64,
}

#[derive(serde::Serialize)]
pub(super) struct SyncDiffBucket {
    pub(super) bucket_index: u32,
    pub(super) server_hash: u64,
    pub(super) client_hash: u64,
}

#[derive(serde::Serialize)]
pub(super) struct SyncHandshakeHttpResponse {
    pub(super) diff_buckets: Vec<SyncDiffBucket>,
    pub(super) server_logical_clock: u64,
    pub(super) server_count: u64,
    pub(super) in_sync: bool,
}

pub(super) async fn sync_handshake_http(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Json(body): Json<SyncHandshakeHttpRequest>,
) -> impl IntoResponse {
    let Some(col) =
        open_collection(&manager, &ctx, &name, crate::security::UserRole::ReadOnly).await
    else {
        return (StatusCode::NOT_FOUND, "Collection not found").into_response();
    };

    let server_buckets = col.buckets();
    let server_clock = manager.get_cluster_clock();
    let server_count = col.count() as u64;

    if body.client_buckets.len() != server_buckets.len() {
        return (
            StatusCode::BAD_REQUEST,
            format!(
                "Bucket count mismatch: client={}, server={}",
                body.client_buckets.len(),
                server_buckets.len()
            ),
        )
            .into_response();
    }

    if let Some(reason) = crate::sync::CollectionDigest::untracked(col.count(), &server_buckets) {
        return (StatusCode::CONFLICT, reason).into_response();
    }

    let mut diff_buckets = Vec::new();
    for (i, (client_hash, server_hash)) in body
        .client_buckets
        .iter()
        .zip(server_buckets.iter())
        .enumerate()
    {
        if client_hash != server_hash {
            diff_buckets.push(SyncDiffBucket {
                bucket_index: i as u32,
                server_hash: *server_hash,
                client_hash: *client_hash,
            });
        }
    }

    let in_sync = diff_buckets.is_empty();
    if in_sync {
        tracing::info!(
            "🔄 HTTP SyncHandshake: '{name}' in sync (client_clock={})",
            body.client_logical_clock
        );
    } else {
        tracing::info!(
            "🔄 HTTP SyncHandshake: '{name}' {} dirty buckets",
            diff_buckets.len()
        );
    }

    Json(SyncHandshakeHttpResponse {
        diff_buckets,
        server_logical_clock: server_clock,
        server_count,
        in_sync,
    })
    .into_response()
}

#[derive(serde::Deserialize)]
pub(super) struct SyncPullHttpRequest {
    pub(super) bucket_indices: Vec<u32>,
}

#[derive(serde::Serialize)]
pub(super) struct SyncVectorDataHttp {
    pub(super) id: u32,
    pub(super) vector: Vec<f64>,
    pub(super) metadata: std::collections::HashMap<String, String>,
    pub(super) bucket_index: u32,
}

pub(super) async fn sync_pull_http(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Json(body): Json<SyncPullHttpRequest>,
) -> impl IntoResponse {
    let Some(col) =
        open_collection(&manager, &ctx, &name, crate::security::UserRole::ReadOnly).await
    else {
        return (StatusCode::NOT_FOUND, "Collection not found").into_response();
    };

    if body.bucket_indices.is_empty() {
        return (StatusCode::BAD_REQUEST, "No bucket indices specified").into_response();
    }

    tracing::info!(
        "📥 HTTP SyncPull: '{name}' pulling {} buckets",
        body.bucket_indices.len()
    );

    let vectors = col.peek_buckets(&body.bucket_indices);
    let result: Vec<SyncVectorDataHttp> = vectors
        .into_iter()
        .map(|(id, vector, metadata)| {
            let bucket_index = (id as usize % crate::sync::SYNC_BUCKETS) as u32;
            SyncVectorDataHttp {
                id,
                vector,
                metadata,
                bucket_index,
            }
        })
        .collect();

    tracing::info!(
        "📥 HTTP SyncPull: '{name}' returning {} vectors",
        result.len()
    );
    Json(result).into_response()
}

// ─── P2P Swarm API (Task 3.4) ──────────────────────────────────────────────
