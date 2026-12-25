//! Adding points to the graph, deleting them and repairing around the gaps.

use crate::links::Node;
use crate::scratch::{QUERY_F64_SCRATCH, VISITED_SCRATCH};
use crate::{layer0, HnswIndex, NodeId, MAX_LAYERS};
use hyperspace_core::vector::HyperVector;
use hyperspace_core::{Metric, QuantizationMode};
use parking_lot::Mutex;
use rand::Rng;
use rayon::prelude::*;
use smallvec::SmallVec;
use std::sync::atomic::{AtomicUsize, Ordering};

impl<M: Metric> HnswIndex<M> {
    // Support Soft Delete and reclaim metadata memory immediately
    pub fn delete(&self, id: NodeId) {
        self.deletes_since_repair.fetch_add(1, Ordering::Relaxed);
        {
            let mut del = self.metadata.deleted.write();
            del.insert(id);
            self.metadata.has_deletions.store(true, Ordering::Release);
        }
        self.remove_metadata_entries(id);
    }

    /// `true` when `id` was deleted.
    #[must_use]
    pub fn is_deleted(&self, id: NodeId) -> bool {
        self.metadata.has_deletions.load(Ordering::Acquire)
            && self.metadata.deleted.read().contains(id)
    }

    #[inline(always)]
    pub(crate) const fn pack_entry_state(max_layer: u32, entry_point: NodeId) -> u64 {
        ((max_layer as u64) << 32) | (entry_point as u64)
    }

    #[inline(always)]
    pub(crate) const fn unpack_entry_state(packed: u64) -> (u32, NodeId) {
        ((packed >> 32) as u32, packed as u32)
    }

    #[inline(always)]
    pub(crate) fn load_entry_state(&self) -> (u32, NodeId) {
        Self::unpack_entry_state(self.entry_state.load(Ordering::Acquire))
    }

    #[inline(always)]
    pub(crate) fn store_entry_state(&self, max_layer: u32, entry_point: NodeId) {
        self.entry_state.store(
            Self::pack_entry_state(max_layer, entry_point),
            Ordering::Release,
        );
    }

    #[inline]
    pub(crate) fn try_promote_entry_point(&self, new_level: u32, id: NodeId) {
        let mut cur = self.entry_state.load(Ordering::Acquire);
        loop {
            let (cur_max, _) = Self::unpack_entry_state(cur);
            if new_level <= cur_max {
                break;
            }
            let next = Self::pack_entry_state(new_level, id);
            match self.entry_state.compare_exchange_weak(
                cur,
                next,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => break,
                Err(observed) => cur = observed,
            }
        }
    }

    pub fn index_node(
        &self,
        id: NodeId,
        meta: std::collections::HashMap<String, String>,
    ) -> Result<(), String> {
        self.index_metadata(id, meta);
        self.link_node(id)
    }

