//! Graph navigation, user edges and generation checks.

#[allow(clippy::wildcard_imports)] // one module, split over files
use super::*;

#[derive(serde::Deserialize)]
pub(super) struct GraphNodeQuery {
    pub(super) id: u32,
    pub(super) layer: Option<usize>,
}

#[derive(serde::Deserialize)]
pub(super) struct GraphNeighborsQuery {
    pub(super) id: u32,
    pub(super) layer: Option<usize>,
    pub(super) limit: Option<usize>,
    pub(super) offset: Option<usize>,
}

#[derive(serde::Deserialize)]
pub(super) struct GraphTraverseReq {
    pub(super) start_id: u32,
    pub(super) layer: Option<usize>,
    pub(super) max_depth: Option<usize>,
    pub(super) max_nodes: Option<usize>,
    pub(super) filter: Option<HashMap<String, String>>,
    pub(super) filters: Option<Vec<HttpFilter>>,
}

#[derive(serde::Deserialize)]
pub(super) struct GraphClustersReq {
    pub(super) layer: Option<usize>,
    pub(super) min_cluster_size: Option<usize>,
    pub(super) max_clusters: Option<usize>,
    pub(super) max_nodes: Option<usize>,
}

pub(super) async fn graph_get_node(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Query(q): Query<GraphNodeQuery>,
) -> impl IntoResponse {
    let layer = q.layer.unwrap_or(0);
    if let Some(col) =
        open_collection(&manager, &ctx, &name, crate::security::UserRole::ReadOnly).await
    {
        match graph_node_from_collection(&col, q.id, layer, 128, 0) {
            Ok(node) => Json(node).into_response(),
            Err(e) => (StatusCode::BAD_REQUEST, e).into_response(),
        }
    } else {
        (StatusCode::NOT_FOUND, "Collection not found").into_response()
    }
}

pub(super) async fn graph_get_neighbors(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Query(q): Query<GraphNeighborsQuery>,
) -> impl IntoResponse {
    let layer = q.layer.unwrap_or(0);
    let limit = q.limit.unwrap_or(64).min(512);
    let offset = q.offset.unwrap_or(0);
    if let Some(col) =
        open_collection(&manager, &ctx, &name, crate::security::UserRole::ReadOnly).await
    {
        match col.graph_neighbors(q.id, layer, limit.saturating_add(offset)) {
            Ok(neighbors) => {
                let nodes: Vec<HttpGraphNode> = neighbors
                    .into_iter()
                    .skip(offset)
                    .take(limit)
                    .filter_map(|id| graph_node_from_collection(&col, id, layer, 64, 0).ok())
                    .collect();
                Json(nodes).into_response()
            }
            Err(e) => (StatusCode::BAD_REQUEST, e).into_response(),
        }
    } else {
        (StatusCode::NOT_FOUND, "Collection not found").into_response()
    }
}

pub(super) async fn graph_get_parents(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Query(q): Query<GraphNeighborsQuery>,
) -> impl IntoResponse {
    let layer = q.layer.unwrap_or(0);
    let limit = q.limit.unwrap_or(32).min(256);
    if let Some(col) =
        open_collection(&manager, &ctx, &name, crate::security::UserRole::ReadOnly).await
    {
        match col.graph_parents(q.id, layer, limit) {
            Ok(ids) => {
                let nodes: Vec<HttpGraphNode> = ids
                    .into_iter()
                    .filter_map(|id| graph_node_from_collection(&col, id, layer, 64, 0).ok())
                    .collect();
                Json(nodes).into_response()
            }
            Err(e) => (StatusCode::BAD_REQUEST, e).into_response(),
        }
    } else {
        (StatusCode::NOT_FOUND, "Collection not found").into_response()
    }
}

