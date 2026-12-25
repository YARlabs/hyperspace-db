//! Brute-force scans: of the whole index, of a filtered subset.

use crate::distance::QueryPrep;
use crate::flat_layer0::FlatLayer0Segment;
use crate::scratch::{prefetch_bytes, prefetch_l1, Candidate, MaxCandidate, VisitedScratch};
use crate::search::TraversalPolicy;
use crate::{HnswIndex, NodeId};
use hyperspace_core::vector::HyperVector;
use hyperspace_core::Metric;
use rayon::prelude::*;
use roaring::RoaringBitmap;
use smallvec::SmallVec;
use std::collections::BinaryHeap;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Process-wide override of the flat-scan node limit (`-1` = `HS_FLAT_SCAN` / auto).
pub(crate) static FLAT_SCAN_OVERRIDE: std::sync::atomic::AtomicI64 =
    std::sync::atomic::AtomicI64::new(-1);

/// Forces the flat-scan node limit (`Some(0)` = always walk the graph, `None` = default).
/// For A/B tests and benchmarks.
#[doc(hidden)]
pub fn set_flat_scan_limit(limit: Option<usize>) {
    FLAT_SCAN_OVERRIDE.store(
        limit.map_or(-1, |l| i64::try_from(l).unwrap_or(i64::MAX)),
        Ordering::Relaxed,
    );
}

/// Index searches in flight process-wide (drives [`flat_scan_parallelism`]).
pub(crate) static SEARCHES_ACTIVE: AtomicUsize = AtomicUsize::new(0);

/// Rows per parallel flat-scan part (smaller parts cost more in scheduling than they save).
pub(crate) const FLAT_PART_ROWS: usize = 1024;

/// Decrements [`SEARCHES_ACTIVE`] on drop.
pub(crate) struct ActiveSearch;

impl ActiveSearch {
    pub(crate) fn enter() -> Self {
        SEARCHES_ACTIVE.fetch_add(1, Ordering::Relaxed);
        Self
    }
}

impl Drop for ActiveSearch {
    fn drop(&mut self) {
        SEARCHES_ACTIVE.fetch_sub(1, Ordering::Relaxed);
    }
}

/// Parts a flat scan of `rows` is split into: one per idle core (searches in flight leave
/// the rest busy), at least `FLAT_PART_ROWS` rows each; 1 = scan on the calling thread.
pub(crate) fn flat_scan_parallelism(rows: usize) -> usize {
    parallel_parts(rows, FLAT_PART_ROWS)
}

/// Parts (≥ `min_rows` each) that per-query work over `rows` items can be split into on
/// idle cores: 1 when at least half the cores already run searches (the rayon pool would
/// only add scheduling overhead then). Used by flat scans and large reranks.
#[must_use]
pub fn parallel_parts(rows: usize, min_rows: usize) -> usize {
    let cores = rayon::current_num_threads().max(1);
    let active = SEARCHES_ACTIVE.load(Ordering::Relaxed).max(1);
    if active * 2 > cores {
        return 1;
    }
    (cores / active).min(rows / min_rows.max(1)).max(1)
}

/// Whether a search may pick the exact flat scan (`Auto`) or is forced to one path.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ScanMode {
    Auto,
    Graph,
    Flat,
}

impl<M: Metric> HnswIndex<M> {
    #[allow(clippy::cast_sign_loss)]
    pub(crate) fn filtered_bruteforce_threshold(&self, nodes_count: usize, ef: usize) -> u64 {
        // FIX #7: Cache via OnceLock — env::var() is a syscall with a global mutex.
        // Without caching this is called on every filtered search.
        static ENV_THRESHOLD: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
        let env_override = *ENV_THRESHOLD.get_or_init(|| {
            std::env::var("HS_FILTER_BRUTEFORCE_THRESHOLD")
                .ok()
                .and_then(|v| v.parse::<u64>().ok())
        });

        if let Some(t) = env_override {
            if t > 0 {
                return t;
            }
        }

        if nodes_count == 0 {
            return 0;
        }

        // Small collection heuristic: for small graphs (<= 2000 nodes),
        // flat SIMD scan is universally faster than graph traversal.
        if nodes_count <= 2000 {
            return nodes_count as u64;
        }

        // Adaptive cost model:
        // HNSW distance evaluations with selectivity s = |allowed| / N scale as O(ef * M / s).
        // Flat parallel scan scales as O(|allowed|).
        // Equating costs: |allowed|^2 ~ C * N * ef * M  =>  |allowed| ~ sqrt(N * ef * M) * factor.
        // Parallel linear scan with SIMD early-abort and prefetch is ~1.5x-2.0x cheaper per vector
        // than random pointer-chasing in graph nodes.
        let m = (self
            .config
            .m
            .load(std::sync::atomic::Ordering::Relaxed)
            .max(4)) as f64;
        let ef_f = (ef.max(16)) as f64;
        let n_f = nodes_count as f64;

        let base = (n_f * ef_f * m).sqrt() * 1.75;
        let max_threshold = (nodes_count / 2).max(2000) as u64;
        let min_threshold = 1000u64.min(nodes_count as u64);

        (base as u64).clamp(min_threshold, max_threshold)
    }

