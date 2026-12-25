//! Search over all shards and the merge of their results.

use crate::sharded_engine::ShardedCollection;
use hyperspace_core::{Collection, FilterExpr, Metric, SearchParams, SearchResult};
use std::collections::{BinaryHeap, HashMap};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// Scatter-gather searches in flight process-wide (see `parallel_fanout`).
pub(super) static SEARCHES_IN_FLIGHT: AtomicUsize = AtomicUsize::new(0);

/// Decrements [`SEARCHES_IN_FLIGHT`] when a search ends (also on early return / error).
pub(super) struct InFlight;

impl InFlight {
    pub(super) fn enter() -> (Self, usize) {
        (Self, SEARCHES_IN_FLIGHT.fetch_add(1, Ordering::Relaxed) + 1)
    }
}

impl Drop for InFlight {
    fn drop(&mut self) {
        SEARCHES_IN_FLIGHT.fetch_sub(1, Ordering::Relaxed);
    }
}

/// Fan a query out to shards on separate tasks only while cores are idle. Once at least
/// as many searches run as there are cores, every core is busy anyway: spawning one task
/// per shard then only adds wake-ups and cross-core cache traffic, so the shards are
/// searched one after another on the calling task (measured: 12 shards, 16 clients).
pub(super) fn parallel_fanout(in_flight: usize) -> bool {
    static CORES: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    in_flight
        < *CORES
            .get_or_init(|| std::thread::available_parallelism().map_or(8, std::num::NonZero::get))
}

#[derive(Debug)]
pub(super) struct ScoredCandidate {
    pub(super) distance: f64,
    pub(super) id: u32,
    pub(super) shard: usize,
    pub(super) metadata: HashMap<String, String>,
    pub(super) payload: Option<Vec<u8>>,
}

impl PartialEq for ScoredCandidate {
    fn eq(&self, other: &Self) -> bool {
        self.distance == other.distance
    }
}

impl Eq for ScoredCandidate {}

impl PartialOrd for ScoredCandidate {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ScoredCandidate {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // Max-heap: peek() always returns the candidate with the LARGEST distance.
        // This lets us efficiently discard the worst candidate when the heap is full.
        // NaN is treated as greater than any finite value so it is always evicted first.
        other
            .distance
            .partial_cmp(&self.distance)
            .map(|o| o.reverse())
            .unwrap_or(std::cmp::Ordering::Less)
    }
}

pub(super) fn shard_fanout(params: &SearchParams) -> (usize, usize) {
    let top_k = params.top_k.max(1);
    let shard_top_k = (top_k + 6).max(top_k * 2);
    let shard_ef = if params.ef_search > 0 {
        params.ef_search.max(shard_top_k)
    } else {
        0
    };
    (shard_top_k, shard_ef)
}