pub(super) async fn graph_traverse(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Json(payload): Json<GraphTraverseReq>,
) -> impl IntoResponse {
    let layer = payload.layer.unwrap_or(0);
    let max_depth = payload.max_depth.unwrap_or(2).min(8);
    let max_nodes = payload.max_nodes.unwrap_or(256).min(10_000);
    let exact_filter = payload.filter.unwrap_or_default();
    let complex_filters = convert_filters(payload.filters);
    if let Some(col) =
        open_collection(&manager, &ctx, &name, crate::security::UserRole::ReadOnly).await
    {
        match col.graph_traverse(payload.start_id, layer, max_depth, max_nodes, usize::MAX) {
            Ok(ids) => {
                let nodes: Vec<HttpGraphNode> = ids
                    .into_iter()
                    .filter(|id| {
                        if exact_filter.is_empty() && complex_filters.is_empty() {
                            return true;
                        }
                        let meta = col.metadata_by_id(*id);
                        graph_match_filters(&meta, &exact_filter, &complex_filters)
                    })
                    .filter_map(|id| graph_node_from_collection(&col, id, layer, 64, 0).ok())
                    .collect();
                Json(nodes).into_response()
            }
            Err(e) => (StatusCode::BAD_REQUEST, e).into_response(),
        }
    } else {
        (StatusCode::NOT_FOUND, "Collection not found").into_response()
    }
}

pub(super) async fn graph_clusters(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Json(payload): Json<GraphClustersReq>,
) -> impl IntoResponse {
    let layer = payload.layer.unwrap_or(0);
    let min_cluster_size = payload.min_cluster_size.unwrap_or(3).max(1);
    let max_clusters = payload.max_clusters.unwrap_or(32).min(256);
    let max_nodes = payload.max_nodes.unwrap_or(10_000).min(200_000);
    if let Some(col) =
        open_collection(&manager, &ctx, &name, crate::security::UserRole::ReadOnly).await
    {
        match col.graph_clusters(layer, min_cluster_size, max_clusters, max_nodes) {
            Ok(clusters) => Json(clusters).into_response(),
            Err(e) => (StatusCode::BAD_REQUEST, e).into_response(),
        }
    } else {
        (StatusCode::NOT_FOUND, "Collection not found").into_response()
    }
}

#[derive(serde::Deserialize)]
pub(super) struct GraphSubsumptionQuery {
    pub(super) root_id: u32,
    pub(super) max_depth: Option<u32>,
}

pub(super) async fn graph_get_subsumption_tree(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Query(q): Query<GraphSubsumptionQuery>,
) -> impl IntoResponse {
    let max_depth = q.max_depth.unwrap_or(3).min(10);
    if let Some(col) =
        open_collection(&manager, &ctx, &name, crate::security::UserRole::ReadOnly).await
    {
        match col.graph_traverse(q.root_id, 0, max_depth as usize, 1000, 10) {
            Ok(ids) => {
                let nodes: Vec<HttpGraphNode> = ids
                    .into_iter()
                    .filter_map(|id| graph_node_from_collection(&col, id, 0, 64, 0).ok())
                    .collect();
                Json(nodes).into_response()
            }
            Err(e) => (StatusCode::BAD_REQUEST, e).into_response(),
        }
    } else {
        (StatusCode::NOT_FOUND, "Collection not found").into_response()
    }
}

// --- Native Vector-Graph (KAG) HTTP Handlers ---

#[derive(serde::Deserialize)]
pub struct HttpLinkRequest {
    pub source_id: u32,
    pub target_id: u32,
    pub relation: String,
    #[serde(default = "default_link_weight")]
    pub weight: f32,
}

pub(super) fn default_link_weight() -> f32 {
    1.0
}

#[derive(serde::Deserialize)]
pub struct HttpLinkBatchRequest {
    pub edges: Vec<HttpLinkRequest>,
}

#[derive(serde::Deserialize)]
pub struct HttpUnlinkRequest {
    pub source_id: u32,
    pub target_id: u32,
    pub relation: String,
}

#[derive(serde::Deserialize)]
pub struct HttpInduceRequest {
    pub rules: Vec<hyperspace_core::graph::MetadataInductionRule>,
}

