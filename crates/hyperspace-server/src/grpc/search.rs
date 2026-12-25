//! Vector and text search.

#[allow(clippy::wildcard_imports)] // one module, split over files
use super::*;

impl HyperspaceService {
    pub(super) async fn vectorize(
        &self,
        request: Request<VectorizeRequest>,
    ) -> Result<Response<VectorizeResponse>, Status> {
        let req = request.into_inner();
        if let Some(multi) = &self.vectorizer {
            let vectors = multi
                .vectorize_for(vec![req.text], &req.metric)
                .await
                .map_err(|e| Status::internal(format!("Embedding failed: {e}")))?;
            if vectors.is_empty() {
                return Err(Status::internal("Empty vector result"));
            }
            Ok(Response::new(VectorizeResponse {
                vector: vectors[0].clone(),
            }))
        } else {
            Err(Status::failed_precondition("Embedding engine disabled"))
        }
    }

    pub(super) async fn search_text(
        &self,
        request: Request<SearchTextRequest>,
    ) -> Result<Response<SearchResponse>, Status> {
        let ctx = get_grpc_ctx(&request);
        let req = request.into_inner();

        if let Some(multi) = &self.vectorizer {
            let (owner, col_name) =
                resolve_collection(&ctx, &req.collection, security::UserRole::ReadOnly)?;

            let metric = if let Some(col) = self.manager.get(&owner, &col_name).await {
                col.metric_name().to_string()
            } else {
                "l2".to_string()
            };

            let vectors = multi
                .vectorize_for(vec![req.text], &metric)
                .await
                .map_err(|e| Status::internal(format!("Embedding failed: {e}")))?;

            if vectors.is_empty() {
                return Err(Status::internal("Empty vector result"));
            }
            let vector = vectors[0].clone();

            let exact_filter = req.filter.clone().into_iter().collect();
            let mut complex_filters = Vec::new();
            for f in req.filters {
                if let Some(cond) = f.condition {
                    match cond {
                        hyperspace_proto::hyperspace::filter::Condition::Match(m) => {
                            complex_filters.push(hyperspace_core::FilterExpr::Match {
                                key: m.key,
                                value: m.value,
                            });
                        }
                        hyperspace_proto::hyperspace::filter::Condition::Prefix(p) => {
                            complex_filters.push(hyperspace_core::FilterExpr::Prefix {
                                key: p.key,
                                prefix: p.prefix,
                            });
                        }
                        hyperspace_proto::hyperspace::filter::Condition::Range(r) => {
                            let (gte, lte) = range_bounds_f64(&r);
                            complex_filters.push(hyperspace_core::FilterExpr::Range {
                                key: r.key,
                                gte,
                                lte,
                            });
                        }
                        hyperspace_proto::hyperspace::filter::Condition::InCone(c) => {
                            complex_filters.push(hyperspace_core::FilterExpr::InCone {
                                axes: c.axes,
                                apertures: c.apertures,
                                cen: c.cen,
                            });
                        }
                        hyperspace_proto::hyperspace::filter::Condition::InBox(b) => {
                            complex_filters.push(hyperspace_core::FilterExpr::InBox {
                                min_bounds: b.min_bounds,
                                max_bounds: b.max_bounds,
                            });
                        }
                        hyperspace_proto::hyperspace::filter::Condition::InBall(b) => {
                            complex_filters.push(hyperspace_core::FilterExpr::InBall {
                                center: b.center,
                                radius: b.radius,
                            });
                        }
                        cond => {
                            let f = Filter {
                                condition: Some(cond),
                            };
                            if let Some(expr) = proto_filter_to_expr(f) {
                                complex_filters.push(expr);
                            }
                        }
                    }
                }
            }

            let params = hyperspace_core::SearchParams {
                top_k: req.top_k as usize,
                ef_search: hyperspace_core::request_ef_search(req.ef_search.map(|v| v as usize)),
                hybrid_query: None,
                hybrid_alpha: req.hybrid_alpha,
                component_weights: (!req.component_weights.is_empty())
                    .then(|| req.component_weights.clone()),
                use_wasserstein: false,
                mrl_dimension: None,
                bm25_options: req.bm25_options.as_ref().map(parse_bm25_options),
                fusion_method: req.bm25_options.and_then(|opts| opts.fusion_method),
                include_payload: req.include_payload,
                use_wave: false,
                skip_metadata: false,
                defer_rerank: false,
                graph_depth: req.graph_depth.unwrap_or(0) as usize,
                graph_limit: req.graph_limit.unwrap_or(0) as usize,
            };

            if let Some(col) = self.manager.get(&owner, &col_name).await {
                match col
                    .search(&vector, &exact_filter, &complex_filters, &params)
                    .await
                {
                    Ok(res) => {
                        let output = res
                            .into_iter()
                            .map(|(id, dist, meta, payload)| {
                                let typed_metadata = extract_typed_metadata(&meta);
                                let metadata = strip_internal_metadata(&meta);
                                SearchResult {
                                    id,
                                    distance: dist,
                                    metadata,
                                    typed_metadata,
                                    payload,
                                }
                            })
                            .collect();
                        Ok(Response::new(SearchResponse { results: output }))
                    }
                    Err(e) => Err(Status::internal(e)),
                }
            } else {
                Err(Status::not_found(format!(
                    "Collection '{col_name}' not found"
                )))
            }
        } else {
            Err(Status::failed_precondition("Embedding engine disabled"))
        }
    }

