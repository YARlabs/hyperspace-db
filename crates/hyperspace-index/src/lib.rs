#![allow(unused_features)]
#![warn(clippy::pedantic)]
#![allow(clippy::missing_errors_doc)]
#![allow(clippy::module_name_repetitions)]
#![allow(clippy::must_use_candidate)]
#![allow(clippy::missing_panics_doc)]
#![allow(clippy::cast_precision_loss)]
#![allow(clippy::doc_markdown)]
#![allow(clippy::too_many_lines)]
#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::needless_range_loop)]
#![allow(clippy::inline_always)]
#![allow(clippy::cast_lossless)]
#![allow(clippy::ref_as_ptr)]
#![allow(unknown_lints)]
#![allow(clippy::chunks_exact_to_as_chunks)]
#![allow(clippy::assert_is_empty)]
#![allow(clippy::needless_bool)]

mod distance;
pub mod flat_layer0;
mod insert;
pub mod interner;
mod layer0;
mod lexical;
mod links;
mod metadata;
mod quantizer;
mod scan;
mod scratch;
mod search;
mod snapshot;
pub mod spatial_aabb;
pub mod stopwords;
pub mod tokenizer;
mod traverse;
mod tuning;
mod vectors;

pub use distance::{set_bit_lut_kernels, set_sq8_int_kernel, set_sq8_scaled_codes, QueryPrep};
pub use flat_layer0::FlatLayer0Segment;
pub use interner::{InternedMetaEntry, KeyInterner};
pub use metadata::{ordered_f64_key, MetadataIndex};
pub use scan::{parallel_parts, set_flat_scan_limit};
pub use snapshot::{KeyedBitmaps, SnapshotData, SnapshotMetadata, SnapshotNode};

use crate::distance::SQ8_SCALED_CODES;
use crate::links::Node;
use hyperspace_core::QuantizationMode;
use hyperspace_core::{GlobalConfig, Metric};
use hyperspace_store::VectorStore;
use parking_lot::{Mutex, RwLock};
use std::marker::PhantomData;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;

/// Node Identifier (index in VectorStore)
pub type NodeId = u32;

const MAX_LAYERS: usize = 16;

#[derive(Debug)]
#[allow(clippy::struct_excessive_bools)]
pub struct HnswIndex<M: Metric> {
    // Topology storage. Lock-free concurrent Vec: index == NodeId.
    // Node structs (with their inner per-layer RwLocks) are created in
    // insert_to_storage() where IDs are sequential, then graph links are
    // wired in index_node(). Reads are lock-free O(1).
    nodes: boxcar::Vec<Node>,

    // Contiguous seqlocked layer-0 adjacency (index == NodeId).
    layer0: layer0::Layer0Arena,

    // Guard for sequential pushes in both VectorStore and boxcar
    append_lock: Mutex<()>,

    // Metadata storage
    pub metadata: MetadataIndex,

    // Packed (max_layer: u32 << 32) | (entry_point: u32) for atomic updates.
    entry_state: AtomicU64,

    // Reference to data (raw vectors)
    storage: Arc<VectorStore>,

    // Quantization
    pub mode: QuantizationMode,
    // If true and mode=None, vectors are stored as f32 in mmap.
    storage_f32: bool,

    // Runtime configuration
    pub config: Arc<GlobalConfig>,
    has_nonempty_metadata: AtomicBool,

    // Fast multi-geometric routing (Klein Euclidean chords on upper layers)
    pub fast_routing: bool,
    pub dimension: usize,

    // Task 6.4: Density-based HNSW graph pruning in syntactic voids
    pub density_pruning: bool,

    // Task 6.3: Zonal storage to compress items and bypass mmap
    pub zonal: bool,
    pub zonal_storage: dashmap::DashMap<NodeId, hyperspace_core::vector::ZonalVector>,
    pub node_counter: AtomicU32,
    pub spatial_index: Arc<spatial_aabb::SpatialAabbIndex>,
    // Trained quantizers. Swappable so online auto-calibration can replace a default
    // codebook while the index keeps serving reads (see `calibrate_online`).
    pub pq: arc_swap::ArcSwapOption<hyperspace_core::pq::ProductQuantizer>,
    pub rabitq: arc_swap::ArcSwapOption<hyperspace_core::rabitq::RaBitQ>,
    pub pq4: arc_swap::ArcSwapOption<hyperspace_core::pq4::Pq4Quantizer>,
    /// `true` once a trained mode's quantizer was fitted to data (always `true` for
    /// modes without training).
    calibrated: AtomicBool,
    /// Vectors stored when the quantizer was last fitted online (0 = never / unknown).
    calibrated_at: AtomicUsize,
    /// Beam width found by [`Self::tune_ef_search`] (0 = not tuned) and the live node count
    /// it was measured at.
    tuned_ef: AtomicUsize,
    tuned_at: AtomicUsize,
    /// Every `QUERY_SAMPLE_EVERY`-th unfiltered search query (last `QUERY_SAMPLES`), used by
    /// [`Self::tune_ef_search`] once enough are collected.
    query_samples: Mutex<std::collections::VecDeque<Vec<f64>>>,
    queries_seen: AtomicUsize,
    /// `queries_seen` at the last tuning that used real queries (`usize::MAX` = none yet).
    tuned_queries_seen: AtomicUsize,
    /// Milliseconds since process start at the last tuning (rate limit for re-measuring on
    /// new queries; growth-triggered re-measurements ignore it).
    tuned_at_ms: AtomicU64,
    /// Held shared while a vector is encoded and appended / updated, exclusively while
    /// the quantizer is swapped, so no code is written with a stale codebook after the
    /// swap without being re-encoded.
    calibration_gate: RwLock<()>,
    /// ScalarI8 codes carry a per-vector scale in `alpha` (see [`SQ8_SCALED_MARKER`]).
    sq8_scaled: bool,
    pub flat_l0: arc_swap::ArcSwapOption<FlatLayer0Segment>,
    /// Deletes recorded since the last graph repair (see [`HnswIndex::repair_deleted`]).
    deletes_since_repair: AtomicUsize,
    repair_running: AtomicBool,

