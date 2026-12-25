//! Graph search, brute-force scans and reading points in pages.

use crate::distance::{DistKernel, QueryPrep};
use crate::links::Node;
use crate::scan::{ActiveSearch, ScanMode};
use crate::scratch::{
    prefetch_bytes, prefetch_l1, Candidate, QUERY_F32_SCRATCH, QUERY_F64_SCRATCH, VISITED_SCRATCH,
};
use crate::{layer0, HnswIndex, NodeId};
use hyperspace_core::vector::HyperVector;
use hyperspace_core::{FilterExpr, Metric, QuantizationMode};
use roaring::RoaringBitmap;
use smallvec::SmallVec;
use std::collections::BinaryHeap;
use std::sync::atomic::Ordering;

/// Candidates per result re-scored on the full vector after a per-request MRL search.
pub(crate) const MRL_REQUEST_POOL: usize = 4;

/// Per-query layer-0 traversal policy.
#[derive(Clone, Copy, Default)]
pub(crate) struct TraversalPolicy {
    /// ACORN-style filtered traversal: filtered-out neighbors are never scored; instead
    /// their own neighbors (2-hop) are explored, keeping the predicate subgraph connected
    /// while spending distance evaluations only on matching nodes.
    pub(crate) acorn: bool,
    /// Adaptive-ef early termination: stop after this many consecutive expansions that
    /// did not improve the result set (0 = disabled, classic HNSW termination only).
    pub(crate) patience: usize,
}

/// Unified precomputed query context for HNSW upper-layer routing and Layer-0 evaluation.
#[derive(Copy, Clone)]
pub(crate) struct QueryContext<'a> {
    pub(crate) query: &'a HyperVector,
    pub(crate) query_f32: Option<&'a [f32]>,
    pub(crate) query_klein: Option<&'a HyperVector>,
    pub(crate) query_klein_f32: Option<&'a [f32]>,
    pub(crate) pq_lut: Option<&'a QueryPrep>,
    pub(crate) mrl_dim: Option<usize>,
}

