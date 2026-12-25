//! Search.

use crate::options::SearchOptions;
use crate::{fuzzy, math, Client, CompactVector};
use hyperspace_proto::hyperspace::{
    BatchSearchRequest, SearchRequest, SearchResponse, SearchResult, SearchTextRequest,
};

impl Client {
    /// Searches for nearest neighbors using flexible [`SearchOptions`].
    ///
    /// # Errors
    /// Returns error if search fails.
    pub async fn search_with_options(
        &mut self,
        vector: Vec<f64>,
        top_k: u32,
        options: SearchOptions,
    ) -> Result<Vec<SearchResult>, tonic::Status> {
        let coll = options.collection.unwrap_or_default();
        let metric = {
            let metrics = self.collection_metrics.read();
            metrics
                .get(&coll)
                .cloned()
                .unwrap_or_else(|| "l2".to_string())
        };

        let context = self
            .get_encryption_context(&coll, vector.len(), &metric)
            .await;

        let mut final_vector = vector;
        let mut filter = options.filter;
        if let Some(rf) = options.restart_factor {
            filter.insert("wave_restart_factor".to_string(), rf.to_string());
        }
        let mut final_filters = options.filters;
        let mut final_include_payload = options.include_payload.unwrap_or(false);

        if let Some(ref ctx) = context {
            // 1. Noise injection
            let sigma = {
                let sigmas = self.collection_noise_sigmas.read();
                *sigmas.get(&coll).unwrap_or(&0.02)
            };
            if sigma > 0.0 {
                final_vector = math::inject_anisotropic_noise(&final_vector, &ctx.hmac_key, sigma);
            }

            // 2. Vector projection
            final_vector = self.project_collection_vector(&coll, &final_vector, ctx, &metric);

            // 3. Hash metadata filters
            let mut hashed_filter = std::collections::HashMap::new();
            for (k, v) in filter {
                let ek = self.hash_metadata_key(&k, &ctx.hmac_key);
                let ev = self.hash_metadata_value(&v, &ctx.hmac_key);
                hashed_filter.insert(ek, ev);
            }
            filter = hashed_filter;

            // 4. Hash filters list
            final_filters = self.encrypt_filters(final_filters, ctx);

            // 5. Force payload inclusion so we can decrypt locally
            if options.include_payload.is_none() {
                final_include_payload = true;
            }
        }

        let (hybrid_query, hybrid_alpha) = if context.is_some() {
            (None, None)
        } else {
            (options.hybrid_query, options.hybrid_alpha)
        };

        let req = SearchRequest {
            vector_f32: Vec::new(),
            vector: final_vector,
            top_k,
            filter,
            filters: final_filters,
            hybrid_query,
            hybrid_alpha,
            use_wasserstein: options.use_wasserstein,
            collection: coll,
            bm25_options: if context.is_some() {
                None
            } else {
                options.bm25_options
            },
            mrl_dimension: options.mrl_dimension,
            include_payload: final_include_payload,
            component_weights: options.component_weights,
            use_wave: options.use_wave,
            ef_search: options.ef_search,
            graph_depth: options.graph_depth,
            graph_limit: options.graph_limit,
        }
        .compact(self.compact_vectors);
        let resp = self.inner.search(req).await?;
        let mut results = resp.into_inner().results;

        if let Some(ctx) = context {
            for r in &mut results {
                if let Some(p) = &r.payload {
                    if let Ok(dec) = self.decrypt_payload(p, &ctx.aes_key) {
                        r.payload = Some(dec);
                    }
                }
            }
        }

        Ok(results)
    }

    /// Searches using f32 query vector with [`SearchOptions`].
    ///
    /// # Errors
    /// Returns error if search fails.
    pub async fn search_f32_with_options(
        &mut self,
        vector: &[f32],
        top_k: u32,
        options: SearchOptions,
    ) -> Result<Vec<SearchResult>, tonic::Status> {
        self.search_with_options(Self::vec_f32_to_f64(vector), top_k, options)
            .await
    }

