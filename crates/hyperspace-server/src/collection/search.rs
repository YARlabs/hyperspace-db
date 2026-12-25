//! Search in one shard: the memtable, the segments and the exact rerank.

use crate::collection::{
    env_rerank_enabled, env_rerank_oversample, mrl_prefix, CollectionImpl, ShardCore,
};
use crate::memtable::Memtable;
use crate::tuning::coarse_pool_factor;
use hyperspace_core::gpu::{rerank_topk_exact, GpuMetric};
use hyperspace_core::{FilterExpr, Metric, SearchParams, SearchResult};
use hyperspace_store::PayloadStore;
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::{Arc, LazyLock};

/// Chunks searched per query, nearest centroids first (`HS_CHUNK_PROBE_K`). The default 0
/// searches all of them: sealed chunks follow insertion order, not similarity, so probing a
/// few would miss neighbours. Useful after semantic compaction.
#[inline]
pub(super) fn env_chunk_probe_k() -> usize {
    static VAL: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *VAL.get_or_init(|| {
        std::env::var("HS_CHUNK_PROBE_K")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0)
    })
}

#[inline]
pub(super) fn env_cache_read_through() -> bool {
    static VAL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VAL.get_or_init(|| {
        std::env::var("HYPERSPACE_CACHE_READ_THROUGH").map_or(true, |v| v.to_lowercase() != "false")
    })
}

/// Final step shared by both search paths: maps internal hits to user ids (with metadata
/// when requested), merges cold-chunk hits and write-buffer hits (vectors not yet in the
/// graph, searched with `wb.1` candidates), drops duplicate user ids (an upsert can sit in
/// both the buffer and the graph) and keeps the best `top_k`.
pub(super) fn finish_hits<M: Metric>(
    mem: &Memtable<M>,
    hits: Vec<(u32, f64)>,
    extra: Vec<(u32, f64, HashMap<String, String>)>,
    include_metadata: bool,
    write_buffer: &crate::write_buffer::WriteBuffer,
    wb: (&[f64], usize, &HashMap<String, String>, &[FilterExpr]),
    top_k: usize,
) -> Vec<(u32, f64, HashMap<String, String>)> {
    enum HitSource {
        Index(u32),
        Inline(HashMap<String, String>),
    }

    let mut pending: Vec<(u32, f64, HitSource)> = Vec::with_capacity(hits.len() + extra.len());
    for (internal_id, dist) in hits {
        // No user id: deleted while the search ran.
        if let Some(user_id) = mem.reverse.get(internal_id) {
            pending.push((user_id, dist, HitSource::Index(internal_id)));
        }
    }

    let merged_extra = !extra.is_empty();
    for (uid, dist, meta) in extra {
        pending.push((uid, dist, HitSource::Inline(meta)));
    }

    let buffered = !write_buffer.is_empty();
    if buffered {
        let (query, k, filters, complex) = wb;
        for (id, dist, meta, _) in write_buffer.search::<M>(query, k, filters, complex) {
            pending.push((id, dist, HitSource::Inline(meta)));
        }
    }

    if merged_extra || buffered {
        pending.sort_by(|a, b| a.1.total_cmp(&b.1));
    }
    if merged_extra || buffered {
        let mut seen = std::collections::HashSet::with_capacity(pending.len());
        pending.retain(|(user_id, _, _)| seen.insert(*user_id));
    }
    pending.truncate(top_k);

    pending
        .into_iter()
        .map(|(user_id, dist, src)| {
            let meta = if !include_metadata {
                HashMap::new()
            } else {
                match src {
                    HitSource::Index(internal_id) => mem.index.metadata_by_id(internal_id),
                    HitSource::Inline(m) => m,
                }
            };
            (user_id, dist, meta)
        })
        .collect()
}

pub(super) static EMPTY_LEGACY_FILTERS: LazyLock<HashMap<String, String>> =
    LazyLock::new(HashMap::new);