    _marker: PhantomData<M>,
}

impl<M: Metric> HnswIndex<M> {
    /// Freezes Layer-0 into a cache-aligned, continuous strided FlatLayer0Segment.
    /// This eliminates pointer chasing and heap allocations for Layer-0 lookups.
    pub fn freeze_flat_layer0(&self) -> Arc<FlatLayer0Segment> {
        let node_count = self.nodes.count();
        let max_m = self.config.get_m() * 2;
        let vector_len = if node_count > 0 {
            self.storage.get(0).len()
        } else {
            0
        };
        let mut segment = FlatLayer0Segment::new(node_count, max_m, vector_len);
        let l0 = self.layer0.view();
        let mut neighbors = layer0::Links::new();
        for id in 0..node_count as u32 {
            l0.read_into(id, &mut neighbors);
            segment.set_node(id, &neighbors, self.storage.get(id));
        }
        let seg_arc = Arc::new(segment);
        self.flat_l0.store(Some(seg_arc.clone()));
        seg_arc
    }

    /// Sets an already prepared FlatLayer0Segment into this index.
    pub fn set_flat_layer0(&self, segment: Arc<FlatLayer0Segment>) {
        self.flat_l0.store(Some(segment));
    }

    /// Checks if a FlatLayer0Segment is currently active.
    #[must_use]
    pub fn has_flat_layer0(&self) -> bool {
        self.flat_l0.load().is_some()
    }

    /// Freezes Layer-0 into a cache-aligned, continuous strided FlatLayer0Segment if not
    /// already active (explicit request: unlike the automatic freeze on snapshot / load it
    /// ignores the small-index skip).
    pub fn ensure_flat_layer0(&self) {
        if self.flat_l0.load().is_none() && self.nodes.count() > 0 {
            self.freeze_flat_layer0();
        }
    }

    /// The frozen segment copies every vector next to its adjacency. Indexes small enough
    /// for an exact flat scan at the configured beam never walk it, so they skip the copy.
    #[cfg(feature = "persistence")]
    fn flat_segment_worthwhile(&self) -> bool {
        let n = self.nodes.count();
        n > 0
            && n > self.flat_scan_limit(&hyperspace_core::SearchParams {
                top_k: 10,
                ..Default::default()
            })
    }

    /// Mirrors a layer-0 neighbor update into the frozen segment. A memory-mapped segment
    /// (loaded from `flat_l0.bin`) is read-only: drop it instead of serving stale links.
    fn sync_flat_neighbors(&self, id: NodeId, links: &[NodeId]) {
        if let Some(ref flat) = *self.flat_l0.load() {
            if !flat.update_neighbors_in_place(id, links) && (id as usize) < flat.node_count() {
                self.flat_l0.store(None);
            }
        }
    }

    pub fn get_storage(&self) -> Arc<VectorStore> {
        self.storage.clone()
    }
}

impl<M: Metric> HnswIndex<M> {
    pub fn new(
        storage: Arc<VectorStore>,
        mode: QuantizationMode,
        config: Arc<GlobalConfig>,
        dimension: usize,
    ) -> Self {
        Self::new_with_storage_precision(storage, mode, config, false, dimension)
    }