    /// Searches for nearest neighbors.
    ///
    /// # Errors
    /// Returns error if search fails.
    #[allow(clippy::too_many_arguments)]
    pub async fn search(
        &mut self,
        vector: Vec<f64>,
        top_k: u32,
        collection: Option<String>,
        mrl_dimension: Option<u32>,
        use_wasserstein: bool,
        component_weights: std::collections::HashMap<String, f32>,
        use_wave: bool,
        restart_factor: Option<f32>,
    ) -> Result<Vec<SearchResult>, tonic::Status> {
        self.search_with_options(
            vector,
            top_k,
            SearchOptions {
                collection,
                mrl_dimension,
                use_wasserstein,
                component_weights,
                use_wave,
                restart_factor,
                ..Default::default()
            },
        )
        .await
    }

    /// Searches using f32 query vector (converted to protocol f64 once).
    ///
    /// # Errors
    /// Returns error if search fails.
    #[allow(clippy::too_many_arguments)]
    pub async fn search_f32(
        &mut self,
        vector: &[f32],
        top_k: u32,
        collection: Option<String>,
        mrl_dimension: Option<u32>,
        use_wasserstein: bool,
        component_weights: std::collections::HashMap<String, f32>,
        use_wave: bool,
        restart_factor: Option<f32>,
    ) -> Result<Vec<SearchResult>, tonic::Status> {
        self.search(
            Self::vec_f32_to_f64(vector),
            top_k,
            collection,
            mrl_dimension,
            use_wasserstein,
            component_weights,
            use_wave,
            restart_factor,
        )
        .await
    }

    /// Searches using text that will be vectorized on the server side.
    ///
    /// # Errors
    /// Returns error if search fails.
    pub async fn search_text(
        &mut self,
        text: String,
        top_k: u32,
        collection: Option<String>,
        bm25_options: Option<hyperspace_proto::hyperspace::Bm25Options>,
    ) -> Result<Vec<SearchResult>, tonic::Status> {
        self.search_text_with_ef(text, top_k, collection, bm25_options, None)
            .await
    }

    /// [`Self::search_text`] with a per-request HNSW beam width (server >= 4.2.5).
    ///
    /// # Errors
    /// Returns error if search fails.
    pub async fn search_text_with_ef(
        &mut self,
        text: String,
        top_k: u32,
        collection: Option<String>,
        bm25_options: Option<hyperspace_proto::hyperspace::Bm25Options>,
        ef_search: Option<u32>,
    ) -> Result<Vec<SearchResult>, tonic::Status> {
        let req = SearchTextRequest {
            ef_search,
            text,
            top_k,
            collection: collection.unwrap_or_default(),
            filter: std::collections::HashMap::new(),
            filters: vec![],
            bm25_options,
            hybrid_alpha: None,
            include_payload: false,
            component_weights: std::collections::HashMap::new(),
            ..Default::default()
        };
        let resp = self.inner.search_text(req).await?;
        Ok(resp.into_inner().results)
    }

    /// Performs search utilizing the Wasserstein distance (Cross-Feature Matching Metric).
    ///
    /// # Errors
    /// Returns error if search fails.
    pub async fn search_wasserstein(
        &mut self,
        vector: Vec<f64>,
        top_k: u32,
        collection: Option<String>,
    ) -> Result<Vec<SearchResult>, tonic::Status> {
        let req = SearchRequest {
            ef_search: None,
            vector_f32: Vec::new(),
            vector,
            top_k,
            filter: std::collections::HashMap::default(),
            filters: vec![],
            hybrid_query: None,
            hybrid_alpha: None,
            use_wasserstein: true,
            collection: collection.unwrap_or_default(),
            bm25_options: None,
            mrl_dimension: None,
            include_payload: false,
            component_weights: std::collections::HashMap::new(),
            use_wave: false,
            ..Default::default()
        }
        .compact(self.compact_vectors);
        let resp = self.inner.search(req).await?;
        Ok(resp.into_inner().results)
    }