    pub(super) async fn search(
        &self,
        request: Request<SearchRequest>,
    ) -> Result<Response<SearchResponse>, Status> {
        self.manager.record_op();
        let ctx = get_grpc_ctx(&request);

        #[cfg(feature = "depin")]
        if let Some(billing) = &self.billing {
            verify_grpc_ticket(billing, &request)?;
            if billing.metering.is_throttled(&ctx.user_id) {
                return Err(Status::resource_exhausted(
                    "Insufficient balance — top up your account to continue",
                ));
            }
        }

        let req = request.into_inner();
        let (col_name, vector, exact_filter, complex_filters, params) = build_filters(req);

        let (owner, actual_col_name) =
            resolve_collection(&ctx, &col_name, security::UserRole::ReadOnly)?;

        if let Some(col) = self.manager.get(&owner, &actual_col_name).await {
            let mut search_ctx = hyperspace_pdk::SearchContext {
                collection: actual_col_name.clone(),
                metric: col.metric_name().to_string(),
                query: vector,
                filter: exact_filter,
                top_k: params.top_k,
            };
            self.manager
                .plugins
                .run_before_search(&mut search_ctx)
                .await
                .map_err(Status::internal)?;
            let vector = search_ctx.query;
            let exact_filter = search_ctx.filter;
            let mut params = params;
            params.top_k = search_ctx.top_k;

            let wave_requested = params.use_wave;
            let wave_enabled = server_wave_search_enabled();

            let search_fut = async {
                if wave_requested {
                    if !wave_enabled {
                        return Err(Status::failed_precondition(
                            "Server-side wave search is disabled on this server. Enable it by setting HS_SERVER_WAVE_SEARCH_ENABLED=true in .env"
                        ));
                    }
                    let wave_depth = exact_filter
                        .get("wave_depth")
                        .and_then(|v| v.parse::<usize>().ok())
                        .unwrap_or_else(|| {
                            std::env::var("HS_SERVER_WAVE_DEPTH")
                                .ok()
                                .and_then(|v| v.parse::<usize>().ok())
                                .unwrap_or(3)
                        });
                    let wave_damping = std::env::var("HS_SERVER_WAVE_DAMPING")
                        .ok()
                        .and_then(|v| v.parse::<f64>().ok())
                        .unwrap_or(0.85);
                    let wave_sigma = std::env::var("HS_SERVER_WAVE_SIGMA")
                        .ok()
                        .and_then(|v| v.parse::<f64>().ok())
                        .unwrap_or(1.0);
                    let wave_mass_sq = exact_filter
                        .get("wave_mass_sq")
                        .and_then(|v| v.parse::<f64>().ok())
                        .unwrap_or_else(|| {
                            std::env::var("HS_SERVER_WAVE_MASS_SQ")
                                .ok()
                                .and_then(|v| v.parse::<f64>().ok())
                                .unwrap_or(0.1)
                        });
                    let wave_beam_width = std::env::var("HS_SERVER_WAVE_BEAM_WIDTH")
                        .ok()
                        .and_then(|v| v.parse::<usize>().ok())
                        .unwrap_or(200);
                    let wave_qp_strength = exact_filter
                        .get("wave_qp_strength")
                        .and_then(|v| v.parse::<f64>().ok())
                        .unwrap_or_else(|| {
                            std::env::var("HS_SERVER_WAVE_QUERY_POTENTIAL")
                                .ok()
                                .and_then(|v| v.parse::<f64>().ok())
                                .unwrap_or(0.5)
                        });
                    let wave_restart_factor = exact_filter
                        .get("wave_restart_factor")
                        .and_then(|v| v.parse::<f64>().ok())
                        .unwrap_or_else(|| {
                            std::env::var("HS_SERVER_WAVE_RESTART_FACTOR")
                                .ok()
                                .and_then(|v| v.parse::<f64>().ok())
                                .unwrap_or(0.25)
                        });

                    // 1. Klein-Gordon wave diffusion using the original query vector.
                    //    The query-potential field V(x) inside search_diffusive handles
                    //    re-attraction to query-relevant nodes at each step.
                    let top_k_original = params.top_k;

                    let wave_params = crate::wave::WaveInferenceParams {
                        steps: wave_depth,
                        top_k: top_k_original,
                        damping: wave_damping,
                        sigma: wave_sigma,
                        mass_sq: wave_mass_sq,
                        beam_width: wave_beam_width,
                        query_potential_strength: wave_qp_strength,
                        restart_factor: wave_restart_factor,
                        ..Default::default()
                    };

                    let wave_results = crate::wave::WaveInferenceEngine::search_diffusive(
                        col.clone(),
                        &vector,
                        wave_params,
                    )
                    .await
                    .map_err(Status::internal)?;

                    if wave_results.is_empty() {
                        return Ok(vec![]);
                    }

                    let mut node_scores: std::collections::HashMap<u32, f64> =
                        std::collections::HashMap::new();
                    let mut node_metas = std::collections::HashMap::new();

                    for (node_id, energy, meta) in wave_results {
                        node_scores.insert(node_id, energy);
                        node_metas.insert(node_id, meta);
                    }

                    // Sort globally by consensus score descending
                    let mut sorted: Vec<(u32, f64)> = node_scores.into_iter().collect();
                    sorted
                        .sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
                    sorted.truncate(top_k_original);

                    let sorted_ids: Vec<u32> = sorted.iter().map(|(id, _)| *id).collect();
                    let payloads = if params.include_payload {
                        col.fetch_payloads(&sorted_ids).await
                    } else {
                        vec![None; sorted.len()]
                    };

                    let mut final_res = Vec::with_capacity(sorted.len());
                    for (i, (node_id, score)) in sorted.into_iter().enumerate() {
                        let meta = node_metas.remove(&node_id).unwrap_or_default();
                        // Map consensus score back to distance for Tonic SearchResult compatibility
                        let distance = 1.0 / score - 1.0;
                        let payload = payloads[i].clone();
                        final_res.push((node_id, distance, meta, payload));
                    }
                    Ok(final_res)
                } else {
                    col.search(&vector, &exact_filter, &complex_filters, &params)
                        .await
                        .map_err(Status::internal)
                }
            };

            match search_fut.await {
                Ok(res) => {
                    let output: Vec<SearchResult> = res
                        .iter()
                        .map(|(id, dist, meta, payload)| {
                            let typed_metadata = extract_typed_metadata(meta);
                            let metadata = strip_internal_metadata(meta);
                            SearchResult {
                                id: *id,
                                distance: *dist,
                                metadata,
                                typed_metadata,
                                // Sidecar Payload Storage (v3.2): attach blob only if present
                                payload: payload.clone(),
                            }
                        })
                        .collect();

                    // Broadcast to dashboard only if there are active receivers
                    if self.manager.event_tx.receiver_count() > 0 {
                        if let Some(first) = res.first() {
                            use hyperspace_proto::hyperspace::{
                                event_message::Payload, EventMessage, EventType,
                                TrajectoryStepEvent,
                            };
                            let _ = self.manager.event_tx.send(EventMessage {
                                r#type: EventType::TrajectoryStep as i32,
                                payload: Some(Payload::TrajectoryStep(TrajectoryStepEvent {
                                    id: first.0,
                                    collection: col_name,
                                    x: first
                                        .2
                                        .get("_x")
                                        .and_then(|v| v.parse::<f32>().ok())
                                        .unwrap_or(0.0),
                                    y: first
                                        .2
                                        .get("_y")
                                        .and_then(|v| v.parse::<f32>().ok())
                                        .unwrap_or(0.0),
                                    metadata: first.2.clone(),
                                })),
                            });
                        }
                    }

                    // --- DePIN metering hook ---
                    #[cfg(feature = "depin")]
                    if let Some(billing) = &self.billing {
                        let api_key_header = ctx.user_id.clone();
                        if !api_key_header.is_empty() {
                            let payload_bytes: u64 = output
                                .iter()
                                .map(|r| r.payload.as_ref().map(|p| p.len() as u64).unwrap_or(0))
                                .sum();
                            billing
                                .metering
                                .record_search(&api_key_header, payload_bytes);
                        }
                    }

                    Ok(Response::new(SearchResponse { results: output }))
                }
                Err(e) => Err(e),
            }
        } else {
            Err(Status::not_found(format!(
                "Collection '{col_name}' not found"
            )))
        }
    }