pub(super) static EMPTY_COMPLEX_FILTERS: LazyLock<Vec<FilterExpr>> = LazyLock::new(Vec::new);

impl<M: Metric> ShardCore<M> {
    /// Normalizes vector if metric is Cosine.
    /// Returns Cow to avoid allocation if normalization is not needed.
    #[inline]
    /// Exact re-ranking is a no-op for full-precision single-component collections (the
    /// index already ranks by the exact metric distance).
    pub(super) fn rerank_is_redundant(&self, params: &SearchParams) -> bool {
        // An MRL prefix index ranks by prefix distances: the full-vector rerank is the
        // second stage of the funnel, never redundant.
        self.index_dim == self.dimension
            && self.mode == hyperspace_core::QuantizationMode::None
            && self.vector_layout.components.len() <= 1
            && params.component_weights.is_none()
            && params.mrl_dimension.is_none()
    }

    /// Candidate count of an exact rerank that the scatter-gather layer can run once on
    /// the merged shard results (`None`: no rerank, or one this shard must run itself —
    /// multi-component layouts, MRL, hybrid queries).
    pub(crate) fn deferred_rerank_k(
        &self,
        filters: &HashMap<String, String>,
        params: &SearchParams,
    ) -> Option<usize> {
        let requested = filters
            .get("rerank")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true") || v.eq_ignore_ascii_case("yes"));
        let schema_k = self
            .schema
            .cascade_pipeline
            .iter()
            .find_map(|layer| (layer.rerank_top_k > 0).then_some(layer.rerank_top_k as usize));
        let rerank = requested.unwrap_or(env_rerank_enabled() || schema_k.is_some())
            && params.hybrid_query.is_none();
        static DEFER: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let defer = *DEFER.get_or_init(|| {
            std::env::var("HS_RERANK_DEFER")
                .map_or(true, |v| !matches!(v.trim(), "0" | "false" | "no" | "off"))
        });
        if !defer
            || self.rerank_full_pool()
            || !rerank
            || self.rerank_is_redundant(params)
            || self.vector_layout.components.len() > 1
            || params.component_weights.is_some()
            || params.mrl_dimension.is_some()
            || self.index_dim < self.dimension
        {
            return None;
        }
        let oversample = filters
            .get("oversample")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or_else(env_rerank_oversample)
            .max(1);
        let k = params.top_k.max(1);
        Some(k.saturating_mul(oversample).max(schema_k.unwrap_or(0)))
    }

    /// Exact distance between the vector of `user_id` and an already processed
    /// (normalized for cosine) query, from the best exact source available. `None` when
    /// the id is unknown or still in the write buffer (whose hits are exact already).
    pub(crate) fn exact_distance(
        &self,
        user_id: u32,
        processed_query: &[f64],
        query_f32: &[f32],
    ) -> Option<f64> {
        let q = &processed_query[..processed_query.len().min(self.dimension)];
        let distance = |v: &[f64]| {
            let n = v.len().min(q.len());
            M::distance(&v[..n], &q[..n])
        };
        if self.write_buffer.get_by_user_id(user_id).is_some() {
            return None;
        }
        let mem = self.mem.load();
        let Some(internal) = mem.internal(user_id) else {
            return match self.chunk_point(user_id) {
                Ok(point) => point.map(|(v, _)| distance(&v)),
                Err(e) => {
                    tracing::error!("[{}] rerank of point {user_id}: {e}", self.name);
                    None
                }
            };
        };
        // L2 / cosine (squared L2 on normalized vectors): f32 SIMD straight from the map.
        if matches!(M::name(), "l2" | "cosine") {
            if let Some(bytes) = mem.exact.as_ref().and_then(|e| e.get_bytes(internal)) {
                return Some(f64::from(hyperspace_core::simd::l2_sq_f32_bytes(
                    bytes.as_ref(),
                    query_f32,
                    None,
                )));
            }
        }
        Some(distance(&mem.vector(internal, &self.payload_store.load())))
    }