    /// Batch search for multiple vectors in a single RPC using [`SearchOptions`].
    ///
    /// Supports MRL cutoff dimension, structured filters, component weights, wave search, and client-side ZK-privacy.
    ///
    /// # Errors
    /// Returns error if the batch search fails.
    pub async fn search_batch_with_options(
        &mut self,
        vectors: Vec<Vec<f64>>,
        top_k: u32,
        options: SearchOptions,
    ) -> Result<Vec<Vec<SearchResult>>, tonic::Status> {
        if vectors.is_empty() {
            return Ok(Vec::new());
        }

        let coll = options.collection.clone().unwrap_or_default();
        let metric = {
            let metrics = self.collection_metrics.read();
            metrics
                .get(&coll)
                .cloned()
                .unwrap_or_else(|| "l2".to_string())
        };

        let sample_len = vectors.first().map(|v| v.len()).unwrap_or(0);
        let context = self
            .get_encryption_context(&coll, sample_len, &metric)
            .await;

        let mut filter = options.filter.clone();
        if let Some(rf) = options.restart_factor {
            filter.insert("wave_restart_factor".to_string(), rf.to_string());
        }
        let mut final_filters = options.filters.clone();
        let mut final_include_payload = options.include_payload.unwrap_or(false);

        let sigma = if context.is_some() {
            let sigmas = self.collection_noise_sigmas.read();
            *sigmas.get(&coll).unwrap_or(&0.02)
        } else {
            0.0
        };

        if let Some(ref ctx) = context {
            let mut hashed_filter = std::collections::HashMap::new();
            for (k, v) in filter {
                let ek = self.hash_metadata_key(&k, &ctx.hmac_key);
                let ev = self.hash_metadata_value(&v, &ctx.hmac_key);
                hashed_filter.insert(ek, ev);
            }
            filter = hashed_filter;
            final_filters = self.encrypt_filters(final_filters, ctx);
            if options.include_payload.is_none() {
                final_include_payload = true;
            }
        }

        let (hybrid_query, hybrid_alpha) = if context.is_some() {
            (None, None)
        } else {
            (options.hybrid_query.clone(), options.hybrid_alpha)
        };
        let bm25_opts = if context.is_some() {
            None
        } else {
            options.bm25_options.clone()
        };

        let searches = vectors
            .into_iter()
            .map(|mut vec| {
                if let Some(ref ctx) = context {
                    if sigma > 0.0 {
                        vec = math::inject_anisotropic_noise(&vec, &ctx.hmac_key, sigma);
                    }
                    vec = self.project_collection_vector(&coll, &vec, ctx, &metric);
                }
                SearchRequest {
                    vector_f32: Vec::new(),
                    vector: vec,
                    top_k,
                    filter: filter.clone(),
                    filters: final_filters.clone(),
                    hybrid_query: hybrid_query.clone(),
                    hybrid_alpha,
                    use_wasserstein: options.use_wasserstein,
                    collection: coll.clone(),
                    bm25_options: bm25_opts.clone(),
                    mrl_dimension: options.mrl_dimension,
                    include_payload: final_include_payload,
                    component_weights: options.component_weights.clone(),
                    use_wave: options.use_wave,
                    ef_search: options.ef_search,
                    graph_depth: options.graph_depth,
                    graph_limit: options.graph_limit,
                }
                .compact(self.compact_vectors)
            })
            .collect();

        let req = BatchSearchRequest { searches };
        let resp = self.inner.search_batch(req).await?;
        let mut batch_results: Vec<Vec<SearchResult>> = resp
            .into_inner()
            .responses
            .into_iter()
            .map(|SearchResponse { results }| results)
            .collect();

        if let Some(ref ctx) = context {
            for results in &mut batch_results {
                for r in results {
                    if let Some(p) = &r.payload {
                        if let Ok(dec) = self.decrypt_payload(p, &ctx.aes_key) {
                            r.payload = Some(dec);
                        }
                    }
                }
            }
        }

        Ok(batch_results)
    }

    /// Batch search from f32 vectors using [`SearchOptions`].
    ///
    /// # Errors
    /// Returns error if the batch search fails.
    pub async fn search_batch_f32_with_options(
        &mut self,
        vectors: &[Vec<f32>],
        top_k: u32,
        options: SearchOptions,
    ) -> Result<Vec<Vec<SearchResult>>, tonic::Status> {
        let vectors_f64 = vectors
            .iter()
            .map(|v| Self::vec_f32_to_f64(v))
            .collect::<Vec<_>>();
        self.search_batch_with_options(vectors_f64, top_k, options)
            .await
    }

    /// Batch search for multiple vectors in a single RPC.
    ///
    /// # Errors
    /// Returns error if the batch search fails.
    pub async fn search_batch(
        &mut self,
        vectors: Vec<Vec<f64>>,
        top_k: u32,
        collection: Option<String>,
    ) -> Result<Vec<Vec<SearchResult>>, tonic::Status> {
        self.search_batch_with_options(
            vectors,
            top_k,
            SearchOptions {
                collection,
                ..Default::default()
            },
        )
        .await
    }