    /// Upper bound on live nodes for which an unfiltered search scans the whole index
    /// instead of walking the graph (`HS_FLAT_SCAN`: `auto` (default), `off`, or a node
    /// count). `auto` uses `ef · 2M`: a layer-0 beam of width `ef` over nodes with up to
    /// `2M` neighbors evaluates on the order of that many distances before it converges,
    /// so below it the graph walk visits most of the index anyway — with random instead of
    /// sequential memory access. Capped at 32,768 nodes.
    pub(crate) fn flat_scan_limit(&self, params: &hyperspace_core::SearchParams) -> usize {
        static MODE: std::sync::OnceLock<Option<usize>> = std::sync::OnceLock::new();
        const CAP: usize = 32_768;
        let fixed = *MODE.get_or_init(|| match std::env::var("HS_FLAT_SCAN") {
            Ok(v) => match v.trim().to_ascii_lowercase().as_str() {
                "" | "auto" | "on" | "true" => None,
                "off" | "false" | "0" | "no" => Some(0),
                n => n.parse::<usize>().ok().or(None),
            },
            Err(_) => None,
        });
        let forced = FLAT_SCAN_OVERRIDE.load(Ordering::Relaxed);
        if forced >= 0 {
            return usize::try_from(forced).unwrap_or(0);
        }
        if let Some(limit) = fixed {
            return limit;
        }
        let ef = if params.ef_search > 0 {
            params.ef_search
        } else {
            self.config.get_ef_search()
        }
        .max(params.top_k);
        ef.saturating_mul(2 * self.config.get_m().max(1)).min(CAP)
    }

    pub(crate) fn flat_scan_applies(&self, params: &hyperspace_core::SearchParams) -> bool {
        if self.zonal || params.hybrid_query.is_some() {
            return false;
        }
        let nodes = self.nodes.count().min(self.storage.count());
        let deleted = if self.metadata.has_deletions.load(Ordering::Relaxed) {
            self.metadata.deleted.read().len() as usize
        } else {
            0
        };
        let live = nodes.saturating_sub(deleted);
        live > 0 && live <= self.flat_scan_limit(params)
    }

