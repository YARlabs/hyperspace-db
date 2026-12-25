//! Reading and changing points: search, scroll, payloads.

#[allow(clippy::wildcard_imports)] // one module, split over files
use super::*;

#[derive(serde::Deserialize)]
pub(super) struct PeekParams {
    pub(super) limit: Option<usize>,
    pub(super) offset: Option<usize>,
    /// Reserved: filter results to entries with logical_clock <= until_clock.
    #[allow(dead_code)]
    pub(super) until_clock: Option<u64>,
}

#[derive(serde::Deserialize)]
pub(super) struct PeekPayload {
    pub(super) limit: Option<usize>,
    pub(super) offset: Option<usize>,
    #[allow(dead_code)]
    pub(super) filter: Option<serde_json::Value>,
}

type PeekedPoint = (u32, Vec<f64>, HashMap<String, String>);

/// Drops the storage copies of typed values; `metadata` has them as text.
fn without_typed_keys(mut points: Vec<PeekedPoint>) -> Vec<PeekedPoint> {
    for (_, _, metadata) in &mut points {
        metadata.retain(|key, _| !key.starts_with(TYPED_META_PREFIX));
    }
    points
}

pub(super) async fn peek_collection_post(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Json(payload): Json<PeekPayload>,
) -> impl IntoResponse {
    let limit = payload.limit.unwrap_or(50).min(250);
    let offset = payload.offset.unwrap_or(0);

    let (owner, col_name) =
        match resolve_http_collection(&ctx, &name, crate::security::UserRole::ReadOnly) {
            Ok(res) => res,
            Err(status) => return status.into_response(),
        };

    if let Some(col) = manager.get(&owner, &col_name).await {
        let items = without_typed_keys(col.peek(limit, offset));
        Json(items).into_response()
    } else {
        (StatusCode::NOT_FOUND, "Collection not found").into_response()
    }
}

pub(super) async fn peek_collection(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Query(params): Query<PeekParams>,
) -> impl IntoResponse {
    let limit = params.limit.unwrap_or(50).min(250);
    let offset = params.offset.unwrap_or(0);

    let (owner, col_name) =
        match resolve_http_collection(&ctx, &name, crate::security::UserRole::ReadOnly) {
            Ok(res) => res,
            Err(status) => return status.into_response(),
        };

    if let Some(col) = manager.get(&owner, &col_name).await {
        let items = without_typed_keys(col.peek(limit, offset));
        Json(items).into_response()
    } else {
        (StatusCode::NOT_FOUND, "Collection not found").into_response()
    }
}

pub(super) async fn analyze_collection_geometry(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
) -> impl IntoResponse {
    if let Some(col) =
        open_collection(&manager, &ctx, &name, crate::security::UserRole::ReadOnly).await
    {
        // Peek up to 500 vectors for analysis
        let samples = col.peek(500, 0);
        let vectors: Vec<Vec<f64>> = samples.into_iter().map(|(_, v, _)| v).collect();

        let (delta, recommendation) =
            hyperspace_core::gromov::analyze_delta_hyperbolicity(&vectors, 1000);

        Json(serde_json::json!({
            "delta": delta,
            "recommendation": recommendation,
            "samples": vectors.len(),
            "metric": col.metric_name()
        }))
        .into_response()
    } else {
        (StatusCode::NOT_FOUND, "Collection not found").into_response()
    }
}

pub(super) async fn analyze_raw_geometry(
    Json(req): Json<AnalyzeRawGeometryReq>,
) -> impl IntoResponse {
    if req.vectors.is_empty() {
        return (StatusCode::BAD_REQUEST, "No vectors provided").into_response();
    }

    // Default to 1000 samples for analysis
    let (delta, recommendation) =
        hyperspace_core::gromov::analyze_delta_hyperbolicity(&req.vectors, 1000);

    Json(serde_json::json!({
        "delta": delta,
        "recommendation": recommendation,
        "samples": req.vectors.len()
    }))
    .into_response()
}

#[derive(serde::Deserialize)]
pub struct AnalyzeRawGeometryReq {
    pub vectors: Vec<Vec<f64>>,
}