pub(super) async fn graph_link_http(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Json(payload): Json<HttpLinkRequest>,
) -> impl IntoResponse {
    if let Some(col) =
        open_collection(&manager, &ctx, &name, crate::security::UserRole::ReadWrite).await
    {
        let rel = hyperspace_core::graph::EdgeRelation::from_str_label(&payload.relation);
        match col.graph_link(payload.source_id, payload.target_id, rel, payload.weight) {
            Ok(()) => (StatusCode::OK, Json(serde_json::json!({ "status": "OK" }))).into_response(),
            Err(e) => (StatusCode::BAD_REQUEST, e).into_response(),
        }
    } else {
        (StatusCode::NOT_FOUND, "Collection not found").into_response()
    }
}

#[derive(serde::Deserialize)]
pub(super) struct GraphLinksQuery {
    id: u32,
    limit: Option<usize>,
}

/// Explicit edges from and to a point.
pub(super) async fn graph_links_http(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Query(q): Query<GraphLinksQuery>,
) -> impl IntoResponse {
    let Some(col) =
        open_collection(&manager, &ctx, &name, crate::security::UserRole::ReadOnly).await
    else {
        return (StatusCode::NOT_FOUND, "Collection not found").into_response();
    };
    let edges = col.graph_edges_of(q.id);
    let total = edges.len();
    let shown: Vec<serde_json::Value> = edges
        .into_iter()
        .take(q.limit.unwrap_or(100).min(1000))
        .map(|(source_id, target_id, relation, weight)| {
            serde_json::json!({
                "source_id": source_id,
                "target_id": target_id,
                "relation": hyperspace_core::graph::EdgeRelation::label(relation),
                "weight": weight,
            })
        })
        .collect();
    Json(serde_json::json!({ "total": total, "edges": shown })).into_response()
}

pub(super) async fn graph_link_batch_http(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Json(payload): Json<HttpLinkBatchRequest>,
) -> impl IntoResponse {
    if let Some(col) =
        open_collection(&manager, &ctx, &name, crate::security::UserRole::ReadWrite).await
    {
        let edges: Vec<(u32, u32, u16, f32)> = payload
            .edges
            .into_iter()
            .map(|e| {
                let rel = hyperspace_core::graph::EdgeRelation::from_str_label(&e.relation);
                (e.source_id, e.target_id, rel, e.weight)
            })
            .collect();
        match col.graph_link_batch(&edges) {
            Ok(count) => (
                StatusCode::OK,
                Json(serde_json::json!({ "status": "OK", "edges_linked": count })),
            )
                .into_response(),
            Err(e) => (StatusCode::BAD_REQUEST, e).into_response(),
        }
    } else {
        (StatusCode::NOT_FOUND, "Collection not found").into_response()
    }
}

pub(super) async fn graph_unlink_http(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Json(payload): Json<HttpUnlinkRequest>,
) -> impl IntoResponse {
    if let Some(col) =
        open_collection(&manager, &ctx, &name, crate::security::UserRole::ReadWrite).await
    {
        let rel = hyperspace_core::graph::EdgeRelation::from_str_label(&payload.relation);
        match col.graph_unlink(payload.source_id, payload.target_id, rel) {
            Ok(removed) => (
                StatusCode::OK,
                Json(serde_json::json!({ "status": if removed { "OK" } else { "NOT_FOUND" } })),
            )
                .into_response(),
            Err(e) => (StatusCode::BAD_REQUEST, e).into_response(),
        }
    } else {
        (StatusCode::NOT_FOUND, "Collection not found").into_response()
    }
}

pub(super) async fn graph_induce_http(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Json(payload): Json<HttpInduceRequest>,
) -> impl IntoResponse {
    if let Some(col) =
        open_collection(&manager, &ctx, &name, crate::security::UserRole::ReadWrite).await
    {
        match col.graph_induce_from_metadata(&payload.rules) {
            Ok(count) => (
                StatusCode::OK,
                Json(serde_json::json!({ "status": "OK", "edges_created": count })),
            )
                .into_response(),
            Err(e) => (StatusCode::BAD_REQUEST, e).into_response(),
        }
    } else {
        (StatusCode::NOT_FOUND, "Collection not found").into_response()
    }
}