    pub(super) async fn search_batch(
        &self,
        request: Request<BatchSearchRequest>,
    ) -> Result<Response<BatchSearchResponse>, Status> {
        let ctx = get_grpc_ctx(&request);
        let req = request.into_inner();
        let inner_concurrency = search_batch_inner_concurrency();

        if inner_concurrency <= 1 {
            let mut responses = Vec::with_capacity(req.searches.len());
            for search_req in req.searches {
                let (col_name, vector, exact_filter, complex_filters, params) =
                    build_filters(search_req);
                let (owner, actual_col_name) =
                    resolve_collection(&ctx, &col_name, security::UserRole::ReadOnly)?;
                let col = self
                    .manager
                    .get(&owner, &actual_col_name)
                    .await
                    .ok_or_else(|| {
                        Status::not_found(format!("Collection '{col_name}' not found"))
                    })?;
                let res = col
                    .search(&vector, &exact_filter, &complex_filters, &params)
                    .await
                    .map_err(Status::internal)?;
                let results = res
                    .into_iter()
                    .map(|(id, dist, meta, _payload)| {
                        let typed_metadata = extract_typed_metadata(&meta);
                        let metadata = strip_internal_metadata(&meta);
                        SearchResult {
                            id,
                            distance: dist,
                            metadata,
                            typed_metadata,
                            payload: None,
                        }
                    })
                    .collect();
                responses.push(SearchResponse { results });
            }
            return Ok(Response::new(BatchSearchResponse { responses }));
        }

        let total = req.searches.len();
        let semaphore = Arc::new(tokio::sync::Semaphore::new(inner_concurrency));
        let mut tasks = tokio::task::JoinSet::new();
        for (idx, search_req) in req.searches.into_iter().enumerate() {
            let (col_name, vector, exact_filter, complex_filters, params) =
                build_filters(search_req);
            let (owner, actual_col_name) =
                resolve_collection(&ctx, &col_name, security::UserRole::ReadOnly)?;
            let col = self
                .manager
                .get(&owner, &actual_col_name)
                .await
                .ok_or_else(|| Status::not_found(format!("Collection '{col_name}' not found")))?;
            let permit = semaphore
                .clone()
                .acquire_owned()
                .await
                .map_err(|e| Status::internal(format!("search_batch semaphore error: {e}")))?;
            tasks.spawn(async move {
                let _permit = permit;
                let res = col
                    .search(&vector, &exact_filter, &complex_filters, &params)
                    .await
                    .map_err(Status::internal)?;

                let results = res
                    .into_iter()
                    .map(|(id, dist, meta, _payload)| {
                        let typed_metadata = extract_typed_metadata(&meta);
                        let metadata = strip_internal_metadata(&meta);
                        SearchResult {
                            id,
                            distance: dist,
                            metadata,
                            typed_metadata,
                            payload: None,
                        }
                    })
                    .collect();
                Ok::<(usize, SearchResponse), Status>((idx, SearchResponse { results }))
            });
        }

        let mut ordered: Vec<Option<SearchResponse>> = vec![None; total];
        while let Some(join_res) = tasks.join_next().await {
            let task_res =
                join_res.map_err(|e| Status::internal(format!("search_batch join error: {e}")))?;
            let (idx, response) = task_res?;
            ordered[idx] = Some(response);
        }

        let mut responses = Vec::with_capacity(total);
        for item in ordered {
            let response =
                item.ok_or_else(|| Status::internal("search_batch internal ordering error"))?;
            responses.push(response);
        }

        Ok(Response::new(BatchSearchResponse { responses }))
    }

