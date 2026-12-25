//! Links of the graph: reading, choosing and pruning neighbours.

use crate::scratch::{Candidate, SelectScratch, QUERY_F32_SCRATCH, SELECT_SCRATCH};
use crate::{layer0, HnswIndex, NodeId};
use hyperspace_core::vector::HyperVector;
use hyperspace_core::{GlobalConfig, Metric};
use parking_lot::RwLock;
use roaring::RoaringBitmap;
use smallvec::SmallVec;
use std::collections::BinaryHeap;

/// Upper-layer (level >= 1) neighbor list; layer-0 lists live in [`layer0::Layer0Arena`].
pub(crate) type UpperLinks = RwLock<SmallVec<[NodeId; 16]>>;

#[derive(Debug)]
pub(crate) struct Node {
    pub(crate) id: NodeId,
    /// `upper[l - 1]` = neighbors on level `l`. Empty (no allocation) for level-0 nodes,
    /// which are `1 - 1/M` of the graph (~94% with `M = 16`).
    pub(crate) upper: Box<[UpperLinks]>,
}

impl Node {
    pub(crate) fn new(id: NodeId, level: usize) -> Self {
        Self {
            id,
            upper: (0..level).map(|_| RwLock::new(SmallVec::new())).collect(),
        }
    }

    /// Top level this node participates in (0 = layer-0 only).
    #[inline(always)]
    pub(crate) fn level(&self) -> usize {
        self.upper.len()
    }
}

impl<M: Metric> HnswIndex<M> {
    /// Offset subtracted from distances before packing them into `f32` candidates.
    /// Hyperbolic metrics (Poincaré / Lorentz) return `cosh(d) >= 1`; storing
    /// `cosh(d) - 1` preserves precision for near neighbors (`cosh(d) - 1 ≈ d²/2`).
    #[inline(always)]
    pub(crate) fn dist_bias() -> f64 {
        if matches!(M::name(), "poincare" | "lorentz") {
            1.0
        } else {
            0.0
        }
    }

    /// Vamana-style α for the RNG neighbor heuristic (`HS_HNSW_ALPHA`, default 1.0 =
    /// classic HNSW). α > 1 keeps more long-range edges, improving recall on hard data.
    pub(crate) fn rng_alpha() -> f64 {
        static ALPHA: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
        *ALPHA.get_or_init(|| {
            std::env::var("HS_HNSW_ALPHA")
                .ok()
                .and_then(|v| v.parse::<f64>().ok())
                .filter(|a| a.is_finite() && *a >= 1.0)
                .unwrap_or(1.0)
        })
    }

    /// RNG domination test: `true` when the candidate is "covered" by an already
    /// selected neighbor (`α · d(cand, neighbor) < d(cand, query)`). Squared-type
    /// distances (L2², cosh−1 ≈ d²/2) scale with α².
    #[inline(always)]
    pub(crate) fn rng_dominated(dist_to_neighbor: f64, cand_dist: f64, alpha: f64) -> bool {
        if alpha <= 1.0 {
            return dist_to_neighbor < cand_dist;
        }
        let scale = if matches!(
            M::name(),
            "l2" | "cosine" | "poincare" | "lorentz" | "hybrid"
        ) {
            alpha * alpha
        } else {
            alpha
        };
        let bias = Self::dist_bias();
        (dist_to_neighbor - bias) * scale < cand_dist - bias
    }

    /// Layer-0 slot capacity: the largest list the prune policy can leave behind
    /// (`m_max` plus the 25% slack used by decode-heavy modes, plus the link being added),
    /// and never less than the longest list being restored from a snapshot.
    pub(crate) fn layer0_capacity(config: &GlobalConfig, longest_loaded: usize) -> usize {
        let m_max = config.get_m() * 2;
        ((m_max * 5 / 4).max(m_max + 2) + 1)
            .max(longest_loaded)
            .max(8)
    }