#[derive(serde::Deserialize)]
pub(super) struct SearchReq {
    pub(super) vector: Vec<f64>,
    pub(super) top_k: Option<usize>,
    pub(super) filter: Option<HashMap<String, String>>,
    pub(super) filters: Option<Vec<HttpFilter>>,
    pub(super) use_wasserstein: Option<bool>,
    pub(super) mrl_dimension: Option<usize>,
    pub(super) include_payload: Option<bool>,
    pub(super) weights: Option<HashMap<String, f32>>,
    /// Per-request HNSW beam width; omitted = the collection's `ef_search`.
    pub(super) ef_search: Option<usize>,
    /// Also return the points that edges connect to the hits within this many steps.
    pub(super) graph_depth: Option<usize>,
    /// At most this many connected points (default 50).
    pub(super) graph_limit: Option<usize>,
}

impl SearchReq {
    fn params(&self) -> SearchParams {
        SearchParams {
            top_k: self.top_k.unwrap_or(10),
            ef_search: hyperspace_core::request_ef_search(self.ef_search),
            use_wasserstein: self.use_wasserstein.unwrap_or(false),
            mrl_dimension: self.mrl_dimension,
            include_payload: self.include_payload.unwrap_or(false),
            component_weights: self.weights.clone(),
            graph_depth: self.graph_depth.unwrap_or(0),
            graph_limit: self.graph_limit.unwrap_or(0),
            ..Default::default()
        }
    }
}

/// A filter as JSON, e.g. `{"type": "match", "key": "lang", "value": "en"}`. An unknown type or a
/// missing field is an error: ignoring it would silently return points that do not match.
#[derive(serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(super) enum HttpFilter {
    Match {
        key: String,
        value: String,
    },
    Prefix {
        key: String,
        prefix: String,
    },
    Range {
        key: String,
        gte: Option<f64>,
        lte: Option<f64>,
    },
    InCone {
        axes: Vec<f64>,
        apertures: Vec<f64>,
        cen: f64,
    },
    InBox {
        min_bounds: Vec<f64>,
        max_bounds: Vec<f64>,
    },
    InBall {
        center: Vec<f64>,
        radius: f64,
    },
    And {
        conditions: Vec<HttpFilter>,
    },
    Or {
        conditions: Vec<HttpFilter>,
    },
    Not {
        condition: Box<HttpFilter>,
    },
}

impl From<HttpFilter> for hyperspace_core::FilterExpr {
    fn from(filter: HttpFilter) -> Self {
        match filter {
            HttpFilter::Match { key, value } => Self::Match { key, value },
            HttpFilter::Prefix { key, prefix } => Self::Prefix { key, prefix },
            HttpFilter::Range { key, gte, lte } => Self::Range { key, gte, lte },
            HttpFilter::InCone {
                axes,
                apertures,
                cen,
            } => Self::InCone {
                axes,
                apertures,
                cen,
            },
            HttpFilter::InBox {
                min_bounds,
                max_bounds,
            } => Self::InBox {
                min_bounds,
                max_bounds,
            },
            HttpFilter::InBall { center, radius } => Self::InBall { center, radius },
            HttpFilter::And { conditions } => Self::And(convert_filters(Some(conditions))),
            HttpFilter::Or { conditions } => Self::Or(convert_filters(Some(conditions))),
            HttpFilter::Not { condition } => Self::Not(Box::new((*condition).into())),
        }
    }
}

pub(super) fn convert_filters(
    filters: Option<Vec<HttpFilter>>,
) -> Vec<hyperspace_core::FilterExpr> {
    filters
        .unwrap_or_default()
        .into_iter()
        .map(Into::into)
        .collect()
}

#[derive(serde::Serialize)]
pub(super) struct HttpGraphNode {
    pub(super) id: u32,
    pub(super) layer: usize,
    pub(super) vector: Option<Vec<f64>>,
    pub(super) neighbors: Vec<u32>,
    pub(super) metadata: HashMap<String, String>,
    pub(super) typed_metadata: HashMap<String, serde_json::Value>,
}