    pub(super) async fn search_multi_collection(
        &self,
        request: Request<SearchMultiCollectionRequest>,
    ) -> Result<Response<SearchMultiCollectionResponse>, Status> {
        let user_id = get_user_id(&request);
        let mut req = request.into_inner();
        req.normalize_vector();
        let inner_concurrency = search_batch_inner_concurrency();

        let mut responses = std::collections::HashMap::new();

        if inner_concurrency <= 1 {
            for col_name in req.collections {
                let col = self.manager.get(&user_id, &col_name).await.ok_or_else(|| {
                    Status::not_found(format!("Collection '{col_name}' not found"))
                })?;
                let params = hyperspace_core::SearchParams {
                    top_k: req.top_k as usize,
                    ef_search: hyperspace_core::request_ef_search(
                        req.ef_search.map(|v| v as usize),
                    ),
                    hybrid_query: None,
                    hybrid_alpha: None,
                    component_weights: None,
                    use_wasserstein: false,
                    mrl_dimension: None,
                    bm25_options: None,
                    fusion_method: None,
                    include_payload: false,
                    use_wave: false,
                    skip_metadata: false,
                    defer_rerank: false,
                    ..Default::default()
                };
                let exact_filter = std::collections::HashMap::new();
                let complex_filters = Vec::new();
                let res = col
                    .search(&req.vector, &exact_filter, &complex_filters, &params)
                    .await
                    .map_err(Status::internal)?;
                let results = res
                    .into_iter()
                    .map(|(id, dist, meta, _payload)| {
                        let typed_metadata = extract_typed_metadata(&meta);
                        let metadata = strip_internal_metadata(&meta);
                        SearchResult {
                            id,
                            distance: dist,
                            metadata,
                            typed_metadata,
                            payload: None,
                        }
                    })
                    .collect();
                responses.insert(col_name, SearchResponse { results });
            }
            return Ok(Response::new(SearchMultiCollectionResponse { responses }));
        }

        let semaphore = Arc::new(tokio::sync::Semaphore::new(inner_concurrency));
        let mut tasks = tokio::task::JoinSet::new();

        for col_name in req.collections {
            let col =
                self.manager.get(&user_id, &col_name).await.ok_or_else(|| {
                    Status::not_found(format!("Collection '{col_name}' not found"))
                })?;
            let vector = req.vector.clone();
            let top_k = req.top_k;
            let req_ef = req.ef_search;
            let permit = semaphore.clone().acquire_owned().await.map_err(|e| {
                Status::internal(format!("search_multi_collection semaphore error: {e}"))
            })?;

            tasks.spawn(async move {
                let _permit = permit;
                let params = hyperspace_core::SearchParams {
                    top_k: top_k as usize,
                    ef_search: hyperspace_core::request_ef_search(req_ef.map(|v| v as usize)),
                    hybrid_query: None,
                    hybrid_alpha: None,
                    component_weights: None,
                    use_wasserstein: false,
                    mrl_dimension: None,
                    bm25_options: None,
                    fusion_method: None,
                    include_payload: false,
                    use_wave: false,
                    skip_metadata: false,
                    defer_rerank: false,
                    ..Default::default()
                };
                let exact_filter = std::collections::HashMap::new();
                let complex_filters = Vec::new();
                let res = col
                    .search(&vector, &exact_filter, &complex_filters, &params)
                    .await
                    .map_err(Status::internal)?;
                let results = res
                    .into_iter()
                    .map(|(id, dist, meta, _payload)| {
                        let typed_metadata = extract_typed_metadata(&meta);
                        let metadata = strip_internal_metadata(&meta);
                        SearchResult {
                            id,
                            distance: dist,
                            metadata,
                            typed_metadata,
                            payload: None,
                        }
                    })
                    .collect();
                Ok::<_, Status>((col_name, SearchResponse { results }))
            });
        }

        while let Some(join_res) = tasks.join_next().await {
            let res = join_res.map_err(|e| {
                Status::internal(format!("search_multi_collection join error: {e}"))
            })?;
            let (col_name, response) = res?;
            responses.insert(col_name, response);
        }

        Ok(Response::new(SearchMultiCollectionResponse { responses }))
    }
}