    /// Exact top-`k` over every live node (sequential scan, early-abandon threshold).
    /// Returns internal distances, ascending.
    pub(crate) fn search_flat_all(
        &self,
        query: &HyperVector,
        query_f32: Option<&[f32]>,
        k: usize,
        prep: Option<&QueryPrep>,
        mrl_dim: Option<usize>,
    ) -> Vec<(NodeId, f64)> {
        if k == 0 {
            return Vec::new();
        }
        let storage_view = self.storage.view();
        let n = self.nodes.count().min(storage_view.count()) as u32;
        let deleted = self
            .metadata
            .has_deletions
            .load(Ordering::Relaxed)
            .then(|| self.metadata.deleted.read());
        let deleted = deleted.as_deref().filter(|d| !d.is_empty());
        let kernel = self.kernel_for(query, query_f32, prep, mrl_dim);
        let bias = Self::dist_bias();
        let scan = |lo: u32, hi: u32| -> BinaryHeap<MaxCandidate> {
            let mut heap: BinaryHeap<MaxCandidate> = BinaryHeap::with_capacity(k + 1);
            let mut worst: Option<f64> = None;
            for id in lo..hi {
                if deleted.is_some_and(|d| d.contains(id)) {
                    continue;
                }
                if id + 4 < hi {
                    prefetch_bytes(storage_view.get(id + 4));
                }
                let d = self.dist_k(
                    kernel,
                    storage_view.get(id),
                    query,
                    query_f32,
                    prep,
                    mrl_dim,
                    worst,
                );
                if heap.len() < k {
                    heap.push(MaxCandidate::biased(id, d, bias));
                    if heap.len() == k {
                        worst = heap.peek().map(|w| w.unbiased(bias));
                    }
                } else if worst.is_some_and(|w| d < w) {
                    heap.pop();
                    heap.push(MaxCandidate::biased(id, d, bias));
                    worst = heap.peek().map(|w| w.unbiased(bias));
                }
            }
            heap
        };
        // Idle server: split the scan across cores (a scan is memory-bound per core, so a
        // single query gets the latency of a sharded scan). Under load every core already
        // serves another query and the scan stays on the calling thread.
        let parts = flat_scan_parallelism(n as usize);
        let heap = if parts > 1 {
            let chunk = n.div_ceil(parts as u32);
            let heaps: Vec<BinaryHeap<MaxCandidate>> = (0..parts as u32)
                .into_par_iter()
                .map(|p| scan(p * chunk, ((p + 1) * chunk).min(n)))
                .collect();
            let mut merged: BinaryHeap<MaxCandidate> = BinaryHeap::with_capacity(k + 1);
            for c in heaps.into_iter().flat_map(BinaryHeap::into_vec) {
                if merged.len() < k {
                    merged.push(c);
                } else if merged.peek().is_some_and(|w| c.distance < w.distance) {
                    merged.pop();
                    merged.push(c);
                }
            }
            merged
        } else {
            scan(0, n)
        };
        let mut out: Vec<(NodeId, f64)> = heap
            .into_iter()
            .map(|c| (c.id(), c.unbiased(bias)))
            .collect();
        out.sort_by(|a, b| a.1.total_cmp(&b.1));
        out
    }