pub(super) fn parse_typed_metadata(
    metadata: &HashMap<String, String>,
) -> (HashMap<String, String>, HashMap<String, serde_json::Value>) {
    let mut plain = HashMap::new();
    let mut typed = HashMap::new();
    for (k, v) in metadata {
        if let Some(raw_key) = k.strip_prefix(TYPED_META_PREFIX) {
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(v) {
                if let Some(val) = json.get("v") {
                    typed.insert(raw_key.to_string(), val.clone());
                }
            }
            continue;
        }
        plain.insert(k.clone(), v.clone());
    }
    (plain, typed)
}

pub(super) fn graph_node_from_collection(
    col: &Arc<dyn hyperspace_core::Collection>,
    id: u32,
    layer: usize,
    limit: usize,
    offset: usize,
) -> Result<HttpGraphNode, String> {
    let neighbors = col
        .graph_neighbors(id, layer, limit.saturating_add(offset))?
        .into_iter()
        .skip(offset)
        .take(limit)
        .collect::<Vec<_>>();
    let meta = col.metadata_by_id(id);
    let (metadata, typed_metadata) = parse_typed_metadata(&meta);
    let vector = col.get_points(&[id]).first().map(|(_, v, _)| v.clone());

    Ok(HttpGraphNode {
        id,
        layer,
        vector,
        neighbors,
        metadata,
        typed_metadata,
    })
}

pub(super) fn graph_match_filters(
    metadata: &HashMap<String, String>,
    exact_filter: &HashMap<String, String>,
    complex_filters: &[hyperspace_core::FilterExpr],
) -> bool {
    let meta_numeric = |key: &str| -> Option<f64> {
        if let Some(raw) = metadata.get(key) {
            return raw.parse::<f64>().ok();
        }
        let typed_key = format!("{TYPED_META_PREFIX}{key}");
        let raw_typed = metadata.get(&typed_key)?;
        let parsed = serde_json::from_str::<serde_json::Value>(raw_typed).ok()?;
        parsed.get("v")?.as_f64()
    };

    for (k, v) in exact_filter {
        match metadata.get(k) {
            Some(actual) if actual == v => {}
            _ => return false,
        }
    }
    for f in complex_filters {
        match f {
            hyperspace_core::FilterExpr::Match { key, value } => match metadata.get(key) {
                Some(actual) if actual == value => {}
                _ => return false,
            },
            hyperspace_core::FilterExpr::Prefix { key, prefix } => match metadata.get(key) {
                Some(actual) if actual.starts_with(prefix) => {}
                _ => return false,
            },
            hyperspace_core::FilterExpr::Range { key, gte, lte } => {
                let Some(val) = meta_numeric(key) else {
                    return false;
                };
                if let Some(min) = gte {
                    if val < *min {
                        return false;
                    }
                }
                if let Some(max) = lte {
                    if val > *max {
                        return false;
                    }
                }
            }
            hyperspace_core::FilterExpr::InCone { .. }
            | hyperspace_core::FilterExpr::InBox { .. }
            | hyperspace_core::FilterExpr::InBall { .. } => {
                // Geometric filters are skipped in purely metadata-based graph traversal matching
            }
            hyperspace_core::FilterExpr::And(_conds) | hyperspace_core::FilterExpr::Or(_conds) => {
                // Use check_meta for recursive logical filters (metadata-only context).
                if !f.check_meta(metadata) {
                    return false;
                }
            }
            hyperspace_core::FilterExpr::Not(_) => {
                if !f.check_meta(metadata) {
                    return false;
                }
            }
        }
    }
    true
}

#[derive(serde::Serialize)]
pub(super) struct SearchResultHit {
    pub(super) id: u32,
    pub(super) distance: f64,
    pub(super) metadata: HashMap<String, String>,
    pub(super) typed_metadata: HashMap<String, serde_json::Value>,
    pub(super) payload: Option<String>,
}

impl SearchResultHit {
    fn from_tuple(
        (id, dist, meta, payload): (u32, f64, HashMap<String, String>, Option<Vec<u8>>),
    ) -> Self {
        let (metadata, typed_metadata) = parse_typed_metadata(&meta);
        let payload = payload.as_ref().map(|p| BASE64_STANDARD.encode(p));
        Self {
            id,
            distance: dist,
            metadata,
            typed_metadata,
            payload,
        }
    }
}