    /// Exact distances between `query` and `vectors`, as a search would return them.
    pub(crate) fn distances(
        &self,
        query: &[f64],
        vectors: &[&[f64]],
        weights: Option<&HashMap<String, f32>>,
    ) -> Vec<f64> {
        let query = self.process_query(query);
        if self.vector_layout.components.len() <= 1 {
            return vectors
                .iter()
                .map(|v| {
                    let v = self.process_query(v);
                    let n = v.len().min(query.len());
                    M::distance(&v[..n], &query[..n])
                })
                .collect();
        }
        let positions: Vec<u32> = (0..vectors.len() as u32).collect();
        let layout = Some(&self.vector_layout);
        let ranked = rerank_topk_exact(GpuMetric::L2, &query, &positions, vectors, layout, weights);
        let mut distances = vec![0.0; vectors.len()];
        for (position, distance) in ranked {
            distances[position as usize] = distance;
        }
        distances
    }

    /// Codes too coarse to keep the true neighbours within `top_k × oversample` merged
    /// candidates (1–2 bit, PQ; 4-bit RaBitQ keeps them within 40 and defers). They need the wide pool of per-shard reranking (each shard
    /// reranks its own `2 · top_k × oversample`), which also runs in parallel across shards,
    /// so they do not defer.
    pub(super) fn rerank_full_pool(&self) -> bool {
        use hyperspace_core::QuantizationMode as Q;
        matches!(
            self.mode,
            Q::Binary
                | Q::Ternary
                | Q::RaBitQ
                | Q::RaBitQ2
                | Q::PQ4
                | Q::ProductQuantization
                | Q::OPQ
        )
    }

    /// Cosine collections normalize queries before searching; exact reranks done outside
    /// the shard must use the same processed query.
    pub(crate) fn process_query<'q>(&self, query: &'q [f64]) -> Cow<'q, [f64]> {
        Self::normalize_if_cosine(&query[..query.len().min(self.dimension)])
    }
}