    pub fn new_with_storage_precision(
        storage: Arc<VectorStore>,
        mode: QuantizationMode,
        config: Arc<GlobalConfig>,
        storage_f32: bool,
        dimension: usize,
    ) -> Self {
        let fast_routing = std::env::var("HS_FAST_ROUTING")
            .is_ok_and(|v| v.to_lowercase() == "true")
            && matches!(M::name(), "poincare" | "lorentz" | "hybrid")
            && matches!(mode, QuantizationMode::None);

        let density_pruning =
            std::env::var("HS_DENSITY_PRUNING").is_ok_and(|v| v.to_lowercase() == "true");
        let zonal =
            std::env::var("HS_ZONAL_QUANTIZATION").is_ok_and(|v| v.to_lowercase() == "true");

        let pq = match mode {
            QuantizationMode::ProductQuantization => {
                let num_sub = hyperspace_core::pq::default_num_subvectors(dimension);
                Some(Arc::new(hyperspace_core::pq::ProductQuantizer::new(
                    dimension, num_sub, false,
                )))
            }
            QuantizationMode::OPQ => {
                let num_sub = hyperspace_core::pq::default_num_subvectors(dimension);
                Some(Arc::new(hyperspace_core::pq::ProductQuantizer::new(
                    dimension, num_sub, true,
                )))
            }
            _ => None,
        };

        let layer0 = layer0::Layer0Arena::new(Self::layer0_capacity(&config, 0));
        let (rabitq, pq4) = Self::code_quantizers(mode, Self::code_dim(mode, dimension), None);
        Self {
            nodes: boxcar::Vec::new(),
            layer0,
            dimension,
            append_lock: Mutex::new(()),
            metadata: MetadataIndex::default(),
            entry_state: AtomicU64::new(0),
            storage,
            mode,
            storage_f32,
            config,
            has_nonempty_metadata: AtomicBool::new(false),
            fast_routing,
            density_pruning,
            zonal,
            zonal_storage: dashmap::DashMap::new(),
            node_counter: AtomicU32::new(0),
            spatial_index: Arc::new(spatial_aabb::SpatialAabbIndex::new(dimension)),
            pq: arc_swap::ArcSwapOption::from(pq),
            flat_l0: arc_swap::ArcSwapOption::empty(),
            deletes_since_repair: AtomicUsize::new(0),
            rabitq: arc_swap::ArcSwapOption::from(rabitq),
            pq4: arc_swap::ArcSwapOption::from(pq4),
            calibrated: AtomicBool::new(!mode.needs_training()),
            calibration_gate: RwLock::new(()),
            calibrated_at: AtomicUsize::new(0),
            tuned_ef: AtomicUsize::new(0),
            tuned_at: AtomicUsize::new(0),
            query_samples: Mutex::new(std::collections::VecDeque::new()),
            queries_seen: AtomicUsize::new(0),
            tuned_queries_seen: AtomicUsize::new(usize::MAX),
            tuned_at_ms: AtomicU64::new(0),
            sq8_scaled: Self::sq8_scaled_supported(mode)
                && SQ8_SCALED_CODES.load(Ordering::Relaxed),
            repair_running: AtomicBool::new(false),
            _marker: PhantomData,
        }
    }

    #[inline]
    pub fn count(&self) -> usize {
        self.storage.count()
    }

    pub fn count_nodes(&self) -> usize {
        if self.zonal {
            self.node_counter.load(Ordering::Relaxed) as usize
        } else {
            self.storage.count()
        }
    }

    pub fn storage_stats(&self) -> (usize, usize) {
        (
            self.storage.segment_count(),
            self.storage.total_size_bytes(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scratch::{Candidate, MaxCandidate, VisitedScratch};
    use std::collections::BinaryHeap;

    #[test]
    fn test_visited_scratch_epoch_lifecycle_and_wraparound() {
        let mut scratch = VisitedScratch::default();
        let nodes = 1000;

        // Query 1
        scratch.prepare(nodes);
        assert_eq!(scratch.epoch, 1);
        assert!(scratch.mark_visited(10));
        assert!(scratch.mark_visited(42));
        assert!(!scratch.mark_visited(10));
        assert!(!scratch.mark_visited(42));
        assert!(scratch.mark_visited(999));

        // Query 2 (no wrap, different epoch)
        scratch.prepare(nodes);
        assert_eq!(scratch.epoch, 2);
        assert!(scratch.mark_visited(10)); // unvisited in new epoch!
        assert!(!scratch.mark_visited(10));

        // Simulate reaching near-overflow
        scratch.epoch = u16::MAX - 1;
        scratch.prepare(nodes);
        assert_eq!(scratch.epoch, u16::MAX);
        assert!(scratch.mark_visited(50));
        assert!(!scratch.mark_visited(50));

        // Wrap around to 0 -> resets to 1
        scratch.prepare(nodes);
        assert_eq!(scratch.epoch, 1);
        assert!(scratch.mark_visited(50));
        assert!(!scratch.mark_visited(50));
        assert!(scratch.mark_visited(100));
    }

    #[test]
    fn test_packed_candidate_and_live_flat_l0() {
        assert_eq!(std::mem::size_of::<Candidate>(), 8);
        assert_eq!(std::mem::size_of::<MaxCandidate>(), 8);

        let mut min_heap = BinaryHeap::new();
        min_heap.push(Candidate::new(10, 2.5));
        min_heap.push(Candidate::new(3, 0.5));
        min_heap.push(Candidate::new(7, 1.25));
        assert_eq!(min_heap.pop().unwrap().id(), 3);
        assert_eq!(min_heap.pop().unwrap().id(), 7);
        assert_eq!(min_heap.pop().unwrap().id(), 10);

        let mut seg = FlatLayer0Segment::new(4, 8, 16);
        seg.set_node(1, &[0, 2], &[1u8; 16]);
        assert_eq!(seg.get_neighbors(1), &[0, 2]);
        assert!(seg.update_neighbors_in_place(1, &[0, 2, 3]));
        assert_eq!(seg.get_neighbors(1), &[0, 2, 3]);
    }
}