pub(super) async fn search_collection(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Json(payload): Json<SearchReq>,
) -> impl IntoResponse {
    let mut params = payload.params();
    let exact_filter = payload.filter.unwrap_or_default();
    let complex_filters = convert_filters(payload.filters);

    let (owner, col_name) =
        match resolve_http_collection(&ctx, &name, crate::security::UserRole::ReadOnly) {
            Ok(res) => res,
            Err(status) => return status.into_response(),
        };

    if let Some(col) = manager.get(&owner, &col_name).await {
        if let Err(e) = check_dimension(&col, &payload.vector) {
            return e.into_response();
        }
        let mut search_ctx = hyperspace_pdk::SearchContext {
            collection: col_name.clone(),
            metric: col.metric_name().to_string(),
            query: payload.vector,
            filter: exact_filter,
            top_k: params.top_k,
        };
        if let Err(e) = manager.plugins.run_before_search(&mut search_ctx).await {
            return (StatusCode::INTERNAL_SERVER_ERROR, e).into_response();
        }
        params.top_k = search_ctx.top_k;
        match col
            .search(
                &search_ctx.query,
                &search_ctx.filter,
                &complex_filters,
                &params,
            )
            .await
        {
            Ok(res) => {
                let mapped: Vec<SearchResultHit> =
                    res.into_iter().map(SearchResultHit::from_tuple).collect();
                Json(mapped).into_response()
            }
            Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e).into_response(),
        }
    } else {
        (StatusCode::NOT_FOUND, "Collection not found").into_response()
    }
}

#[derive(serde::Deserialize)]
pub(super) struct GetPointsParams {
    pub(super) ids: String,
}

pub(super) async fn get_points_http(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Query(params): Query<GetPointsParams>,
) -> impl IntoResponse {
    let ids: Vec<u32> = params
        .ids
        .split(',')
        .filter_map(|s| s.parse().ok())
        .collect();

    if let Some(col) =
        open_collection(&manager, &ctx, &name, crate::security::UserRole::ReadOnly).await
    {
        let points = col.get_points(&ids);
        let mapped: Vec<serde_json::Value> = points
            .into_iter()
            .map(|(id, vec, meta)| {
                let (metadata, typed_metadata) = parse_typed_metadata(&meta);
                serde_json::json!({
                    "id": id,
                    "vector": vec,
                    "metadata": metadata,
                    "typed_metadata": typed_metadata
                })
            })
            .collect();
        Json(mapped).into_response()
    } else {
        (StatusCode::NOT_FOUND, "Collection not found").into_response()
    }
}

pub(super) async fn delete_point_http(
    Path((name, id)): Path<(String, u32)>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
) -> impl IntoResponse {
    if let Some(col) =
        open_collection(&manager, &ctx, &name, crate::security::UserRole::ReadWrite).await
    {
        match col.delete(id).await {
            Ok(()) => StatusCode::OK.into_response(),
            Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e).into_response(),
        }
    } else {
        (StatusCode::NOT_FOUND, "Collection not found").into_response()
    }
}

#[derive(serde::Deserialize)]
pub(super) struct UpdatePayloadReq {
    pub(super) id: u32,
    #[serde(default)]
    pub(super) metadata: HashMap<String, String>,
    pub(super) typed_metadata: Option<HashMap<String, serde_json::Value>>,
}

pub(super) async fn update_payload_http(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Json(payload): Json<UpdatePayloadReq>,
) -> impl IntoResponse {
    if let Some(col) =
        open_collection(&manager, &ctx, &name, crate::security::UserRole::ReadWrite).await
    {
        let metadata = merge_typed(payload.metadata, payload.typed_metadata);
        match col.update_payload(payload.id, metadata).await {
            Ok(()) => StatusCode::OK.into_response(),
            Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e).into_response(),
        }
    } else {
        (StatusCode::NOT_FOUND, "Collection not found").into_response()
    }
}

#[derive(serde::Deserialize)]
pub(super) struct ScrollReq {
    pub(super) limit: Option<usize>,
    pub(super) offset: Option<usize>,
    pub(super) filters: Option<Vec<HttpFilter>>,
}