    /// Batch search from f32 vectors (converted to protocol f64 once).
    ///
    /// # Errors
    /// Returns error if the batch search fails.
    pub async fn search_batch_f32(
        &mut self,
        vectors: &[Vec<f32>],
        top_k: u32,
        collection: Option<String>,
    ) -> Result<Vec<Vec<SearchResult>>, tonic::Status> {
        self.search_batch_f32_with_options(
            vectors,
            top_k,
            SearchOptions {
                collection,
                ..Default::default()
            },
        )
        .await
    }

    /// Batch search with MRL cutoff dimension.
    pub async fn search_batch_mrl(
        &mut self,
        vectors: Vec<Vec<f64>>,
        top_k: u32,
        collection: Option<String>,
        mrl_dimension: Option<u32>,
    ) -> Result<Vec<Vec<SearchResult>>, tonic::Status> {
        self.search_batch_with_options(
            vectors,
            top_k,
            SearchOptions {
                collection,
                mrl_dimension,
                ..Default::default()
            },
        )
        .await
    }

    /// Batch search from f32 vectors with MRL cutoff dimension.
    pub async fn search_batch_f32_mrl(
        &mut self,
        vectors: &[Vec<f32>],
        top_k: u32,
        collection: Option<String>,
        mrl_dimension: Option<u32>,
    ) -> Result<Vec<Vec<SearchResult>>, tonic::Status> {
        self.search_batch_f32_with_options(
            vectors,
            top_k,
            SearchOptions {
                collection,
                mrl_dimension,
                ..Default::default()
            },
        )
        .await
    }

    /// Multi-Geometry Benchmark Endpoint (10.3)
    /// Performs identical searches across multiple collections in parallel (via Batch Search).
    /// Typically used by the Frontend to compare L2, Cosine, Poincare and Lorentz results directly.
    ///
    /// # Errors
    /// Returns error if the batch search RPC fails.
    pub async fn search_multi_collection(
        &mut self,
        vector: Vec<f64>,
        collections: Vec<String>,
        top_k: u32,
    ) -> Result<std::collections::HashMap<String, Vec<SearchResult>>, tonic::Status> {
        self.search_multi_collection_with_ef(vector, collections, top_k, None)
            .await
    }

    /// [`Self::search_multi_collection`] with a per-request HNSW beam width.
    ///
    /// # Errors
    /// Returns error if search fails.
    pub async fn search_multi_collection_with_ef(
        &mut self,
        vector: Vec<f64>,
        collections: Vec<String>,
        top_k: u32,
        ef_search: Option<u32>,
    ) -> Result<std::collections::HashMap<String, Vec<SearchResult>>, tonic::Status> {
        let searches = collections
            .iter()
            .map(|col_name| {
                SearchRequest {
                    ef_search,
                    vector_f32: Vec::new(),
                    vector: vector.clone(),
                    top_k,
                    filter: std::collections::HashMap::default(),
                    filters: vec![],
                    hybrid_query: None,
                    hybrid_alpha: None,
                    use_wasserstein: false,
                    collection: col_name.clone(),
                    bm25_options: None,
                    mrl_dimension: None,
                    include_payload: false,
                    component_weights: std::collections::HashMap::new(),
                    use_wave: false,
                    ..Default::default()
                }
                .compact(self.compact_vectors)
            })
            .collect();

        let req = BatchSearchRequest { searches };
        let resp = self.inner.search_batch(req).await?;

        let mut result_map = std::collections::HashMap::new();
        for (col_name, response) in collections.into_iter().zip(resp.into_inner().responses) {
            result_map.insert(col_name, response.results);
        }

        Ok(result_map)
    }