    pub(crate) fn build_layer0(
        config: &GlobalConfig,
        lists: Vec<Vec<NodeId>>,
    ) -> layer0::Layer0Arena {
        let longest = lists.iter().map(Vec::len).max().unwrap_or(0);
        let arena = layer0::Layer0Arena::new(Self::layer0_capacity(config, longest));
        for (id, list) in lists.into_iter().enumerate() {
            arena.set(id as u32, &list);
        }
        arena
    }

    /// All levels of a node's adjacency, level 0 first (snapshot format).
    pub(crate) fn snapshot_layers(&self, node: &Node) -> Vec<Vec<NodeId>> {
        let mut out = Vec::with_capacity(node.level() + 1);
        let mut l0 = layer0::Links::new();
        self.layer0.read_into(node.id, &mut l0);
        out.push(l0.to_vec());
        for upper in &*node.upper {
            out.push(upper.read().to_vec());
        }
        out
    }

    /// Snapshot of `id`'s neighbors on `level` into `out`. Returns `false` if the node
    /// does not exist or does not reach `level`.
    pub(crate) fn links_into(&self, id: NodeId, level: usize, out: &mut layer0::Links) -> bool {
        out.clear();
        let Some(node) = self.nodes.get(id as usize) else {
            return false;
        };
        if level == 0 {
            self.layer0.read_into(id, out);
            return true;
        }
        match node.upper.get(level - 1) {
            Some(l) => {
                out.extend_from_slice(&l.read());
                true
            }
            None => false,
        }
    }

    /// Mutates `id`'s neighbor list on `level` under its writer lock; returns the new length
    /// (0 if the node does not reach `level`).
    pub(crate) fn links_update(
        &self,
        id: NodeId,
        level: usize,
        f: impl FnOnce(&mut layer0::Links),
    ) -> usize {
        if level == 0 {
            if (id as usize) >= self.nodes.count() {
                return 0;
            }
            return self.layer0.update(id, f);
        }
        let Some(node) = self.nodes.get(id as usize) else {
            return 0;
        };
        let Some(lock) = node.upper.get(level - 1) else {
            return 0;
        };
        let mut guard = lock.write();
        let mut buf = layer0::Links::from_slice(&guard);
        f(&mut buf);
        *guard = SmallVec::from_slice(&buf);
        guard.len()
    }

    pub(crate) fn links_set(&self, id: NodeId, level: usize, links: &[NodeId]) {
        self.links_update(id, level, |buf| {
            buf.clear();
            buf.extend_from_slice(links);
        });
    }