    /// Links an already stored node into the graph (metadata is indexed separately, see
    /// [`Self::index_metadata`]).
    pub fn link_node(&self, id: NodeId) -> Result<(), String> {
        let q_vec = if self.mode == QuantizationMode::None && self.storage_f32 && !self.zonal {
            let mut coords = QUERY_F64_SCRATCH.with(|cell| std::mem::take(&mut *cell.borrow_mut()));
            coords.clear();
            let bytes = self.storage.get(id);
            let n = (bytes.len().saturating_sub(4) / 4).min(self.dimension);
            coords.reserve(n);
            for c in bytes[..n * 4].chunks_exact(4) {
                coords.push(f64::from(f32::from_le_bytes([c[0], c[1], c[2], c[3]])));
            }
            let alpha = if bytes.len() >= 4 {
                f64::from(f32::from_le_bytes(
                    bytes[bytes.len() - 4..].try_into().unwrap_or([0; 4]),
                ))
            } else {
                1.0
            };
            HyperVector { coords, alpha }
        } else {
            self.get_vector(id)
        };

        let (max_layer, entry_point) = self.load_entry_state();

        let new_level = self.nodes.get(id as usize).map_or(0, Node::level);

        // Determine safe start layer for search
        let start_layer = {
            let nodes_count = self.nodes.count();
            if nodes_count == 0 || (entry_point as usize) >= nodes_count {
                0usize
            } else {
                self.nodes.get(entry_point as usize).map_or(0, Node::level)
            }
        };

        let mut curr_obj = entry_point;
        // q_vec already loaded at start of function

        // Need to check if entry_point is valid before dist calc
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

        let storage_view = self.storage.view();
        let nodes_limit = self.nodes.count().min(storage_view.count());
        let mut curr_dist = if (entry_point as usize) < nodes_limit {
            self.dist_upper_bytes(
                storage_view.get(curr_obj),
                &q_vec,
                q_f32_ref,
                query_klein.as_ref(),
                query_klein_f32_ref,
                pq_lut_ref,
                None,
            )
        } else {
            f64::MAX
        };

        // 2. Phase 1: Zoom in (Greedy Search) from top to new_level
        // Ensure we don't start higher than what entry point supports
        let search_limit = std::cmp::min(max_layer as usize, start_layer);

        for level in (new_level + 1..=search_limit).rev() {
            let mut changed = true;
            while changed {
                changed = false;
                let Some(node) = self.nodes.get(curr_obj as usize) else {
                    break;
                };
                if node.level() < level {
                    break;
                }
                let neighbor_ids: SmallVec<[NodeId; 16]> =
                    node.upper[level - 1].read().iter().copied().collect();
                let mut best = None;
                for n in neighbor_ids {
                    if (n as usize) >= nodes_limit {
                        continue;
                    }
                    let d = self.dist_upper_bytes(
                        storage_view.get(n),
                        &q_vec,
                        q_f32_ref,
                        query_klein.as_ref(),
                        query_klein_f32_ref,
                        pq_lut_ref,
                        None,
                    );
                    if d < curr_dist {
                        curr_dist = d;
                        best = Some(n);
                        changed = true;
                    }
                }
                if let Some(n) = best {
                    curr_obj = n;
                }
            }
        }

        // 3. Phase 2: Insert links from new_level down to 0
        {
            let m_base = self.config.get_m();
            let ef_construction = self.config.get_ef_construction();

            for level in (0..=std::cmp::min(new_level, max_layer as usize)).rev() {
                // HNSW: Layer 0 should be 2x denser for better recall
                let m_max = if level == 0 { m_base * 2 } else { m_base };

                // a) Search candidates
                let (q_klein_opt, q_klein_f32_opt) = if level > 0 {
                    (query_klein.as_ref(), query_klein_f32_ref)
                } else {
                    (None, None)
                };
                let candidates_heap = self.search_layer_candidates(
                    curr_obj,
                    &q_vec,
                    q_f32_ref,
                    q_klein_opt,
                    q_klein_f32_opt,
                    pq_lut_ref,
                    level,
                    ef_construction,
                );

                // b) Select neighbors with heuristic (using layer-specific M)
                let selected_neighbors =
                    self.select_neighbors(&q_vec, candidates_heap, m_max, Self::rng_alpha());

                // c) Bidirectional connect
                self.links_set(id, level, &selected_neighbors);
                // Prune policy: with a cheap SIMD pair kernel, prune as soon as a list exceeds
                // its budget (standard HNSW; search never scans more than `m_max` links). Modes
                // that must decode / reconstruct vectors for the RNG heuristic (quantized codes)
                // keep a 25% slack: an O(m²) re-selection on every overflow would dominate build
                // time at large M (e.g. ternary with M = 64).
                let prune_threshold = if self.can_dist_storage_pair() {
                    m_max
                } else {
                    (m_max * 5 / 4).max(m_max + 2)
                };
                for &neighbor_id in &selected_neighbors {
                    let neighbor_layer_len = self.add_link(neighbor_id, id, level);

                    // d) Pruning
                    if neighbor_layer_len > prune_threshold {
                        self.prune_connections(neighbor_id, level, m_max);
                    }
                }

                if !selected_neighbors.is_empty() {
                    curr_obj = selected_neighbors[0];
                }
            }
        }

        if let Some(v) = query_f32_scratch.take() {
            VISITED_SCRATCH.with(|cell| cell.borrow_mut().query_f32 = v);
        }
        QUERY_F64_SCRATCH.with(|cell| *cell.borrow_mut() = q_vec.coords);

        // Update global entry point atomically if needed
        if (new_level as u32) > max_layer {
            self.try_promote_entry_point(new_level as u32, id);
        }

        Ok(())
    }

    /// Indexes a batch of pre-stored nodes using a short sequential warmup followed by
    /// parallel `link_node` execution and a fast Layer-0 connectivity repair pass.
    pub fn index_nodes_parallel(
        &self,
        items: Vec<(NodeId, std::collections::HashMap<String, String>)>,
    ) -> Result<(), String> {
        let mut ids = Vec::with_capacity(items.len());
        for (id, meta) in items {
            self.index_metadata(id, meta);
            ids.push(id);
        }
        self.link_nodes_parallel(&ids)
    }