impl<M: Metric> ShardedCollection<M> {
    /// Scatter-gather search shared by `search` and `search_u64`. Results carry the shard
    /// index and the shard-local user id, best first.
    ///
    /// Shards return their compact-code top candidates without metadata; the merged
    /// candidates are reranked once when the collection defers its exact rerank (see
    /// `CollectionImpl::deferred_rerank_k`), then metadata and payloads are fetched for the
    /// final top-k only.
    pub(super) async fn scatter_gather(
        &self,
        vector: &[f64],
        filter: &HashMap<String, String>,
        complex_filters: &[FilterExpr],
        params: &SearchParams,
    ) -> Result<Vec<(usize, SearchResult)>, String> {
        let active: Vec<usize> = (0..self.num_shards)
            .filter(|&i| {
                let s = &self.shards[i];
                s.count() > 0 || s.write_buffer_size() > 0 || s.queue_size() > 0
            })
            .collect();
        match active.as_slice() {
            [] => return Ok(Vec::new()),
            [only] => {
                // One shard: it applies rerank, metadata and payloads itself.
                let i = *only;
                return Ok(self.shards[i]
                    .search(vector, filter, complex_filters, params)
                    .await?
                    .into_iter()
                    .map(|r| (i, r))
                    .collect());
            }
            _ => {}
        }

        let (_in_flight, in_flight) = InFlight::enter();
        let rerank_k = self.shards[active[0]].deferred_rerank_k(filter, params);
        let top_k = params.top_k.max(1);
        let merge_k = rerank_k.unwrap_or(top_k).max(top_k);
        let (shard_top_k, shard_ef) = shard_fanout(&SearchParams {
            top_k: merge_k,
            ef_search: params.ef_search,
            ..SearchParams::default()
        });
        let shard_params = Arc::new(SearchParams {
            top_k: shard_top_k,
            ef_search: shard_ef,
            hybrid_query: params.hybrid_query.clone(),
            hybrid_alpha: params.hybrid_alpha,
            component_weights: params.component_weights.clone(),
            use_wasserstein: params.use_wasserstein,
            bm25_options: params.bm25_options.clone(),
            fusion_method: params.fusion_method.clone(),
            mrl_dimension: params.mrl_dimension,
            include_payload: false,
            use_wave: params.use_wave,
            skip_metadata: true,
            defer_rerank: rerank_k.is_some(),
            graph_depth: 0,
            graph_limit: 0,
        });
        let vector_arc: Arc<[f64]> = Arc::from(vector);
        let mut shard_results: Vec<(usize, Result<Vec<SearchResult>, String>)> =
            Vec::with_capacity(active.len());
        if parallel_fanout(in_flight) {
            let filter_arc = Arc::new(filter.clone());
            let complex_filters_arc = Arc::new(complex_filters.to_vec());
            let handles: Vec<_> = active
                .iter()
                .map(|&i| {
                    let shard = Arc::clone(&self.shards[i]);
                    let sp = Arc::clone(&shard_params);
                    let v = Arc::clone(&vector_arc);
                    let f = Arc::clone(&filter_arc);
                    let cf = Arc::clone(&complex_filters_arc);
                    tokio::spawn(async move { (i, shard.search(&v, &f, &cf, &sp).await) })
                })
                .collect();
            for handle in handles {
                shard_results.push(
                    handle
                        .await
                        .map_err(|e| format!("Shard query task failed: {e}"))?,
                );
            }
        } else {
            for &i in &active {
                let res = self.shards[i]
                    .search(vector, filter, complex_filters, &shard_params)
                    .await;
                shard_results.push((i, res));
            }
        }

        // Global top-`merge_k`: max-heap keyed by distance (peek = current worst).
        let mut heap: BinaryHeap<ScoredCandidate> = BinaryHeap::with_capacity(merge_k + 1);
        for (shard, res) in shard_results {
            for (id, distance, metadata, payload) in res? {
                if heap.len() >= merge_k {
                    if distance >= heap.peek().map_or(f64::INFINITY, |w| w.distance) {
                        // Shard results are ascending: nothing later in this shard wins.
                        break;
                    }
                    heap.pop();
                }
                heap.push(ScoredCandidate {
                    distance,
                    id,
                    shard,
                    metadata,
                    payload,
                });
            }
        }
        let mut output: Vec<(usize, SearchResult)> = heap
            .into_sorted_vec()
            .into_iter()
            .map(|c| (c.shard, (c.id, c.distance, c.metadata, c.payload)))
            .collect();
        output.sort_by(|a, b| a.1 .1.total_cmp(&b.1 .1));

        if rerank_k.is_some() {
            // One exact pass over the merged candidates (blocking: mmap / disk reads).
            let shards = self.shards.clone();
            let q = Arc::clone(&vector_arc);
            let lead = active[0];
            output = tokio::task::spawn_blocking(move || {
                let processed = shards[lead].process_query(&q).into_owned();
                let q32: Vec<f32> = processed.iter().map(|&x| x as f32).collect();
                for (shard, r) in &mut output {
                    if let Some(d) = shards[*shard].exact_distance(r.0, &processed, &q32) {
                        r.1 = d;
                    }
                }
                output.sort_by(|a, b| a.1 .1.total_cmp(&b.1 .1));
                output
            })
            .await
            .map_err(|e| format!("Rerank task failed: {e}"))?;
        }
        output.truncate(top_k);

        // Metadata only for the top-k winners (shards skipped it for every candidate).
        if !params.skip_metadata {
            for (shard, r) in &mut output {
                if r.2.is_empty() {
                    r.2 = self.shards[*shard].metadata_by_id(r.0);
                }
            }
        }
        // Payloads lazily for the winners, one batch per shard.
        if params.include_payload && !output.is_empty() {
            let mut per_shard: Vec<Vec<(usize, u32)>> = vec![Vec::new(); self.num_shards];
            for (pos, (shard, r)) in output.iter().enumerate() {
                per_shard[*shard].push((pos, r.0));
            }
            for (shard, items) in per_shard.into_iter().enumerate() {
                if items.is_empty() {
                    continue;
                }
                let ids: Vec<u32> = items.iter().map(|(_, id)| *id).collect();
                let payloads = self.shards[shard].fetch_payloads(&ids).await;
                for ((pos, _), payload) in items.into_iter().zip(payloads) {
                    output[pos].1 .3 = payload;
                }
            }
        }
        Ok(output)
    }

    /// Points that the user's edges connect to `hits` and that pass the filters, nearest first.
    pub(super) fn connected_points(
        &self,
        query: &[f64],
        filter: &HashMap<String, String>,
        complex_filters: &[FilterExpr],
        params: &SearchParams,
        hits: &[SearchResult],
    ) -> Vec<(u32, f64, HashMap<String, String>)> {
        const DEFAULT_LIMIT: usize = 50;
        const MAX_LIMIT: usize = 1000;
        let limit = match params.graph_limit {
            0 => DEFAULT_LIMIT,
            n => n.min(MAX_LIMIT),
        };
        let start: Vec<u32> = hits.iter().map(|h| h.0).collect();
        let depth = params.graph_depth.min(hyperspace_core::MAX_GRAPH_DEPTH);
        // Filters may drop some: read more than asked for.
        let ids = self.graph.reachable(&start, depth, limit * 4);
        let exact: Vec<FilterExpr> = filter
            .iter()
            .filter(|(key, _)| !matches!(key.as_str(), "rerank" | "oversample"))
            .map(|(key, value)| FilterExpr::Match {
                key: key.clone(),
                value: value.clone(),
            })
            .collect();
        let mut points = self.get_points(&ids);
        points.retain(|(_, vector, metadata)| {
            exact
                .iter()
                .chain(complex_filters)
                .all(|f| f.check_coords(vector, metadata))
        });
        let distances = self.shards[0].distances(
            query,
            &points.iter().map(|p| p.1.as_slice()).collect::<Vec<_>>(),
            params.component_weights.as_ref(),
        );
        let mut found: Vec<_> = points
            .into_iter()
            .zip(distances)
            .map(|((id, _, metadata), distance)| (id, distance, metadata))
            .collect();
        found.sort_by(|a, b| a.1.total_cmp(&b.1));
        found.truncate(limit);
        found
    }
}