// --- Tribunal Router (Geometric Hallucination Prevention) Handlers ---

#[derive(serde::Deserialize)]
pub struct HttpVerifyGenerationRequest {
    pub llm_answer: String,
    #[serde(default)]
    pub context_ids: Vec<String>,
    pub collection: Option<String>,
    pub max_distance_threshold: Option<f64>,
    pub check_geodesic: Option<bool>,
}

#[derive(serde::Serialize)]
pub struct HttpVerifyGenerationResponse {
    pub trust_score: f64,
    pub is_valid: bool,
    pub min_distance: f64,
    pub avg_distance: f64,
    pub geodesic_distance: f64,
    pub geodesic_hops: u32,
    pub cone_satisfied: bool,
    pub details: String,
    pub resolved_context_ids: Vec<u32>,
}

pub(super) async fn verify_generation_http(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Json(payload): Json<HttpVerifyGenerationRequest>,
) -> Response {
    verify_generation(&manager, &ctx, name, payload).await
}

pub(super) async fn verify_generation_global_http(
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Json(payload): Json<HttpVerifyGenerationRequest>,
) -> Response {
    let name = payload
        .collection
        .clone()
        .unwrap_or_else(|| "default".to_string());
    verify_generation(&manager, &ctx, name, payload).await
}

async fn verify_generation(
    manager: &CollectionManager,
    ctx: &RequestContext,
    name: String,
    payload: HttpVerifyGenerationRequest,
) -> Response {
    let role = crate::security::UserRole::ReadOnly;
    let Some(col) = open_collection(manager, ctx, &name, role).await else {
        return (StatusCode::NOT_FOUND, "Collection not found").into_response();
    };
    let request = hyperspace_proto::hyperspace::VerifyGenerationRequest {
        collection: name,
        llm_answer: payload.llm_answer,
        context_ids: payload.context_ids,
        max_distance_threshold: payload.max_distance_threshold,
        check_geodesic: payload.check_geodesic,
    };
    let result = crate::tribunal::verify_generation_against_context_with_vectorizer(
        &*col,
        request,
        manager.plugins.embed_vectorizer().as_ref(),
    )
    .await;
    match result {
        Ok(res) => Json(HttpVerifyGenerationResponse {
            trust_score: res.trust_score,
            is_valid: res.is_valid,
            min_distance: res.min_distance,
            avg_distance: res.avg_distance,
            geodesic_distance: res.geodesic_distance,
            geodesic_hops: res.geodesic_hops,
            cone_satisfied: res.cone_satisfied,
            details: res.details,
            resolved_context_ids: res.resolved_context_ids,
        })
        .into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e).into_response(),
    }
}

#[derive(serde::Deserialize)]
pub(super) struct GraphExploreQuery {
    pub(super) start_id: u32,
    pub(super) max_depth: Option<u32>,
    pub(super) max_nodes: Option<u32>,
}

pub(super) async fn graph_explore_http(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Query(q): Query<GraphExploreQuery>,
) -> impl IntoResponse {
    let max_depth = q.max_depth.unwrap_or(2).min(5);
    let max_nodes = q.max_nodes.unwrap_or(256).min(2000);
    if let Some(col) =
        open_collection(&manager, &ctx, &name, crate::security::UserRole::ReadOnly).await
    {
        match col.graph_traverse(q.start_id, 0, max_depth as usize, max_nodes as usize, 10) {
            Ok(ids) => {
                let nodes: Vec<HttpGraphNode> = ids
                    .into_iter()
                    .filter_map(|id| graph_node_from_collection(&col, id, 0, 64, 0).ok())
                    .collect();
                Json(nodes).into_response()
            }
            Err(e) => (StatusCode::BAD_REQUEST, e).into_response(),
        }
    } else {
        (StatusCode::NOT_FOUND, "Collection not found").into_response()
    }
}