    /// HNSW Heuristic for neighbor selection
    pub(crate) fn select_neighbors(
        &self,
        _query_vec: &HyperVector,
        candidates: BinaryHeap<Candidate>,
        m: usize,
        alpha: f64,
    ) -> Vec<NodeId> {
        let mut sorted_candidates = candidates.into_sorted_vec();

        // Task 6.4: Density-based HNSW graph pruning
        let mut actual_m = m;
        if self.density_pruning && !sorted_candidates.is_empty() {
            let n_samples = sorted_candidates.len().min(m);
            let mut sum_dist = 0.0;
            // sorted_candidates has smallest distance at the end (due to Reverse Ord logic)
            for i in 0..n_samples {
                sum_dist +=
                    sorted_candidates[sorted_candidates.len() - 1 - i].unbiased(Self::dist_bias());
            }
            let avg_dist = sum_dist / (n_samples as f64);

            if avg_dist > 1.95 {
                actual_m = (m / 2).max(1);
            }
        }

        let mut result = Vec::with_capacity(actual_m);
        let storage_view = self.storage.view();
        let storage_count = storage_view.count();

        if self.can_dist_storage_pair() {
            let mut pruned = SmallVec::<[NodeId; 32]>::new();
            while let Some(cand) = sorted_candidates.pop() {
                if result.len() >= actual_m {
                    break;
                }
                let cand_id = cand.id();
                if (cand_id as usize) >= storage_count {
                    continue;
                }
                let cand_dist = cand.unbiased(Self::dist_bias());
                let cand_bytes = storage_view.get(cand_id);
                let mut is_good = true;
                for &neighbor_id in &result {
                    let neighbor_bytes = storage_view.get(neighbor_id);
                    let dist_to_neighbor =
                        self.dist_storage_bytes_pair(cand_bytes, neighbor_bytes, Some(cand_dist));
                    if Self::rng_dominated(dist_to_neighbor, cand_dist, alpha) {
                        is_good = false;
                        break;
                    }
                }
                if is_good {
                    result.push(cand_id);
                } else if pruned.len() < actual_m {
                    pruned.push(cand_id);
                }
            }
            let min_keep = if M::name() == "poincare" || M::name() == "lorentz" {
                (actual_m / 4).max(2).min(actual_m)
            } else {
                2.min(actual_m)
            };
            if !self.density_pruning && result.len() < min_keep {
                for &id in &pruned {
                    if result.len() >= min_keep {
                        break;
                    }
                    result.push(id);
                }
            }
            return result;
        }

        SELECT_SCRATCH.with(|sel_cell| {
            let mut sel = sel_cell.borrow_mut();
            let SelectScratch {
                result_coords,
                result_alphas,
                pruned,
            } = &mut *sel;
            result_coords.clear();
            result_alphas.clear();
            pruned.clear();

            let dim = self.dimension;
            result_coords.reserve(actual_m * dim);
            result_alphas.reserve(actual_m);

            QUERY_F32_SCRATCH.with(|cand_cell| {
                let mut cand_f32 = cand_cell.borrow_mut();
                while let Some(cand) = sorted_candidates.pop() {
                    // Gets closest (sorted vec is ascending, pop from end)
                    if result.len() >= actual_m {
                        break;
                    }

                    let cand_id = cand.id();
                    let cand_dist = cand.unbiased(Self::dist_bias());
                    let mut cand_alpha = 1.0f64;
                    self.load_node_coords_f32(
                        &storage_view,
                        cand_id,
                        &mut cand_f32,
                        &mut cand_alpha,
                    );

                    let mut is_good = true;

                    for (idx, _neighbor_id) in result.iter().enumerate() {
                        let neighbor_slice = &result_coords[idx * dim..(idx + 1) * dim];
                        let neighbor_alpha = result_alphas[idx];

                        let dist_to_neighbor = Self::dist_f32_slices(
                            &cand_f32,
                            cand_alpha,
                            neighbor_slice,
                            neighbor_alpha,
                            Some(cand_dist),
                        );

                        if Self::rng_dominated(dist_to_neighbor, cand_dist, alpha) {
                            is_good = false;
                            break;
                        }
                    }

                    if is_good {
                        result.push(cand_id);
                        result_coords.extend_from_slice(&cand_f32);
                        result_alphas.push(cand_alpha);
                    } else if pruned.len() < actual_m {
                        pruned.push(cand_id);
                    }
                }
            });

            // HNSW keepPrunedConnections: in curved spaces (Poincaré / Lorentz) or when a node
            // has low connectivity, diversity pruning can starve degree in deep hyperbolic regions;
            // backfill up to a safe minimum while preserving RNG long-range diversity.
            let min_keep = if M::name() == "poincare" || M::name() == "lorentz" {
                (actual_m / 4).max(2).min(actual_m)
            } else {
                2.min(actual_m)
            };
            if !self.density_pruning && result.len() < min_keep {
                for &id in &*pruned {
                    if result.len() >= min_keep {
                        break;
                    }
                    result.push(id);
                }
            }
        });
        result
    }

    pub(crate) fn add_link(&self, src: NodeId, dst: NodeId, level: usize) -> usize {
        let mut changed = false;
        let mut snapshot = layer0::Links::new();
        let len = self.links_update(src, level, |links| {
            if !links.contains(&dst) {
                links.push(dst);
                changed = true;
                if level == 0 {
                    snapshot.clone_from(links);
                }
            }
        });
        if changed && level == 0 {
            self.sync_flat_neighbors(src, &snapshot);
        }
        len
    }