impl<M: Metric> HnswIndex<M> {
    pub fn search_momentum(
        &self,
        trajectory: &[Vec<f64>],
        filter: &std::collections::HashMap<String, String>,
        complex_filters: &[FilterExpr],
        params: &hyperspace_core::SearchParams,
    ) -> Result<Vec<(NodeId, f64)>, String> {
        if trajectory.len() < 2 {
            return Err("Momentum traversal requires at least 2 points in trajectory".into());
        }
        let past = &trajectory[trajectory.len() - 2];
        let current = &trajectory[trajectory.len() - 1];

        // 1. Extrapolate to find the semantic destination using metric-specific geometry
        let predicted = M::extrapolate_momentum(past, current, 1.0)?;

        // 2. Perform greedy search around the predicted destination
        Ok(self.search(&predicted, filter, complex_filters, params))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn search(
        &self,
        query: &[f64],
        filter: &std::collections::HashMap<String, String>,
        complex_filters: &[FilterExpr],
        params: &hyperspace_core::SearchParams,
    ) -> Vec<(NodeId, f64)> {
        // If hybrid query is present, we use RRF Fusion
        if let Some(text) = params.hybrid_query.as_deref() {
            return self.search_hybrid(query, filter, complex_filters, text, params);
        }

        let allowed_bitmap = if filter.is_empty() && complex_filters.is_empty() {
            None
        } else {
            let bm = self.build_allowed_bitmap(filter, complex_filters);
            if bm.as_ref().is_some_and(roaring::RoaringBitmap::is_empty) {
                return Vec::new();
            }
            bm
        };

        self.search_with_allowed(query, allowed_bitmap.as_ref(), params)
    }

    pub(crate) fn ensure_spatial_index(&self) {
        let count = self.count_nodes() as u32;
        let start = self.spatial_index.indexed_count();
        if start >= count {
            return;
        }
        let mut scratch = Vec::with_capacity(self.dimension);
        for id in start..count {
            self.with_vector_coords(id, &mut scratch, |coords| {
                self.spatial_index.insert_vector(id, coords);
            });
        }
    }

    pub fn search_with_allowed(
        &self,
        query: &[f64],
        allowed_bitmap: Option<&roaring::RoaringBitmap>,
        params: &hyperspace_core::SearchParams,
    ) -> Vec<(NodeId, f64)> {
        self.search_impl(query, allowed_bitmap, params, ScanMode::Auto)
    }

    pub(crate) fn search_impl(
        &self,
        query: &[f64],
        allowed_bitmap: Option<&roaring::RoaringBitmap>,
        params: &hyperspace_core::SearchParams,
        mode: ScanMode,
    ) -> Vec<(NodeId, f64)> {
        let _active = ActiveSearch::enter();
        if allowed_bitmap.is_some_and(roaring::RoaringBitmap::is_empty) {
            return Vec::new();
        }

        // 1. Validate query.
        if query.len() != self.dimension || M::validate(query).is_err() {
            return Vec::new();
        }
        let needs_rotation = matches!(
            self.mode,
            QuantizationMode::Turbo | QuantizationMode::Binary | QuantizationMode::Ternary
        );
        let mut q_coords_scratch =
            QUERY_F64_SCRATCH.with(|cell| std::mem::take(&mut *cell.borrow_mut()));
        q_coords_scratch.clear();
        q_coords_scratch.extend_from_slice(query);
        let mut q_vec = Self::build_hyper_vector(q_coords_scratch);

        if needs_rotation {
            if self.mode == QuantizationMode::Turbo {
                let head_dim = if self.dimension == 801 && M::name() == "hybrid" {
                    33
                } else {
                    0
                };
                let tail_dim = self.dimension.saturating_sub(head_dim);
                QUERY_F32_SCRATCH.with(|buf| {
                    let mut b = buf.borrow_mut();
                    b.clear();
                    b.reserve(tail_dim);
                    b.extend(q_vec.coords[head_dim..].iter().map(|&x| x as f32));
                    hyperspace_core::turbo_rot::rotate_vector_in_place(&mut b);
                    for i in 0..tail_dim {
                        q_vec.coords[head_dim + i] = b[i] as f64;
                    }
                });
            } else if self.mode == QuantizationMode::Binary {
                QUERY_F32_SCRATCH.with(|buf| {
                    let mut b = buf.borrow_mut();
                    b.clear();
                    b.reserve(q_vec.coords.len());
                    b.extend(q_vec.coords.iter().map(|&x| x as f32));
                    hyperspace_core::turbo_rot::rotate_vector_in_place(&mut b);
                    for i in 0..q_vec.coords.len() {
                        q_vec.coords[i] = b[i] as f64;
                    }
                });
            } else if self.mode == QuantizationMode::Ternary {
                let head_dim = if self.dimension == 801 && M::name() == "hybrid" {
                    33
                } else {
                    0
                };
                let tail_dim = self.dimension.saturating_sub(head_dim);
                QUERY_F32_SCRATCH.with(|buf| {
                    let mut b = buf.borrow_mut();
                    b.clear();
                    b.reserve(tail_dim);
                    b.extend(q_vec.coords[head_dim..].iter().map(|&x| x as f32));
                    hyperspace_core::turbo_rot::rotate_vector_in_place(&mut b);
                    for i in 0..tail_dim {
                        q_vec.coords[head_dim + i] = b[i] as f64;
                    }
                });
            }
        }

        let (_, entry_node) = self.load_entry_state();

        // FIX #3: Merge both checks into a single lock-free call.
        let start_layer = {
            let nodes_count = self.nodes.count();
            if nodes_count == 0 || (entry_node as usize) >= nodes_count {
                QUERY_F64_SCRATCH.with(|cell| *cell.borrow_mut() = q_vec.coords);
                return vec![];
            }
            self.nodes.get(entry_node as usize).map_or(0, Node::level)
        };

        let query_klein = if start_layer > 0 {
            self.compute_query_klein(&q_vec)
        } else {
            None
        };
        let query_klein_f32: Option<SmallVec<[f32; 256]>> = if start_layer > 0 {
            self.compute_query_klein_f32(&q_vec)
        } else {
            None
        };
        let query_klein_f32_ref = query_klein_f32.as_deref();

        let needs_f32 = self.needs_query_f32();
        let mut query_f32_scratch = if needs_f32 {
            let mut v =
                VISITED_SCRATCH.with(|cell| std::mem::take(&mut cell.borrow_mut().query_f32));
            v.clear();
            v.extend(q_vec.coords.iter().map(|&x| x as f32));
            Some(v)
        } else {
            None
        };
        let q_f32_ref = query_f32_scratch.as_deref();

        let pq_lut_buf = self.prepare_query(&q_vec, q_f32_ref);
        let pq_lut_ref = pq_lut_buf.as_ref();
        let qctx = QueryContext {
            query: &q_vec,
            query_f32: q_f32_ref,
            query_klein: query_klein.as_ref(),
            query_klein_f32: query_klein_f32_ref,
            pq_lut: pq_lut_ref,
            mrl_dim: params.mrl_dimension,
        };

        if mode == ScanMode::Auto
            && allowed_bitmap.is_none()
            && params.mrl_dimension.is_none()
            && params.hybrid_query.is_none()
        {
            self.sample_query(query);
        }
        // Per-request MRL truncation ranks by prefix distances: keep a pool of
        // `MRL_REQUEST_POOL × top_k` candidates and re-score it on the full vector below
        // (re-scoring only the top-k was measured at 85% recall vs 96% for a full search).
        let result_k = if params.mrl_dimension.is_some() {
            params.top_k.saturating_mul(MRL_REQUEST_POOL)
        } else {
            params.top_k
        };
        let flat = match mode {
            ScanMode::Auto => self.flat_scan_applies(params),
            ScanMode::Graph => false,
            ScanMode::Flat => true,
        };
        let mut candidates = if allowed_bitmap.is_none() && flat {
            // Small index: an exact sequential scan touches fewer cache lines than a
            // graph walk that would visit most nodes anyway (and has 100% recall).
            self.search_flat_all(
                qctx.query,
                qctx.query_f32,
                result_k,
                qctx.pq_lut,
                qctx.mrl_dim,
            )
        } else {
            let storage_view = self.storage.view();
            let mut curr_dist = if (entry_node as usize) < storage_view.count() {
                self.dist_upper_bytes(
                    storage_view.get(entry_node),
                    qctx.query,
                    qctx.query_f32,
                    qctx.query_klein,
                    qctx.query_klein_f32,
                    qctx.pq_lut,
                    qctx.mrl_dim,
                )
            } else {
                f64::MAX
            };
            let mut curr_node = entry_node;

            // 1. Zoom-in phase: Greedy search from top to layer 1.
            {
                let nodes_count = self.nodes.count().min(storage_view.count());
                for level in (1..=start_layer).rev() {
                    let mut changed = true;
                    while changed {
                        changed = false;
                        if (curr_node as usize) >= nodes_count {
                            break;
                        }
                        let Some(node) = self.nodes.get(curr_node as usize) else {
                            break;
                        };
                        if node.level() < level {
                            break;
                        }
                        let neighbor_ids: SmallVec<[NodeId; 16]> =
                            node.upper[level - 1].read().iter().copied().collect();
                        for neighbor in neighbor_ids {
                            if (neighbor as usize) >= nodes_count {
                                continue;
                            }
                            let d = self.dist_upper_bytes(
                                storage_view.get(neighbor),
                                qctx.query,
                                qctx.query_f32,
                                qctx.query_klein,
                                qctx.query_klein_f32,
                                qctx.pq_lut,
                                qctx.mrl_dim,
                            );
                            if d < curr_dist {
                                curr_dist = d;
                                curr_node = neighbor;
                                changed = true;
                            }
                        }
                    }
                }
            }

            // 2. Local search phase: Layer 0 with Filter
            // RECALL FIX #4: Enforce ef >= top_k. Per HNSW spec the beam size must
            // be at least as large as the number of results requested, or the
            // result set is truncated to ef < top_k silently.
            let ef_for_search = params.ef_search.max(result_k);
            self.search_layer0(
                curr_node,
                qctx.query,
                qctx.query_f32,
                result_k,
                ef_for_search,
                allowed_bitmap,
                qctx.pq_lut,
                qctx.mrl_dim,
            )
        };

        // MRL Reranking: If we used truncated search, we must recalculate full distance for the results.
        if params.mrl_dimension.is_some() {
            for cand in &mut candidates {
                cand.1 = self.dist_mrl_opt(cand.0, &q_vec, q_f32_ref, pq_lut_ref, None, None);
            }
            candidates.sort_by(|a, b| a.1.total_cmp(&b.1));
            candidates.truncate(params.top_k);
        }

        if let Some(v) = query_f32_scratch.take() {
            VISITED_SCRATCH.with(|cell| cell.borrow_mut().query_f32 = v);
        }
        QUERY_F64_SCRATCH.with(|cell| *cell.borrow_mut() = q_vec.coords);

        if params.use_wasserstein {
            for cand in &mut candidates {
                let vec = self.get_vector_original(cand.0);
                cand.1 =
                    hyperspace_core::wasserstein::WassersteinDistance::compute(query, &vec.coords);
            }
            candidates.sort_by(|a, b| a.1.total_cmp(&b.1));
            // Ensure we keep only top k
            candidates.truncate(params.top_k);
        } else {
            for cand in &mut candidates {
                cand.1 = Self::finalize_distance(cand.1);
            }
        }

        candidates
    }

    pub fn peek(
        &self,
        limit: usize,
        offset: usize,
    ) -> Vec<(u32, Vec<f64>, std::collections::HashMap<String, String>)> {
        // FIX #6: Hold a single lock-free count (boxcar) for the entire loop.
        let max_len = self.nodes.count();

        let mut result = Vec::with_capacity(limit);
        let mut skipped = 0;

        // FIX #6: Hold a single read-lock for the entire loop instead of acquiring it per-iteration.
        let deleted = self.metadata.deleted.read();
        for id in (0..max_len).rev() {
            if result.len() >= limit {
                break;
            }
            let id = id as u32;

            if deleted.contains(id) {
                continue;
            }

            if skipped < offset {
                skipped += 1;
                continue;
            }

            let vec = self.get_vector_original(id).coords;
            let meta = self.metadata.get_forward_hashmap(id).unwrap_or_default();
            result.push((id, vec, meta));
        }
        result
    }

    pub fn peek_all(&self) -> Vec<(u32, Vec<f64>, std::collections::HashMap<String, String>)> {
        // FIX #6: Lock-free count via boxcar.
        let max_len = self.nodes.count();

        let mut result = Vec::with_capacity(max_len);

        // FIX #6: Hold a single read-lock for the entire loop instead of acquiring it per-iteration.
        let deleted = self.metadata.deleted.read();
        for id in 0..max_len {
            let id = id as u32;
            if deleted.contains(id) {
                continue;
            }
            let vec = self.get_vector_original(id).coords;
            let meta = self.metadata.get_forward_hashmap(id).unwrap_or_default();
            result.push((id, vec, meta));
        }
        result
    }

    /// ACORN-style filtered traversal (`HS_FILTER_ACORN`, default on). Only engaged for
    /// filters that keep < 50% of the graph and are too large for the brute-force path.
    pub(crate) fn acorn_enabled() -> bool {
        static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ON.get_or_init(|| {
            std::env::var("HS_FILTER_ACORN").map_or(true, |v| {
                !matches!(v.to_lowercase().as_str(), "0" | "false" | "no" | "off")
            })
        })
    }

    /// Adaptive-ef patience (`HS_SEARCH_PATIENCE`, default 0 = disabled): layer-0 search
    /// stops after this many consecutive non-improving expansions once `k` results exist.
    pub(crate) fn search_patience() -> usize {
        static P: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        *P.get_or_init(|| {
            std::env::var("HS_SEARCH_PATIENCE")
                .ok()
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(0)
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn search_layer0(
        &self,
        start_node: NodeId,
        query: &HyperVector,
        caller_q_f32: Option<&[f32]>,
        k: usize,
        ef: usize,
        allowed: Option<&RoaringBitmap>,
        pq_lut: Option<&QueryPrep>,
        mrl_dim: Option<usize>,
    ) -> Vec<(NodeId, f64)> {
        // LOCK-FREE: boxcar::Vec — no global read lock needed.
        let nodes_count = self.nodes.count();

        // Fast-path: Only acquire `deleted.read()` when no explicit allow-list is given
        // AND deletions have actually occurred (or bitmap is non-empty).
        let deleted_guard =
            if allowed.is_none() && self.metadata.has_deletions.load(Ordering::Relaxed) {
                let guard = self.metadata.deleted.read();
                if guard.is_empty() {
                    None
                } else {
                    Some(guard)
                }
            } else {
                None
            };

        let policy = TraversalPolicy {
            acorn: Self::acorn_enabled()
                && allowed.is_some_and(|bm| (bm.len() as f64) < 0.5 * nodes_count as f64),
            patience: Self::search_patience(),
        };

        let is_valid = |id: u32| -> bool {
            if let Some(bm) = allowed {
                bm.contains(id)
            } else if let Some(ref del) = deleted_guard {
                !del.contains(id)
            } else {
                true
            }
        };

        if let Some(allowed_bitmap) = allowed {
            if allowed_bitmap.len() <= self.filtered_bruteforce_threshold(nodes_count, ef) {
                return self.search_bruteforce_bitmap(query, k, allowed_bitmap, pq_lut, mrl_dim);
            }
        }

        // Safety check start_node
        if (start_node as usize) >= nodes_count {
            return vec![];
        }

        VISITED_SCRATCH.with(|scratch_cell| {
            let mut scratch = scratch_cell.borrow_mut();

            let needs_f32 = self.needs_query_f32();
            let mut query_f32 = std::mem::take(&mut scratch.query_f32);
            if needs_f32 && caller_q_f32.is_none() {
                query_f32.clear();
                query_f32.extend(query.coords.iter().map(|&x| x as f32));
            }
            let q_f32_ref = caller_q_f32.or({
                if needs_f32 {
                    Some(query_f32.as_slice())
                } else {
                    None
                }
            });

            let flat_guard = self.flat_l0.load();
            if let Some(ref flat_l0) = *flat_guard {
                // Only use the frozen segment while it covers every live node; nodes
                // appended after the freeze would otherwise be unreachable (recall loss).
                if (start_node as usize) < flat_l0.node_count()
                    && flat_l0.node_count() >= nodes_count
                {
                    let out = self.search_layer0_flat(
                        flat_l0,
                        start_node,
                        query,
                        q_f32_ref,
                        k,
                        ef,
                        pq_lut,
                        mrl_dim,
                        &is_valid,
                        policy,
                        &mut scratch,
                    );
                    scratch.query_f32 = query_f32;
                    return out;
                }
            }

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

            scratch.prepare(nodes_count);
            let d = self.dist_mrl_opt(start_node, query, q_f32_ref, pq_lut, mrl_dim, None);
            let first = Candidate::biased(start_node, d, Self::dist_bias());

            candidates.push(first);
            if is_valid(start_node) {
                results.push(std::cmp::Reverse(first));
            }
            let _ = scratch.mark_visited(start_node);

            let storage_view = self.storage.view();
            let kernel = self.kernel_for(query, q_f32_ref, pq_lut, mrl_dim);
            let mut unvisited = SmallVec::<[NodeId; 64]>::new();
            let l0_view = self.layer0.view();
            let mut neighbor_buf = layer0::Links::new();
            let mut hop_buf = layer0::Links::new();
            let mut stale = 0usize;
            let mut thresh = if results.len() >= ef {
                results
                    .peek()
                    .map(|worst| worst.0.unbiased(Self::dist_bias()))
            } else {
                None
            };
            while let Some(cand) = candidates.pop() {
                // Lower Bound Pruning:
                if let Some(worst_dist) = thresh {
                    if cand.unbiased(Self::dist_bias()) > worst_dist {
                        break;
                    }
                }

                let cand_id = cand.id();
                if (cand_id as usize) >= nodes_count {
                    continue;
                }

                // LOCK-FREE: seqlocked flat layer-0 slot (no per-node lock / pointer chase)
                l0_view.read_into(cand_id, &mut neighbor_buf);
                // Warm the adjacency slot of the next beam candidate while we compute distances.
                if let Some(next) = candidates.peek() {
                    prefetch_l1(l0_view.slot_ptr(next.id()));
                }
                unvisited.clear();
                for &neighbor in &neighbor_buf {
                    if (neighbor as usize) >= nodes_count || !scratch.mark_visited(neighbor) {
                        continue;
                    }
                    if policy.acorn && !is_valid(neighbor) {
                        // ACORN 2-hop: route through the filtered-out node without scoring it.
                        l0_view.read_into(neighbor, &mut hop_buf);
                        for &h in &hop_buf {
                            if (h as usize) < nodes_count && is_valid(h) && scratch.mark_visited(h)
                            {
                                unvisited.push(h);
                            }
                        }
                        continue;
                    }
                    unvisited.push(neighbor);
                }
                let mut improved = false;

                let u_len = unvisited.len();
                for &pf_id in unvisited.iter().take(3) {
                    prefetch_bytes(storage_view.get(pf_id));
                }

                for (idx, &neighbor) in unvisited.iter().enumerate() {
                    if idx + 3 < u_len {
                        let lookahead_n = unvisited[idx + 3];
                        prefetch_bytes(storage_view.get(lookahead_n));
                    }

                    let neighbor_bytes = storage_view.get(neighbor);
                    let dist = self.dist_k(
                        kernel,
                        neighbor_bytes,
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

                // Adaptive ef: stop once the beam has stopped producing better results.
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
            scratch.query_f32 = query_f32;
            output
        })
    }

    // Search candidates on a layer (returns Heap instead of sorted vec)
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn search_layer_candidates(
        &self,
        start_node: NodeId,
        query: &HyperVector,
        query_f32: Option<&[f32]>,
        query_klein: Option<&HyperVector>,
        query_klein_f32: Option<&[f32]>,
        pq_lut: Option<&QueryPrep>,
        level: usize,
        ef: usize,
    ) -> BinaryHeap<Candidate> {
        // LOCK-FREE: boxcar::Vec
        let nodes_count = self.nodes.count();

        if (start_node as usize) >= nodes_count {
            return BinaryHeap::new();
        }
        let Some(start_node_ref) = self.nodes.get(start_node as usize) else {
            return BinaryHeap::new();
        };
        if start_node_ref.level() < level {
            return BinaryHeap::new();
        }

        VISITED_SCRATCH.with(|scratch_cell| {
            let mut scratch = scratch_cell.borrow_mut();
            scratch.prepare(nodes_count);

            let ef_capacity = ef.max(16);
            let mut candidates = std::mem::take(&mut scratch.candidates_layer);
            let mut results = std::mem::take(&mut scratch.results_layer);

            candidates.clear();
            results.clear();
            if candidates.capacity() < ef_capacity {
                candidates.reserve(ef_capacity - candidates.capacity());
            }
            if results.capacity() < ef_capacity {
                results.reserve(ef_capacity - results.capacity());
            }

            let d = self.dist_upper(
                start_node,
                query,
                query_f32,
                query_klein,
                query_klein_f32,
                pq_lut,
                None,
            );
            let first = Candidate::biased(start_node, d, Self::dist_bias());

            candidates.push(first);
            results.push(std::cmp::Reverse(first));
            let _ = scratch.mark_visited(start_node);

            let storage_view = self.storage.view();
            let mut unvisited = SmallVec::<[NodeId; 64]>::new();
            let mut neighbor_buf = layer0::Links::new();
            while let Some(cand) = candidates.pop() {
                let mut curr_worst = results.peek().unwrap().0.unbiased(Self::dist_bias());
                if cand.unbiased(Self::dist_bias()) > curr_worst && results.len() >= ef {
                    break;
                }

                let cand_id = cand.id();
                if (cand_id as usize) >= nodes_count {
                    continue;
                }

                if !self.links_into(cand_id, level, &mut neighbor_buf) {
                    continue;
                }
                unvisited.clear();
                for &neighbor in &neighbor_buf {
                    if (neighbor as usize) < nodes_count && scratch.mark_visited(neighbor) {
                        unvisited.push(neighbor);
                    }
                }

                let u_len = unvisited.len();
                for &pf_id in unvisited.iter().take(3) {
                    prefetch_bytes(storage_view.get(pf_id));
                }

                let has_klein = query_klein.is_some() || query_klein_f32.is_some();
                let kernel = if has_klein {
                    DistKernel::Generic
                } else {
                    self.kernel_for(query, query_f32, pq_lut, None)
                };
                for (idx, &neighbor) in unvisited.iter().enumerate() {
                    if idx + 3 < u_len {
                        let lookahead_n = unvisited[idx + 3];
                        prefetch_bytes(storage_view.get(lookahead_n));
                    }

                    let neighbor_bytes = storage_view.get(neighbor);
                    let thresh = if results.len() >= ef && !has_klein {
                        Some(curr_worst)
                    } else {
                        None
                    };
                    let dist = if has_klein {
                        self.dist_upper_bytes(
                            neighbor_bytes,
                            query,
                            query_f32,
                            query_klein,
                            query_klein_f32,
                            pq_lut,
                            None,
                        )
                    } else {
                        self.dist_k(
                            kernel,
                            neighbor_bytes,
                            query,
                            query_f32,
                            pq_lut,
                            None,
                            thresh,
                        )
                    };

                    if results.len() < ef || dist < curr_worst {
                        let c = Candidate::biased(neighbor, dist, Self::dist_bias());
                        candidates.push(c);
                        results.push(std::cmp::Reverse(c));

                        if results.len() > ef {
                            results.pop();
                        }
                        if results.len() >= ef {
                            curr_worst = results.peek().unwrap().0.unbiased(Self::dist_bias());
                        }
                    }
                }
            }
            candidates.clear();
            scratch.candidates_layer = candidates;
            let mut out = BinaryHeap::with_capacity(results.len());
            for r in results.drain() {
                out.push(r.0);
            }
            results.clear();
            scratch.results_layer = results;
            out
        })
    }
}