impl<M: Metric> CollectionImpl<M> {
    pub(super) async fn search_points(
        &self,
        query: &[f64],
        filters: &HashMap<String, String>,
        complex_filters: &[FilterExpr],
        params: &SearchParams,
    ) -> Result<Vec<SearchResult>, String> {
        if query.len() < self.dimension {
            return Err(format!(
                "Query dimension mismatch. Expected {}, got {}",
                self.dimension,
                query.len()
            ));
        }
        let slice = if query.len() > self.dimension {
            &query[..self.dimension]
        } else {
            query
        };

        if let Err(e) = M::validate(slice) {
            return Err(format!(
                "Invalid query vector for metric '{}': {}",
                M::name(),
                e
            ));
        }

        // Quick Win #5: Zero-copy normalization - keep Cow until absolutely necessary
        let processed_query_cow = ShardCore::<M>::normalize_if_cosine(slice);

        // The memtable first, chunks later: a point sealed in between is seen in both, never
        // in neither.
        let mem = self.mem.load_full();
        let version_before = self.write_version.load(Ordering::Acquire);

        // Move only the required fields to avoid cloning whole params struct.
        let top_k = params.top_k;
        let skip_metadata = params.skip_metadata;
        // RECALL FIX #3: Per HNSW spec, ef_search MUST be >= top_k.
        // Respect caller's explicit ef_search when > 0; otherwise fall back to collection default.
        let ef_search = if params.ef_search > 0 {
            params.ef_search.max(top_k)
        } else {
            // The collection default is a floor: the auto-tuned beam (see
            // `spawn_ef_tuner`) widens it as the graph grows.
            self.config
                .get_ef_search()
                .max(mem.index.tuned_ef())
                .max(self.chunks.tuned_ef())
                .max(top_k)
        };
        let include_payload = params.include_payload;

        if let Some(ref cache) = self.cache {
            let known_id = filters
                .get("id")
                .or_else(|| filters.get("_id"))
                .and_then(|val| val.parse::<u32>().ok());
            let is_pure_ann =
                filters.is_empty() && complex_filters.is_empty() && params.hybrid_query.is_none();
            if known_id.is_some() || is_pure_ann {
                if let Some(hits) = cache.search(&processed_query_cow, known_id, top_k) {
                    let pre_payload: Vec<(u32, f64, HashMap<String, String>)> = hits
                        .into_iter()
                        .map(|hit| {
                            let metadata_cloned =
                                Arc::try_unwrap(hit.metadata).unwrap_or_else(|m| (*m).clone());
                            (hit.id, hit.distance, metadata_cloned)
                        })
                        .collect();

                    if include_payload {
                        let top_k_ids: Vec<u32> =
                            pre_payload.iter().map(|(id, _, _)| *id).collect();
                        let payloads =
                            PayloadStore::fetch_many(self.payload_store.load_full(), &top_k_ids)
                                .await;
                        return Ok(pre_payload
                            .into_iter()
                            .zip(payloads)
                            .map(|((id, dist, meta), payload)| (id, dist, meta, payload))
                            .collect());
                    }
                    return Ok(pre_payload
                        .into_iter()
                        .map(|(id, dist, meta)| (id, dist, meta, None))
                        .collect());
                }
            }
        }
        let schema_rerank_top_k = self.schema.cascade_pipeline.iter().find_map(|layer| {
            if layer.rerank_top_k > 0 {
                Some(layer.rerank_top_k as usize)
            } else {
                None
            }
        });

        let env_rerank_enabled = env_rerank_enabled();
        let env_rerank_oversample = env_rerank_oversample();

        let (request_rerank, request_oversample, clean_filters_cow) = if filters.is_empty() {
            (None, None, None)
        } else {
            let req_rerank = filters.get("rerank").map(|v| {
                v == "1" || v.eq_ignore_ascii_case("true") || v.eq_ignore_ascii_case("yes")
            });
            let req_oversample = filters
                .get("oversample")
                .and_then(|v| v.parse::<usize>().ok());

            let clean: Option<Cow<'_, HashMap<String, String>>> =
                if req_rerank.is_none() && req_oversample.is_none() {
                    Some(Cow::Borrowed(filters))
                } else {
                    let mut f = filters.clone();
                    f.remove("rerank");
                    f.remove("oversample");
                    if f.is_empty() {
                        None
                    } else {
                        Some(Cow::Owned(f))
                    }
                };
            (req_rerank, req_oversample, clean)
        };

        let mrl_index = self.index_dim < self.dimension;
        let rerank_requested = request_rerank
            .unwrap_or(env_rerank_enabled || schema_rerank_top_k.is_some() || mrl_index)
            && params.hybrid_query.is_none();
        let rerank_oversample = request_oversample.unwrap_or(env_rerank_oversample).max(1);
        // Full-precision single-component collections already rank by the exact distance:
        // re-scoring would decode every candidate to f64 and compute the same values again.
        // Keep the oversampled beam (`top_k × oversample`) so results stay identical.
        let rerank_redundant = rerank_requested && self.rerank_is_redundant(params);
        let rerank_enabled = rerank_requested && !rerank_redundant && !params.defer_rerank;
        // Coarse codes keep the true neighbours only within a wide pool (see
        // `COARSE_RERANK_POOL`); a scatter-gather caller already widened each shard's share.
        let coarse_pool = if self.rerank_full_pool() {
            coarse_pool_factor(self.shard_share)
        } else {
            1
        };
        let ef_search = if rerank_redundant {
            let search_k = top_k
                .saturating_mul(rerank_oversample)
                .max(schema_rerank_top_k.unwrap_or(0));
            ef_search.max(search_k)
        } else {
            ef_search
        };

        let chunks = self.chunks.route(&processed_query_cow, env_chunk_probe_k());
        let permit = self
            .search_limiter
            .clone()
            .acquire_owned()
            .await
            .map_err(|e| format!("Search limiter failed: {e}"))?;

        let layout_owned = self.vector_layout.clone();
        let component_weights_owned = params.component_weights.clone();

        // Quick Win: Only offload to spawn_blocking when cold disk chunks or exact rerank are active;
        // pure in-RAM HNSW searches run inline without thread-hop overhead even when top_k > 50.
        let use_blocking = rerank_enabled || !chunks.is_empty();

        if use_blocking {
            // Convert to owned only when entering blocking task
            let (query_owned, filters_owned, complex_filters_owned) = (
                processed_query_cow.into_owned(),
                clean_filters_cow.map(|c| c.into_owned()),
                (!complex_filters.is_empty()).then(|| complex_filters.to_vec()),
            );
            let core = Arc::clone(&self.core);
            let task_mem = Arc::clone(&mem);
            let index_dim = self.index_dim;
            let mut search_params_owned = params.clone();
            let mrl_dimension = params.mrl_dimension;
            let pre_payload = tokio::task::spawn_blocking(move || {
                let _permit = permit;
                let processed_query = query_owned;
                let mem = task_mem;
                let index = &mem.index;
                let include_metadata = index.has_nonempty_metadata() && !skip_metadata;
                let filters_ref = filters_owned.as_ref().map_or(&*EMPTY_LEGACY_FILTERS, |f| f);
                let complex_filters_ref = complex_filters_owned
                    .as_ref()
                    .map_or(EMPTY_COMPLEX_FILTERS.as_slice(), Vec::as_slice);
                let search_k = if rerank_enabled {
                    let min_k = schema_rerank_top_k.unwrap_or(0);
                    top_k
                        .saturating_mul(rerank_oversample)
                        .saturating_mul(coarse_pool)
                        .max(top_k)
                        .max(min_k)
                } else {
                    top_k
                };

                search_params_owned.top_k = search_k;
                search_params_owned.ef_search = ef_search.max(search_k);
                // MRL prefix index: the graph is searched with the query prefix; chunks,
                // routing and the rerank below use the full query.
                let index_query = mrl_prefix::<M>(&processed_query, index_dim);
                if index_dim < processed_query.len() {
                    search_params_owned.mrl_dimension =
                        search_params_owned.mrl_dimension.filter(|&d| d < index_dim);
                }
                let mem_results = index.search(
                    &index_query,
                    filters_ref,
                    complex_filters_ref,
                    &search_params_owned,
                );

                // === 2. Search cold chunks (disk mmap / S3 tiering) ===
                // Chunk hits are already mapped to user ids, reranked and carry metadata.
                let chunk_hits: Vec<(u32, f64, HashMap<String, String>)> = if chunks.is_empty() {
                    Vec::new()
                } else {
                    let mut chunk_params = search_params_owned.clone();
                    chunk_params.mrl_dimension = mrl_dimension;
                    chunk_params.skip_metadata = skip_metadata;
                    let single =
                        layout_owned.components.len() <= 1 && component_weights_owned.is_none();
                    core.chunk_reader()
                        .search_all::<M>(
                            &core.chunks,
                            &chunks,
                            &processed_query,
                            filters_ref,
                            complex_filters_ref,
                            &chunk_params,
                            rerank_enabled && single,
                        )?
                        .into_iter()
                        .map(|h| (h.user_id, h.distance, h.metadata))
                        .collect()
                };
                let results = mem_results;

                let metric_tag = match M::name() {
                    "cosine" => GpuMetric::Cosine,
                    "poincare" => GpuMetric::Poincare,
                    "lorentz" => GpuMetric::Lorentz,
                    _ => GpuMetric::L2,
                };

                let reranked_internal: Vec<(u32, f64)> = if rerank_enabled && !results.is_empty() {
                    let q32_for_rerank: Vec<f32> =
                        processed_query.iter().map(|&x| x as f32).collect();
                    let l2_like = matches!(M::name(), "l2" | "cosine");
                    let payload_store = core.payload_store.load_full();
                    let with_exact_coords =
                        |id: u32, dst: &mut [f64], f: &mut dyn FnMut(&[f64]) -> f64| -> f64 {
                            if let Some(exact) = &mem.exact {
                                if exact.read_f64(id, dst) {
                                    let len = dst.len().min(exact.dimension());
                                    return f(&dst[..len]);
                                }
                            }
                            let v = mem.vector(id, &payload_store);
                            let len = dst.len().min(v.len());
                            dst[..len].copy_from_slice(&v[..len]);
                            f(&dst[..len])
                        };

                    if layout_owned.components.len() > 1 {
                        let candidate_ids: Vec<u32> = results.iter().map(|(id, _)| *id).collect();
                        let q_len = processed_query.len();
                        let mut flat_vectors = vec![0.0; candidate_ids.len() * q_len];
                        for (idx, id) in candidate_ids.iter().enumerate() {
                            let slot = &mut flat_vectors[idx * q_len..(idx + 1) * q_len];
                            with_exact_coords(*id, slot, &mut |_| 0.0);
                        }
                        let candidate_refs: Vec<&[f64]> =
                            flat_vectors.chunks_exact(q_len).collect();
                        rerank_topk_exact(
                            metric_tag,
                            &processed_query,
                            &candidate_ids,
                            &candidate_refs,
                            Some(&layout_owned),
                            component_weights_owned.as_ref(),
                        )
                    } else {
                        let mut exact_scratch = vec![0.0; processed_query.len()];
                        // Wide pools (coarse codes) on an idle server: score the candidates
                        // that have an exact copy on idle cores, the rest below.
                        let parts = hyperspace_index::parallel_parts(results.len(), 128);
                        let pre: Option<Vec<f64>> = (l2_like && parts > 1)
                            .then_some(mem.exact.as_ref())
                            .flatten()
                            .map(|ex| {
                                use rayon::prelude::*;
                                results
                                    .par_chunks(results.len().div_ceil(parts))
                                    .flat_map_iter(|c| {
                                        c.iter().map(|(id, _)| {
                                            ex.get_bytes(*id).map_or(f64::NAN, |b| {
                                                f64::from(hyperspace_core::simd::l2_sq_f32_bytes(
                                                    b.as_ref(),
                                                    &q32_for_rerank,
                                                    None,
                                                ))
                                            })
                                        })
                                    })
                                    .collect()
                            });
                        let mut exact_scores: Vec<(u32, f64)> = results
                            .iter()
                            .enumerate()
                            .map(|(i, r)| (r, pre.as_ref().map_or(f64::NAN, |p| p[i])))
                            .map(|((id, _), known)| {
                                if !known.is_nan() {
                                    return (*id, known);
                                }
                                if l2_like {
                                    if let Some(bytes) =
                                        mem.exact.as_ref().and_then(|e| e.get_bytes(*id))
                                    {
                                        return (
                                            *id,
                                            f64::from(hyperspace_core::simd::l2_sq_f32_bytes(
                                                bytes.as_ref(),
                                                &q32_for_rerank,
                                                None,
                                            )),
                                        );
                                    }
                                }
                                let exact_d =
                                    with_exact_coords(*id, &mut exact_scratch, &mut |coords| {
                                        M::distance(coords, &processed_query)
                                    });
                                (*id, exact_d)
                            })
                            .collect();
                        exact_scores.sort_by(|a, b| a.1.total_cmp(&b.1));
                        exact_scores
                    }
                } else {
                    results
                };

                // Metadata / user ids inside the blocking worker; payloads after it (lazy I/O).
                Ok::<_, String>(finish_hits(
                    &mem,
                    reranked_internal,
                    chunk_hits,
                    include_metadata,
                    &core.write_buffer,
                    (&processed_query, search_k, filters_ref, complex_filters_ref),
                    top_k,
                ))
            })
            .await
            .map_err(|e| format!("Search task failed: {e}"))??;

            // === Step 3 (Read-Through): Populate cache with HNSW results =========
            // When enabled, top-K results from every disk HNSW search are inserted
            // into the L1 cache so that future queries for the same or nearby vectors
            // become L1 hits. Controlled by HYPERSPACE_CACHE_READ_THROUGH (default: true).
            if env_cache_read_through() {
                if let Some(ref cache) = self.cache {
                    let payload = self.payload_store.load_full();
                    let mut cached = Vec::with_capacity(pre_payload.len());
                    for (user_id, _, meta) in &pre_payload {
                        if let Some(internal) = mem.internal(*user_id) {
                            let v = mem.vector(internal, &payload);
                            cache.insert(*user_id, v, meta.clone(), None);
                            cached.push(*user_id);
                        }
                    }
                    // A write since the search began may have changed any of them: a stale
                    // copy must not outlive it.
                    if self.write_version.load(Ordering::Acquire) != version_before {
                        for id in cached {
                            cache.invalidate(id);
                        }
                    }
                }
            }

            // === Step 4: Lazy Payload Fetch (v3.2) ==============================
            // Only executed when include_payload=true AND after Top-K is decided.
            // Zero disk I/O on the default (include_payload=false) path.
            if include_payload {
                let top_k_ids: Vec<u32> = pre_payload.iter().map(|(id, _, _)| *id).collect();
                let payloads =
                    PayloadStore::fetch_many(self.payload_store.load_full(), &top_k_ids).await;

                Ok(pre_payload
                    .into_iter()
                    .zip(payloads)
                    .map(|((id, dist, meta), payload)| (id, dist, meta, payload))
                    .collect())
            } else {
                Ok(pre_payload
                    .into_iter()
                    .map(|(id, dist, meta)| (id, dist, meta, None))
                    .collect())
            }
        } else {
            // Inline search for in-RAM HNSW - avoid spawn_blocking and query Vec cloning overhead
            let processed_query: &[f64] = &processed_query_cow;
            let _permit = permit;
            let index = &mem.index;
            let include_metadata = index.has_nonempty_metadata() && !skip_metadata;
            let filters_ref = clean_filters_cow
                .as_deref()
                .unwrap_or(&*EMPTY_LEGACY_FILTERS);
            let complex_filters_ref = complex_filters;

            // === 1. Search the hot MemTable (in-RAM HNSW) ===
            // Apply the resolved ef_search (collection default / >= top_k) on the inline path too.
            let effective_params: Cow<'_, SearchParams> = if params.ef_search == ef_search {
                Cow::Borrowed(params)
            } else {
                let mut p = params.clone();
                p.ef_search = ef_search;
                Cow::Owned(p)
            };
            let index_query = self.index_view(processed_query);
            let mem_results = index.search(
                &index_query,
                filters_ref,
                complex_filters_ref,
                &effective_params,
            );

            // === 2. Search cold chunks (none when use_blocking is false) ===

            // === 3. Convert results & merge write buffer (if non-empty) ===
            let raw_results = finish_hits(
                &mem,
                mem_results,
                Vec::new(),
                include_metadata,
                &self.write_buffer,
                (processed_query, top_k, filters_ref, complex_filters_ref),
                top_k,
            );

            // === Step 3: Lazy Payload Fetch (v3.2) — inline path ================
            if include_payload {
                let ids: Vec<u32> = raw_results.iter().map(|(id, _, _)| *id).collect();
                let payloads = PayloadStore::fetch_many(self.payload_store.load_full(), &ids).await;
                let results: Vec<SearchResult> = raw_results
                    .into_iter()
                    .zip(payloads)
                    .map(|((id, dist, meta), payload)| (id, dist, meta, payload))
                    .collect();
                Ok(results)
            } else {
                let results: Vec<SearchResult> = raw_results
                    .into_iter()
                    .map(|(id, dist, meta)| (id, dist, meta, None))
                    .collect();
                Ok(results)
            }
        }
    }
}