    pub(crate) fn prune_connections(&self, node_id: NodeId, level: usize, max_links: usize) {
        let _ = self.relink(node_id, level, max_links, &[], None, Self::rng_alpha());
    }

    /// Re-selects `node_id`'s neighbors on `level` with the RNG heuristic from its current
    /// links ∪ `extra`, skipping ids in `exclude` (e.g. deleted nodes). Links added
    /// concurrently while distances were computed are preserved.
    pub(crate) fn relink(
        &self,
        node_id: NodeId,
        level: usize,
        max_links: usize,
        extra: &[NodeId],
        exclude: Option<&RoaringBitmap>,
        alpha: f64,
    ) -> Vec<NodeId> {
        // 1. Snapshot current links into stack SmallVec (no heap allocation)
        let mut current = layer0::Links::new();
        if !self.links_into(node_id, level, &mut current) {
            return Vec::new();
        }
        let excluded = |id: NodeId| id == node_id || exclude.is_some_and(|bm| bm.contains(id));
        let mut initial_links = layer0::Links::new();
        for &id in current.iter().chain(extra) {
            if !excluded(id) && !initial_links.contains(&id) {
                initial_links.push(id);
            }
        }

        let storage_view = self.storage.view();
        let storage_count = storage_view.count();

        let keepers = if self.can_dist_storage_pair() && (node_id as usize) < storage_count {
            let node_bytes = storage_view.get(node_id);
            let mut candidates = Vec::with_capacity(initial_links.len());
            for &n in &initial_links {
                let d = if (n as usize) < storage_count {
                    self.dist_storage_bytes_pair(node_bytes, storage_view.get(n), None)
                } else {
                    f64::MAX
                };
                candidates.push(Candidate::biased(n, d, Self::dist_bias()));
            }
            let heap = BinaryHeap::from(candidates);
            let dummy = HyperVector {
                coords: Vec::new(),
                alpha: 1.0,
            };
            self.select_neighbors(&dummy, heap, max_links, alpha)
        } else {
            // 2. Heavy work: calculate distances (NO LOCKS HELD), with precomputed f32 query slice & PQ LUT
            let node_vec = self.get_vector(node_id);
            let needs_f32 = self.needs_query_f32();
            let q_f32_buf: Option<SmallVec<[f32; 128]>> = if needs_f32 {
                Some(node_vec.coords.iter().map(|&x| x as f32).collect())
            } else {
                None
            };
            let q_f32_ref = q_f32_buf.as_deref();

            let pq_lut_buf = self.prepare_query(&node_vec, q_f32_ref);
            let pq_lut_ref = pq_lut_buf.as_ref();

            let mut candidates = Vec::with_capacity(initial_links.len());
            for &n in &initial_links {
                let d = if (n as usize) < storage_count {
                    self.dist_bytes_opt(
                        storage_view.get(n),
                        &node_vec,
                        q_f32_ref,
                        pq_lut_ref,
                        None,
                        None,
                    )
                } else {
                    f64::MAX
                };
                candidates.push(Candidate::biased(n, d, Self::dist_bias()));
            }

            // Select best from snapshot
            let heap = BinaryHeap::from(candidates);
            self.select_neighbors(&node_vec, heap, max_links, alpha)
        };

        // 3. Update links in-place (preserving any concurrently added links)
        let mut snapshot = layer0::Links::new();
        self.links_update(node_id, level, |current_links| {
            let mut merged = layer0::Links::from_slice(&keepers);
            for &id in current_links.iter() {
                if !current.contains(&id) && !excluded(id) && !merged.contains(&id) {
                    merged.push(id);
                }
            }
            *current_links = merged;
            if level == 0 {
                snapshot.clone_from(current_links);
            }
        });
        if level == 0 {
            self.sync_flat_neighbors(node_id, &snapshot);
        }
        keepers
    }
}