pub(super) async fn scroll_http(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Json(payload): Json<ScrollReq>,
) -> impl IntoResponse {
    let limit = payload.limit.unwrap_or(50).min(1000);
    let offset = payload.offset.unwrap_or(0);
    let filters = convert_filters(payload.filters);

    if let Some(col) =
        open_collection(&manager, &ctx, &name, crate::security::UserRole::ReadOnly).await
    {
        let points = col.scroll(limit, offset, &filters);
        let mapped: Vec<serde_json::Value> = points
            .into_iter()
            .map(|(id, vec, meta)| {
                let (metadata, typed_metadata) = parse_typed_metadata(&meta);
                serde_json::json!({
                    "id": id,
                    "vector": vec,
                    "metadata": metadata,
                    "typed_metadata": typed_metadata
                })
            })
            .collect();
        Json(mapped).into_response()
    } else {
        (StatusCode::NOT_FOUND, "Collection not found").into_response()
    }
}

#[derive(serde::Deserialize)]
pub(super) struct CountReq {
    pub(super) filters: Option<Vec<HttpFilter>>,
}

pub(super) async fn count_http(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Json(payload): Json<CountReq>,
) -> impl IntoResponse {
    let filters = convert_filters(payload.filters);

    if let Some(col) =
        open_collection(&manager, &ctx, &name, crate::security::UserRole::ReadOnly).await
    {
        let count = col.count_filtered(&filters);
        Json(serde_json::json!({ "count": count })).into_response()
    } else {
        (StatusCode::NOT_FOUND, "Collection not found").into_response()
    }
}

#[derive(serde::Deserialize)]
pub(super) struct SearchMultiReq {
    pub(super) collections: Vec<String>,
    pub(super) vector: Vec<f64>,
    pub(super) top_k: Option<usize>,
    pub(super) ef_search: Option<usize>,
}

pub(super) async fn search_multi_http(
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Json(payload): Json<SearchMultiReq>,
) -> impl IntoResponse {
    let k = payload.top_k.unwrap_or(10);
    let mut responses = HashMap::new();

    let params = SearchParams {
        top_k: k,
        ef_search: hyperspace_core::request_ef_search(payload.ef_search),
        ..Default::default()
    };
    for name in payload.collections {
        let role = crate::security::UserRole::ReadOnly;
        let Some(col) = open_collection(&manager, &ctx, &name, role).await else {
            let reason = format!("Collection '{name}' not found");
            return (StatusCode::NOT_FOUND, reason).into_response();
        };
        if let Err(e) = check_dimension(&col, &payload.vector) {
            return e.into_response();
        }
        let found = col
            .search(&payload.vector, &HashMap::new(), &[], &params)
            .await;
        match found {
            Ok(hits) => {
                let hits: Vec<_> = hits.into_iter().map(SearchResultHit::from_tuple).collect();
                responses.insert(name, hits);
            }
            Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, e).into_response(),
        }
    }
    Json(responses).into_response()
}

pub(super) async fn search_batch_http(
    Path(name): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Json(payload): Json<SearchBatchReq>,
) -> impl IntoResponse {
    let (owner, col_name) =
        match resolve_http_collection(&ctx, &name, crate::security::UserRole::ReadOnly) {
            Ok(res) => res,
            Err(status) => return status.into_response(),
        };

    if let Some(col) = manager.get(&owner, &col_name).await {
        use futures::{StreamExt, TryStreamExt};
        for search in &payload.searches {
            if let Err(e) = check_dimension(&col, &search.vector) {
                return e.into_response();
            }
        }
        let results = futures::stream::iter(payload.searches)
            .map(|req| {
                let col = Arc::clone(&col);
                async move {
                    let params = req.params();
                    let complex_filters = convert_filters(req.filters);

                    col.search(
                        &req.vector,
                        &req.filter.unwrap_or_default(),
                        &complex_filters,
                        &params,
                    )
                    .await
                    .map(|res| {
                        res.into_iter()
                            .map(SearchResultHit::from_tuple)
                            .collect::<Vec<_>>()
                    })
                }
            })
            .buffered(32)
            .try_collect::<Vec<_>>()
            .await;
        match results {
            Ok(results) => Json(results).into_response(),
            Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e).into_response(),
        }
    } else {
        (StatusCode::NOT_FOUND, "Collection not found").into_response()
    }
}

#[derive(serde::Deserialize)]
pub(super) struct SearchBatchReq {
    pub(super) searches: Vec<SearchReq>,
}