    /// [`Self::index_nodes_parallel`] for nodes whose metadata is already indexed.
    pub fn link_nodes_parallel(&self, ids: &[NodeId]) -> Result<(), String> {
        if ids.is_empty() {
            return Ok(());
        }
        let (warmup, rest) = ids.split_at(64.min(ids.len()));
        for &id in warmup {
            self.link_node(id)?;
        }
        if !rest.is_empty() {
            let next = AtomicUsize::new(0);
            let threads = std::thread::available_parallelism().map_or(4, std::num::NonZero::get);
            let first_err: Mutex<Option<String>> = Mutex::new(None);
            std::thread::scope(|s| {
                for _ in 0..threads {
                    s.spawn(|| loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        if i >= rest.len() {
                            break;
                        }
                        if let Err(e) = self.link_node(rest[i]) {
                            let mut guard = first_err.lock();
                            if guard.is_none() {
                                *guard = Some(e);
                            }
                        }
                    });
                }
            });
            if let Some(err) = first_err.into_inner() {
                return Err(err);
            }
        }

        self.repair_disconnected_layer0(ids);
        Ok(())
    }

    /// Ensures every live node in `ids` is reachable on Layer 0 from `entry_point`.
    /// Bridges any isolated components created during parallel insertion.
    pub(crate) fn repair_disconnected_layer0(&self, ids: &[NodeId]) {
        let total_nodes = self.nodes.count();
        if total_nodes <= 1 || ids.is_empty() {
            return;
        }
        let (_, ep) = self.load_entry_state();
        if (ep as usize) >= total_nodes {
            return;
        }

        let deleted = self.metadata.deleted.read();
        let mut visited = vec![false; total_nodes];
        let mut queue = std::collections::VecDeque::new();
        let l0_view = self.layer0.view();
        let mut neighbors = layer0::Links::new();

        if !deleted.contains(ep) {
            visited[ep as usize] = true;
            queue.push_back(ep);
            while let Some(curr) = queue.pop_front() {
                l0_view.read_into(curr, &mut neighbors);
                for &nbr in &neighbors {
                    let idx = nbr as usize;
                    if idx < total_nodes && !visited[idx] && !deleted.contains(nbr) {
                        visited[idx] = true;
                        queue.push_back(nbr);
                    }
                }
            }
        }

        let mut seeds = Vec::new();
        for &id in ids {
            let idx = id as usize;
            if idx >= total_nodes || visited[idx] || deleted.contains(id) {
                continue;
            }
            seeds.push(id);
            visited[idx] = true;
            queue.push_back(id);
            while let Some(curr) = queue.pop_front() {
                l0_view.read_into(curr, &mut neighbors);
                for &nbr in &neighbors {
                    let nidx = nbr as usize;
                    if nidx < total_nodes && !visited[nidx] && !deleted.contains(nbr) {
                        visited[nidx] = true;
                        queue.push_back(nbr);
                    }
                }
            }
        }
        drop(deleted);

        if seeds.is_empty() {
            return;
        }

        let m_max = self.config.get_m() * 2;
        let prune_threshold = if self.can_dist_storage_pair() {
            m_max
        } else {
            (m_max * 5 / 4).max(m_max + 2)
        };
        let ef = self.config.get_ef_construction().clamp(16, 64);

        for seed_id in seeds {
            let q_vec = self.get_vector(seed_id);
            let q_f32: Option<Vec<f32>> = if self.needs_query_f32() {
                Some(q_vec.coords.iter().map(|&x| x as f32).collect())
            } else {
                None
            };
            let q_f32_ref = q_f32.as_deref();
            let pq_lut = self.prepare_query(&q_vec, q_f32_ref);
            let hits =
                self.search_layer0(ep, &q_vec, q_f32_ref, 4, ef, None, pq_lut.as_ref(), None);
            let mut connected = 0usize;
            for (target_id, _) in hits {
                if target_id == seed_id {
                    continue;
                }
                let len_a = self.add_link(seed_id, target_id, 0);
                let len_b = self.add_link(target_id, seed_id, 0);
                if len_a > prune_threshold {
                    self.prune_connections(seed_id, 0, m_max);
                }
                if len_b > prune_threshold {
                    self.prune_connections(target_id, 0, m_max);
                }
                connected += 1;
            }
            if connected == 0 && ep != seed_id {
                let len_a = self.add_link(seed_id, ep, 0);
                let len_b = self.add_link(ep, seed_id, 0);
                if len_a > prune_threshold {
                    self.prune_connections(seed_id, 0, m_max);
                }
                if len_b > prune_threshold {
                    self.prune_connections(ep, 0, m_max);
                }
            }
        }
    }

    // Wrapped insert for backward compatibility
    pub fn insert(
        &self,
        vector: &[f64],
        meta: std::collections::HashMap<String, String>,
    ) -> Result<u32, String> {
        let new_id = self.insert_to_storage(vector)?;
        self.index_node(new_id, meta)?;
        Ok(new_id)
    }

    /// Task 7.2: DiskANN / Vamana Graph Pruning
    /// `true` once enough deletes accumulated that tombstones start hurting recall/latency
    /// (`max(256, 5% of nodes)`, override with `HS_REPAIR_DELETE_THRESHOLD`).
    pub fn needs_repair(&self) -> bool {
        static T: std::sync::OnceLock<Option<usize>> = std::sync::OnceLock::new();
        let fixed = *T.get_or_init(|| {
            std::env::var("HS_REPAIR_DELETE_THRESHOLD")
                .ok()
                .and_then(|v| v.parse::<usize>().ok())
        });
        let threshold = fixed.unwrap_or_else(|| (self.nodes.count() / 20).max(256));
        self.deletes_since_repair.load(Ordering::Relaxed) >= threshold
            && !self.repair_running.load(Ordering::Relaxed)
    }

    /// FreshDiskANN-style graph consolidation after deletes.
    ///
    /// Every live node that links to a deleted node gets its list re-selected (RNG heuristic)
    /// from its live neighbors ∪ the live neighbors of its deleted neighbors, so the graph
    /// stays navigable without traversing tombstones. Also moves a deleted entry point to a
    /// live node on the top layer. Runs in parallel; safe alongside searches and inserts.
    /// Returns the number of repaired adjacency lists.
    pub fn repair_deleted(&self) -> usize {
        if self
            .repair_running
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Relaxed)
            .is_err()
        {
            return 0;
        }
        let pending = self.deletes_since_repair.load(Ordering::Relaxed);
        let deleted = self.metadata.deleted.read().clone();
        let mut repaired = 0usize;
        if !deleted.is_empty() {
            let m_base = self.config.get_m();
            let n = self.nodes.count() as u32;
            // FreshDiskANN consolidation keeps longer edges (α ≈ 1.2) to bridge the holes.
            let repair_alpha = Self::rng_alpha().max(1.2);
            repaired = (0..n)
                .into_par_iter()
                .filter(|id| !deleted.contains(*id))
                .map(|id| {
                    let Some(node) = self.nodes.get(id as usize) else {
                        return 0usize;
                    };
                    let mut links = layer0::Links::new();
                    let mut hop = layer0::Links::new();
                    let mut extra: SmallVec<[NodeId; 64]> = SmallVec::new();
                    let mut fixed = 0usize;
                    for level in 0..=node.level() {
                        if !self.links_into(id, level, &mut links)
                            || !links.iter().any(|x| deleted.contains(*x))
                        {
                            continue;
                        }
                        extra.clear();
                        for &dead in links.iter().filter(|x| deleted.contains(**x)) {
                            if self.links_into(dead, level, &mut hop) {
                                extra.extend(
                                    hop.iter()
                                        .copied()
                                        .filter(|h| *h != id && !deleted.contains(*h)),
                                );
                            }
                        }
                        let m_max = if level == 0 { m_base * 2 } else { m_base };
                        let kept =
                            self.relink(id, level, m_max, &extra, Some(&deleted), repair_alpha);
                        // Restore in-edges lost with the deleted bridges (as on insert).
                        for nb in kept {
                            if self.add_link(nb, id, level) > m_max {
                                self.relink(nb, level, m_max, &[], Some(&deleted), repair_alpha);
                            }
                        }
                        fixed += 1;
                    }
                    fixed
                })
                .sum();

            // Move a deleted entry point to a live node on the highest populated level.
            let (_, ep) = self.load_entry_state();
            if deleted.contains(ep) {
                let best = (0..n)
                    .filter(|id| !deleted.contains(*id))
                    .filter_map(|id| self.nodes.get(id as usize).map(|nd| (id, nd.level())))
                    .max_by_key(|&(_, lvl)| lvl);
                if let Some((id, lvl)) = best {
                    self.store_entry_state(lvl as u32, id);
                }
            }
        }
        self.deletes_since_repair
            .fetch_sub(pending, Ordering::Relaxed);
        self.repair_running.store(false, Ordering::Release);
        repaired
    }

    pub fn count_deleted(&self) -> usize {
        self.metadata.deleted.read().len() as usize
    }

    #[allow(clippy::unused_self)]
    /// Standard HNSW level assignment: promote with probability `1/M`
    /// (`mL = 1/ln M`). The former fixed `0.5` put ~8× more nodes on upper layers
    /// for `M = 16`, inflating memory and insertion work without improving recall.
    pub(crate) fn random_level(&self) -> usize {
        let m = self.config.get_m().max(2) as f64;
        let p = 1.0 / m;
        let mut rng = rand::thread_rng();
        let mut level = 0;
        while rng.gen::<f64>() < p && level < MAX_LAYERS - 1 {
            level += 1;
        }
        level
    }
}