    pub(crate) fn search_bruteforce_bitmap(
        &self,
        query: &HyperVector,
        k: usize,
        allowed: &RoaringBitmap,
        pq_lut: Option<&QueryPrep>,
        mrl_dim: Option<usize>,
    ) -> Vec<(NodeId, f64)> {
        const PARALLEL_THRESHOLD: usize = 4096;

        if k == 0 || allowed.is_empty() {
            return Vec::new();
        }
        let nodes_len = self.nodes.count() as u32;

        let local_lut = if pq_lut.is_none() {
            self.prepare_query(query, None)
        } else {
            None
        };
        let effective_lut = pq_lut.or(local_lut.as_ref());

        let q_f32_vec = if self.needs_query_f32() {
            Some(query.coords.iter().map(|&x| x as f32).collect::<Vec<_>>())
        } else {
            None
        };
        let q_f32_ref = q_f32_vec.as_deref();
        let kernel = self.kernel_for(query, q_f32_ref, effective_lut, mrl_dim);

        let allowed_len = allowed.len() as usize;
        let mut final_heap: BinaryHeap<MaxCandidate>;

        if allowed_len <= k * 2 {
            let storage_view = self.storage.view();
            let mut out = Vec::with_capacity(allowed_len);
            for id in allowed {
                if id >= nodes_len {
                    continue;
                }
                let bytes = storage_view.get(id);
                let d = self.dist_k(
                    kernel,
                    bytes,
                    query,
                    q_f32_ref,
                    effective_lut,
                    mrl_dim,
                    None,
                );
                out.push((id, d));
            }
            out.sort_by(|a, b| a.1.total_cmp(&b.1));
            out.truncate(k);
            // Internal distances: `search_with_allowed` finalizes them once.
            return out;
        }

        if allowed_len < PARALLEL_THRESHOLD {
            // Fast single-threaded sequential scan with prefetch and early-abort threshold
            let storage_view = self.storage.view();
            let mut heap = BinaryHeap::with_capacity(k + 1);
            let ids: Vec<u32> = allowed.iter().collect();
            let n_ids = ids.len();

            for (idx, &id) in ids.iter().enumerate() {
                if id >= nodes_len {
                    continue;
                }
                if idx + 4 < n_ids {
                    let pf_id = ids[idx + 4];
                    if pf_id < nodes_len {
                        prefetch_bytes(storage_view.get(pf_id));
                    }
                }
                let thresh = if heap.len() >= k {
                    heap.peek()
                        .map(|w: &MaxCandidate| w.unbiased(Self::dist_bias()))
                } else {
                    None
                };
                let bytes = storage_view.get(id);
                let d = self.dist_k(
                    kernel,
                    bytes,
                    query,
                    q_f32_ref,
                    effective_lut,
                    mrl_dim,
                    thresh,
                );

                if heap.len() < k {
                    heap.push(MaxCandidate::biased(id, d, Self::dist_bias()));
                } else if let Some(worst) = heap.peek() {
                    if d < worst.unbiased(Self::dist_bias()) {
                        heap.pop();
                        heap.push(MaxCandidate::biased(id, d, Self::dist_bias()));
                    }
                }
            }
            final_heap = heap;
        } else {
            // Parallel chunked scan across CPU cores using Rayon
            let ids: Vec<u32> = allowed.iter().collect();
            let num_threads = rayon::current_num_threads().max(1);
            let chunk_size = (ids.len() / (num_threads * 2)).max(1024);

            final_heap = ids
                .par_chunks(chunk_size)
                .map(|chunk| {
                    let storage_view = self.storage.view();
                    let mut local_heap = BinaryHeap::with_capacity(k + 1);
                    let n_chunk = chunk.len();

                    for (idx, &id) in chunk.iter().enumerate() {
                        if id >= nodes_len {
                            continue;
                        }
                        if idx + 4 < n_chunk {
                            let pf_id = chunk[idx + 4];
                            if pf_id < nodes_len {
                                prefetch_bytes(storage_view.get(pf_id));
                            }
                        }
                        let thresh = if local_heap.len() >= k {
                            local_heap
                                .peek()
                                .map(|w: &MaxCandidate| w.unbiased(Self::dist_bias()))
                        } else {
                            None
                        };
                        let bytes = storage_view.get(id);
                        let d = self.dist_k(
                            kernel,
                            bytes,
                            query,
                            q_f32_ref,
                            effective_lut,
                            mrl_dim,
                            thresh,
                        );

                        if local_heap.len() < k {
                            local_heap.push(MaxCandidate::biased(id, d, Self::dist_bias()));
                        } else if let Some(worst) = local_heap.peek() {
                            if d < worst.unbiased(Self::dist_bias()) {
                                local_heap.pop();
                                local_heap.push(MaxCandidate::biased(id, d, Self::dist_bias()));
                            }
                        }
                    }
                    local_heap
                })
                .reduce(
                    || BinaryHeap::with_capacity(k + 1),
                    |mut h1, h2| {
                        for c in h2 {
                            if h1.len() < k {
                                h1.push(c);
                            } else if let Some(worst) = h1.peek() {
                                if c.unbiased(Self::dist_bias()) < worst.unbiased(Self::dist_bias())
                                {
                                    h1.pop();
                                    h1.push(c);
                                }
                            }
                        }
                        h1
                    },
                );
        }

        let mut out = Vec::with_capacity(final_heap.len());
        while let Some(c) = final_heap.pop() {
            out.push((c.id(), c.unbiased(Self::dist_bias())));
        }
        out.reverse();
        // Internal distances: `search_with_allowed` finalizes them once.
        out
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn search_layer0_flat<F>(
        &self,
        flat_l0: &FlatLayer0Segment,
        start_node: NodeId,
        query: &HyperVector,
        q_f32_ref: Option<&[f32]>,
        k: usize,
        ef: usize,
        pq_lut: Option<&QueryPrep>,
        mrl_dim: Option<usize>,
        is_valid: &F,
        policy: TraversalPolicy,
        scratch: &mut VisitedScratch,
    ) -> Vec<(NodeId, f64)>
    where
        F: Fn(u32) -> bool,
    {
        let nodes_count = flat_l0.node_count();
        scratch.prepare(nodes_count);

        let ef_capacity = ef.max(k).max(16);
        let mut candidates = std::mem::take(&mut scratch.candidates_l0);
        let mut results = std::mem::take(&mut scratch.results_l0);

        candidates.clear();
        results.clear();
        if candidates.capacity() < ef_capacity {
            candidates.reserve(ef_capacity - candidates.capacity());
        }
        if results.capacity() < ef_capacity {
            results.reserve(ef_capacity - results.capacity());
        }

        let kernel = self.kernel_for(query, q_f32_ref, pq_lut, mrl_dim);
        let start_vec = flat_l0.get_vector(start_node);
        let d = self.dist_k(kernel, start_vec, query, q_f32_ref, pq_lut, mrl_dim, None);
        let first = Candidate::biased(start_node, d, Self::dist_bias());

        candidates.push(first);
        if is_valid(start_node) {
            results.push(std::cmp::Reverse(first));
        }
        let _ = scratch.mark_visited(start_node);

        let mut unvisited = SmallVec::<[NodeId; 64]>::new();
        let mut neighbors = SmallVec::<[NodeId; 64]>::new();
        let mut hop = SmallVec::<[NodeId; 64]>::new();
        let mut stale = 0usize;
        let mut thresh = if results.len() >= ef {
            results
                .peek()
                .map(|worst| worst.0.unbiased(Self::dist_bias()))
        } else {
            None
        };
        while let Some(cand) = candidates.pop() {
            if let Some(worst_dist) = thresh {
                if cand.unbiased(Self::dist_bias()) > worst_dist {
                    break;
                }
            }

            let cand_id = cand.id();
            if (cand_id as usize) >= nodes_count {
                continue;
            }

            // Zero-copy neighbor slice when immutable; seqlock snapshot when live-mutated.
            let nbr_slice: &[u32] =
                if let Some(slice) = flat_l0.neighbors_slice_if_immutable(cand_id) {
                    slice
                } else {
                    flat_l0.read_neighbors_into(cand_id, &mut neighbors);
                    &neighbors
                };
            // Warm the header/neighbor cache lines of the next beam candidate while scoring.
            if let Some(next) = candidates.peek() {
                let p = flat_l0.get_node_ptr(next.id());
                prefetch_l1(p);
                prefetch_l1(p.wrapping_add(64));
            }
            unvisited.clear();
            for &neighbor in nbr_slice {
                if (neighbor as usize) >= nodes_count || !scratch.mark_visited(neighbor) {
                    continue;
                }
                if policy.acorn && !is_valid(neighbor) {
                    let hop_slice: &[u32] =
                        if let Some(slice) = flat_l0.neighbors_slice_if_immutable(neighbor) {
                            slice
                        } else {
                            flat_l0.read_neighbors_into(neighbor, &mut hop);
                            &hop
                        };
                    for &h in hop_slice {
                        if (h as usize) < nodes_count && is_valid(h) && scratch.mark_visited(h) {
                            unvisited.push(h);
                        }
                    }
                    continue;
                }
                unvisited.push(neighbor);
            }
            let mut improved = false;

            let u_len = unvisited.len();
            // Prefetch initial unvisited slots
            for &pf_id in unvisited.iter().take(3) {
                prefetch_bytes(flat_l0.get_vector(pf_id));
            }

            for (idx, &neighbor) in unvisited.iter().enumerate() {
                if idx + 3 < u_len {
                    prefetch_bytes(flat_l0.get_vector(unvisited[idx + 3]));
                }

                let neighbor_vec = flat_l0.get_vector(neighbor);
                let dist = self.dist_k(
                    kernel,
                    neighbor_vec,
                    query,
                    q_f32_ref,
                    pq_lut,
                    mrl_dim,
                    thresh,
                );

                if thresh.is_none_or(|worst_dist| dist <= worst_dist) {
                    let c = Candidate::biased(neighbor, dist, Self::dist_bias());
                    candidates.push(c);

                    if is_valid(neighbor) {
                        results.push(std::cmp::Reverse(c));
                        improved = true;
                        if results.len() > ef {
                            results.pop();
                        }
                        if results.len() >= ef {
                            thresh = results
                                .peek()
                                .map(|worst| worst.0.unbiased(Self::dist_bias()));
                        }
                    }
                }
            }
            if improved {
                stale = 0;
            } else {
                stale += 1;
                if policy.patience > 0 && stale >= policy.patience && results.len() >= k {
                    break;
                }
            }
        }

        let mut output = Vec::with_capacity(k.min(results.len()));
        while let Some(std::cmp::Reverse(c)) = results.pop() {
            output.push((c.id(), c.unbiased(Self::dist_bias())));
        }
        output.reverse();
        output.truncate(k);

        candidates.clear();
        results.clear();
        scratch.candidates_l0 = candidates;
        scratch.results_l0 = results;
        output
    }
}