    /// Advanced search with filters, hybrid query, and optional MRL cutoff dimension.
    ///
    /// # Errors
    /// Returns error if search fails.
    #[allow(clippy::too_many_arguments)]
    pub async fn search_advanced_with_mrl(
        &mut self,
        vector: Vec<f64>,
        top_k: u32,
        filters: Vec<hyperspace_proto::hyperspace::Filter>,
        hybrid: Option<(String, f32)>,
        bm25_options: Option<hyperspace_proto::hyperspace::Bm25Options>,
        mrl_dimension: Option<u32>,
        collection: Option<String>,
        use_wave: bool,
        restart_factor: Option<f32>,
    ) -> Result<Vec<SearchResult>, tonic::Status> {
        let (hybrid_query, hybrid_alpha) = match hybrid {
            Some((q, a)) => (Some(q), Some(a)),
            None => (None, None),
        };
        self.search_with_options(
            vector,
            top_k,
            SearchOptions {
                collection,
                filters,
                hybrid_query,
                hybrid_alpha,
                bm25_options,
                mrl_dimension,
                use_wave,
                restart_factor,
                ..Default::default()
            },
        )
        .await
    }

    /// Advanced search with filters and hybrid query.
    ///
    /// # Errors
    /// Returns error if search fails.
    #[allow(clippy::too_many_arguments)]
    pub async fn search_advanced(
        &mut self,
        vector: Vec<f64>,
        top_k: u32,
        filters: Vec<hyperspace_proto::hyperspace::Filter>,
        hybrid: Option<(String, f32)>,
        bm25_options: Option<hyperspace_proto::hyperspace::Bm25Options>,
        collection: Option<String>,
        use_wave: bool,
        restart_factor: Option<f32>,
    ) -> Result<Vec<SearchResult>, tonic::Status> {
        self.search_advanced_with_mrl(
            vector,
            top_k,
            filters,
            hybrid,
            bm25_options,
            None,
            collection,
            use_wave,
            restart_factor,
        )
        .await
    }

    /// High-level hybrid search combining vector (semantic) and lexical (BM25) ranking.
    ///
    /// # Errors
    /// Returns error if search fails.
    #[allow(clippy::too_many_arguments)]
    pub async fn search_hybrid(
        &mut self,
        vector: Vec<f64>,
        text: String,
        alpha: f32, // 1.0 = Pure Vector, 0.0 = Pure BM25
        top_k: u32,
        collection: Option<String>,
        bm25_options: Option<hyperspace_proto::hyperspace::Bm25Options>,
        use_wave: bool,
        restart_factor: Option<f32>,
    ) -> Result<Vec<SearchResult>, tonic::Status> {
        self.search_advanced(
            vector,
            top_k,
            vec![],
            Some((text, alpha)),
            bm25_options,
            collection,
            use_wave,
            restart_factor,
        )
        .await
    }

    /// Evaluates a fuzzy logic search query locally by issuing batch search RPCs
    /// and scoring candidates with TNorms/TConorms.
    ///
    /// # Errors
    /// Returns error if the batch search fails.
    pub async fn search_fuzzy(
        &mut self,
        query: &fuzzy::FuzzyQuery,
        top_k: u32,
        collection: Option<String>,
    ) -> Result<Vec<(u32, f32)>, tonic::Status> {
        let mut vectors = Vec::new();
        query.extract_vectors(&mut vectors);

        if vectors.is_empty() {
            return Ok(Vec::new());
        }

        // Search with an oversample factor to try to collect all relevant overlapping candidates
        let batch_results = self.search_batch(vectors, top_k * 5, collection).await?;

        // Extract distances into a structured map: NodeId -> HashMap<QueryIdx, Distance>
        let mut node_dists: std::collections::HashMap<u32, std::collections::HashMap<usize, f32>> =
            std::collections::HashMap::new();
        #[allow(clippy::cast_possible_truncation)]
        for (q_idx, results) in batch_results.iter().enumerate() {
            for res in results {
                node_dists
                    .entry(res.id)
                    .or_default()
                    .insert(q_idx, res.distance as f32);
            }
        }

        let mut scored_nodes = Vec::with_capacity(node_dists.len());

        for (id, dists) in node_dists {
            let mut eval_idx: usize = 0;
            // Unretrieved elements are assumed infinitely far (producing minimum membership)
            let score = query.evaluate_indexed(&mut eval_idx, &|idx| {
                *dists.get(&idx).unwrap_or(&(1000.0)) // very large distance fallback
            });
            scored_nodes.push((id, score));
        }

        scored_nodes.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        scored_nodes.truncate(usize::try_from(top_k).unwrap_or(usize::MAX));
        Ok(scored_nodes)
    }
}
