//! Saving and loading an index.

#[cfg(feature = "persistence")]
use crate::flat_layer0::FlatLayer0Segment;
use crate::interner::{InternedMetaEntry, KeyInterner};
use crate::links::Node;
use crate::metadata::MetadataIndex;
use crate::{spatial_aabb, HnswIndex, NodeId};
use dashmap::DashMap;
use hyperspace_core::{GlobalConfig, Metric, QuantizationMode};
use hyperspace_store::VectorStore;
use parking_lot::{Mutex, RwLock};
#[cfg(feature = "persistence")]
use rayon::prelude::*;
#[cfg(feature = "persistence")]
use rkyv::ser::Serializer;
use rkyv::{Archive, Deserialize, Serialize};
use roaring::RoaringBitmap;
use smallvec::SmallVec;
#[cfg(feature = "persistence")]
use std::fs::File;
#[cfg(feature = "persistence")]
use std::io::Write;
use std::marker::PhantomData;
#[cfg(feature = "persistence")]
use std::sync::atomic::Ordering;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize};
use std::sync::Arc;

#[cfg(not(target_arch = "wasm32"))]
#[cfg(feature = "persistence")]
pub(crate) static TMP_SNAP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Archive, Deserialize, Serialize)]
#[archive(check_bytes)]
pub struct SnapshotData {
    pub max_layer: u32,
    pub entry_point: u32,
    pub nodes: Vec<SnapshotNode>,
    pub metadata: SnapshotMetadata,
}

#[derive(Archive, Deserialize, Serialize)]
#[archive(check_bytes)]
pub struct SnapshotNode {
    pub id: u32,
    pub layers: Vec<Vec<u32>>,
}

pub type KeyedBitmaps = Vec<(i64, Vec<u8>)>;

#[derive(Archive, Deserialize, Serialize)]
#[archive(check_bytes)]
pub struct SnapshotMetadata {
    // Key -> Serialized RoaringBitmap
    pub inverted: Vec<(String, Vec<u8>)>,
    // Key -> [(Value, Serialized RoaringBitmap)]
    pub numeric: Vec<(String, KeyedBitmaps)>,
    // Serialized RoaringBitmap for deleted items
    pub deleted: Vec<u8>,
    // Mapping ID -> Metadata Map
    pub forward: Vec<(u32, Vec<(String, String)>)>,
}

/// Side files persisting code-quantizer state next to `index.snap`.
pub(crate) const RABITQ_FILE: &str = "rabitq_centroid.bin";

pub(crate) const PQ4_FILE: &str = "pq4_codebook.bin";

/// Written next to the snapshot once a trained quantizer has been fitted to data.
#[cfg(feature = "persistence")]
pub(crate) const CALIBRATED_MARKER: &str = "quantizer.calibrated";

/// Written next to the snapshot of a ScalarI8 L2 / cosine index whose codes use a
/// per-vector scale (`alpha = max |x|`); indexes without it keep the legacy `x · 127` codes.
#[cfg(feature = "persistence")]
pub(crate) const SQ8_SCALED_MARKER: &str = "sq8.scaled";

impl<M: Metric> HnswIndex<M> {
    #[cfg(feature = "persistence")]
    pub fn save_snapshot(&self, path: &std::path::Path) -> Result<(), String> {
        let (max_layer, entry_point) = self.load_entry_state();

        let nodes_count = self.nodes.count();
        let mut snapshot_nodes = Vec::with_capacity(nodes_count);

        for (_, node) in &self.nodes {
            snapshot_nodes.push(SnapshotNode {
                id: node.id,
                layers: self.snapshot_layers(node),
            });
        }

        let mut inverted_vec = Vec::new();
        for item in &self.metadata.inverted {
            let mut buf = Vec::new();
            item.value()
                .serialize_into(&mut buf)
                .map_err(|e| e.to_string())?;
            inverted_vec.push((item.key().clone(), buf));
        }

        // The numeric range index is derived data: it is rebuilt from `forward` on load
        // (order-preserving f64 keys), so the legacy i64 section is written empty.
        let numeric_vec: Vec<(String, KeyedBitmaps)> = Vec::new();

        let mut deleted_buf = Vec::new();
        self.metadata
            .deleted
            .read()
            .serialize_into(&mut deleted_buf)
            .map_err(|e| e.to_string())?;

        let mut forward_vec = Vec::new();
        for item in &self.metadata.forward {
            let mut map_vec = Vec::with_capacity(item.value().len());
            for (kid, v) in item.value() {
                if let Some(k) = self.metadata.key_interner.resolve(*kid) {
                    map_vec.push((k.to_string(), v.clone()));
                }
            }
            forward_vec.push((*item.key(), map_vec));
        }

        // The frozen layer-0 file is derived from the snapshot and mapped while in use:
        // unlink it first, so a crash never pairs it with a different snapshot and the
        // rewrite below never truncates a live mapping.
        if let Some(parent) = path.parent() {
            let _ = std::fs::remove_file(parent.join("flat_l0.bin"));
        }

        let data = SnapshotData {
            max_layer,
            entry_point,
            nodes: snapshot_nodes,
            metadata: SnapshotMetadata {
                inverted: inverted_vec,
                numeric: numeric_vec,
                deleted: deleted_buf,
                forward: forward_vec,
            },
        };

        // Serialize
        let mut serializer = rkyv::ser::serializers::AllocSerializer::<256>::default();
        serializer.serialize_value(&data).map_err(
            |e: rkyv::ser::serializers::CompositeSerializerError<_, _, _>| e.to_string(),
        )?;
        drop(data);
        let bytes = serializer.into_serializer().into_inner();

        if let Some(parent) = path.parent() {
            if !parent.exists() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
        }

        let count = TMP_SNAP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let tmp_path = path.with_extension(format!("snap.tmp.{}.{}", std::process::id(), count));
        {
            let mut file = File::create(&tmp_path).map_err(|e| e.to_string())?;
            file.write_all(&bytes).map_err(|e| e.to_string())?;
            file.sync_all().map_err(|e| e.to_string())?;
        }
        drop(bytes);
        std::fs::rename(&tmp_path, path).map_err(|e| {
            let _ = std::fs::remove_file(&tmp_path);
            e.to_string()
        })?;
        if let Some(parent) = path.parent() {
            if let Ok(dir) = std::fs::File::open(parent) {
                let _ = dir.sync_all();
            }
        }

        if let Some(parent) = path.parent() {
            if self.flat_l0.load().is_none() && self.flat_segment_worthwhile() {
                self.freeze_flat_layer0();
            }
            let flat_guard = self.flat_l0.load();
            if let Some(ref seg) = *flat_guard {
                let flat_path = parent.join("flat_l0.bin");
                let _ = seg.save_to_file(&flat_path);
            }
        }

        if let Some(ref pq) = *self.pq.load() {
            if let Some(parent) = path.parent() {
                let codebook_path = parent.join("pq_codebook.bin");
                let _ = pq.save_to_file(&codebook_path);
            }
        }
        if let Some(parent) = path.parent() {
            if let Some(ref rq) = *self.rabitq.load() {
                let _ = rq.save_to_file(&parent.join(RABITQ_FILE));
            }
            if let Some(ref pq4) = *self.pq4.load() {
                let _ = pq4.save_to_file(&parent.join(PQ4_FILE));
            }
            if self.mode.needs_training() && self.is_calibrated() {
                let _ = std::fs::write(parent.join(CALIBRATED_MARKER), b"1");
            }
            if self.sq8_scaled {
                let _ = std::fs::write(parent.join(SQ8_SCALED_MARKER), b"1");
            }
        }

        Ok(())
    }

    #[cfg(feature = "persistence")]
    pub fn load_snapshot(
        path: &std::path::Path,
        storage: Arc<VectorStore>,
        mode: QuantizationMode,
        config: Arc<GlobalConfig>,
        dimension: usize,
    ) -> Result<Self, String> {
        Self::load_snapshot_with_storage_precision(path, storage, mode, config, false, dimension)
    }

    #[cfg(feature = "persistence")]
    pub fn load_snapshot_with_storage_precision(
        path: &std::path::Path,
        storage: Arc<VectorStore>,
        mode: QuantizationMode,
        config: Arc<GlobalConfig>,
        storage_f32: bool,
        dimension: usize,
    ) -> Result<Self, String> {
        use std::time::Instant;
        let start = Instant::now();

        tracing::info!("📂 Loading snapshot: {}", path.display());

        if let Some(parent) = path.parent() {
            if let Ok(entries) = std::fs::read_dir(parent) {
                for entry in entries.flatten() {
                    let ep = entry.path();
                    if let Some(name) = ep.file_name().and_then(|n| n.to_str()) {
                        if name.contains(".tmp.") {
                            let _ = std::fs::remove_file(ep);
                        }
                    }
                }
            }
        }

        // Memory-map the snapshot file for zero-copy access.
        let file = File::open(path).map_err(|e| format!("Failed to open snapshot: {e}"))?;
        let file_size = file.metadata().map_err(|e| e.to_string())?.len();
        tracing::info!("   File size: {:.2} MB", file_size as f64 / 1024.0 / 1024.0);

        let mmap = unsafe {
            memmap2::MmapOptions::new()
                .map(&file)
                .map_err(|e| format!("Failed to mmap snapshot: {e}"))?
        };
        let mmap_time = start.elapsed();
        tracing::info!("   ✓ Memory-mapped in {:.3}s", mmap_time.as_secs_f64());

        // 2. Validate archived data
        let archived = rkyv::check_archived_root::<SnapshotData>(&mmap)
            .map_err(|e| format!("Snapshot corruption: {e}"))?;
        let validate_time = start.elapsed();
        tracing::info!("   ✓ Validated in {:.3}s", validate_time.as_secs_f64());

        // 3. Deserialize
        let deserialized: SnapshotData = archived.deserialize(&mut rkyv::Infallible).unwrap();
        let deserialize_time = start.elapsed();
        tracing::info!(
            "   ✓ Deserialized in {:.3}s",
            deserialize_time.as_secs_f64()
        );

        // 4. Reconstruct Graph with progress
        let total_nodes = deserialized.nodes.len();
        let nodes_bc: boxcar::Vec<Node> = boxcar::Vec::with_capacity(total_nodes);
        let mut layer0_lists: Vec<Vec<NodeId>> = Vec::with_capacity(total_nodes);

        tracing::info!("   ⏳ Reconstructing HNSW graph: {total_nodes} nodes...");

        let progress_interval = if total_nodes > 100_000 {
            50_000
        } else {
            10_000
        };

        for (i, s_node) in deserialized.nodes.into_iter().enumerate() {
            // Progress reporting
            if i > 0 && i % progress_interval == 0 {
                let elapsed = start.elapsed().as_secs_f64();
                let progress_pct = (i as f64 / total_nodes as f64) * 100.0;
                let nodes_per_sec = i as f64 / elapsed;
                let eta = (total_nodes - i) as f64 / nodes_per_sec;
                tracing::info!(
                    "      Progress: {i}/{total_nodes} ({progress_pct:.1}%) | {nodes_per_sec:.0} nodes/s | ETA: {eta:.1}s"
                );
            }

            // Reconstruct node; boxcar push order == s_node.id (sequential snapshot)
            let mut s_layers = s_node.layers.into_iter();
            layer0_lists.push(s_layers.next().unwrap_or_default());
            nodes_bc.push(Node {
                id: s_node.id,
                upper: s_layers
                    .map(|l| RwLock::new(SmallVec::from_vec(l)))
                    .collect(),
            });
        }
        let layer0 = Self::build_layer0(&config, layer0_lists);

        // Sync storage count
        storage.set_count(nodes_bc.count());

        let total_time = start.elapsed();
        tracing::info!(
            "   ✅ Loaded {} nodes in {:.3}s ({:.0} nodes/s)",
            total_nodes,
            total_time.as_secs_f64(),
            total_nodes as f64 / total_time.as_secs_f64()
        );

        tracing::info!("   📦 Restoring Metadata Index...");

        let inverted = DashMap::new();
        let prefix_index: DashMap<String, crossbeam_skiplist::SkipSet<String>> = DashMap::new();
        deserialized
            .metadata
            .inverted
            .into_par_iter()
            .for_each(|(k, v)| {
                let bitmap = RoaringBitmap::deserialize_from(&v[..]).unwrap_or_default();
                if let Some((field, val)) = k.split_once(':') {
                    prefix_index
                        .entry(field.to_string())
                        .or_default()
                        .insert(val.to_string());
                }
                inverted.insert(k, bitmap);
            });

        // Legacy i64 numeric sections are ignored; the f64 range index is rebuilt from `forward`.
        let numeric = DashMap::new();

        let deleted =
            RoaringBitmap::deserialize_from(&deserialized.metadata.deleted[..]).unwrap_or_default();

        let key_interner = Arc::new(KeyInterner::new());
        let forward = DashMap::new();
        let has_nonempty = AtomicBool::new(false);
        deserialized
            .metadata
            .forward
            .into_par_iter()
            .for_each(|(k, v)| {
                let mut attributes = InternedMetaEntry::with_capacity(v.len());
                for (mk, mv) in v {
                    let kid = key_interner.intern(&mk);
                    attributes.push((kid, mv));
                }
                if !attributes.is_empty() {
                    has_nonempty.store(true, Ordering::Relaxed);
                }
                forward.insert(k, attributes);
            });
        let has_nonempty_metadata = has_nonempty.load(Ordering::Relaxed);

        let fast_routing = std::env::var("HS_FAST_ROUTING")
            .is_ok_and(|v| v.to_lowercase() == "true")
            && matches!(M::name(), "poincare" | "lorentz" | "hybrid")
            && matches!(mode, QuantizationMode::None);

        let density_pruning =
            std::env::var("HS_DENSITY_PRUNING").is_ok_and(|v| v.to_lowercase() == "true");
        let zonal =
            std::env::var("HS_ZONAL_QUANTIZATION").is_ok_and(|v| v.to_lowercase() == "true");

        let node_count = storage.count();
        let pq = match mode {
            QuantizationMode::ProductQuantization | QuantizationMode::OPQ => {
                let codebook_path = path
                    .parent()
                    .unwrap_or_else(|| std::path::Path::new("."))
                    .join("pq_codebook.bin");
                if codebook_path.exists() {
                    if let Ok(loaded) =
                        hyperspace_core::pq::ProductQuantizer::load_from_file(&codebook_path)
                    {
                        Some(Arc::new(loaded))
                    } else {
                        let is_opq = mode == QuantizationMode::OPQ;
                        let num_sub = hyperspace_core::pq::default_num_subvectors(dimension);
                        Some(Arc::new(hyperspace_core::pq::ProductQuantizer::new(
                            dimension, num_sub, is_opq,
                        )))
                    }
                } else {
                    let is_opq = mode == QuantizationMode::OPQ;
                    let num_sub = hyperspace_core::pq::default_num_subvectors(dimension);
                    Some(Arc::new(hyperspace_core::pq::ProductQuantizer::new(
                        dimension, num_sub, is_opq,
                    )))
                }
            }
            _ => None,
        };

        let (rabitq, pq4) =
            Self::code_quantizers(mode, Self::code_dim(mode, dimension), path.parent());
        let has_del = !deleted.is_empty();
        let index = Self {
            nodes: nodes_bc,
            layer0,
            append_lock: Mutex::new(()),
            metadata: MetadataIndex {
                inverted,
                prefix_index,
                numeric,
                deleted: RwLock::new(deleted),
                has_deletions: AtomicBool::new(has_del),
                key_interner,
                forward,
                token_df: DashMap::new(),
                doc_token_len: boxcar::Vec::new(),
                term_doc_freq: DashMap::new(),
                total_token_len: AtomicU64::new(0),
                has_lexical_index: AtomicBool::new(false),
            },
            entry_state: AtomicU64::new(Self::pack_entry_state(
                deserialized.max_layer,
                deserialized.entry_point,
            )),
            storage,
            mode,
            storage_f32,
            config,
            has_nonempty_metadata: AtomicBool::new(has_nonempty_metadata),
            fast_routing,
            density_pruning,
            zonal,
            zonal_storage: dashmap::DashMap::new(),
            node_counter: AtomicU32::new(node_count as u32),
            spatial_index: Arc::new(spatial_aabb::SpatialAabbIndex::new(dimension)),
            pq: arc_swap::ArcSwapOption::from(pq),
            flat_l0: arc_swap::ArcSwapOption::empty(),
            deletes_since_repair: AtomicUsize::new(0),
            rabitq: arc_swap::ArcSwapOption::from(rabitq),
            pq4: arc_swap::ArcSwapOption::from(pq4),
            calibrated: AtomicBool::new(
                !mode.needs_training()
                    || path
                        .parent()
                        .is_some_and(|d| d.join(CALIBRATED_MARKER).exists()),
            ),
            calibration_gate: RwLock::new(()),
            calibrated_at: AtomicUsize::new(0),
            tuned_ef: AtomicUsize::new(0),
            tuned_at: AtomicUsize::new(0),
            query_samples: Mutex::new(std::collections::VecDeque::new()),
            queries_seen: AtomicUsize::new(0),
            tuned_queries_seen: AtomicUsize::new(usize::MAX),
            tuned_at_ms: AtomicU64::new(0),
            sq8_scaled: Self::sq8_scaled_supported(mode)
                && path
                    .parent()
                    .is_some_and(|d| d.join(SQ8_SCALED_MARKER).exists()),
            repair_running: AtomicBool::new(false),
            _marker: PhantomData,
            dimension,
        };
        index.rebuild_lexical_stats();
        index.rebuild_numeric_index();
        let flat_path = path
            .parent()
            .unwrap_or_else(|| std::path::Path::new("."))
            .join("flat_l0.bin");
        if !index.flat_segment_worthwhile() {
            // Small index: searches scan it flat; keep neither the copy nor the file mapping.
        } else if flat_path.exists() {
            if let Ok(seg) = FlatLayer0Segment::load_from_file(&flat_path) {
                index.flat_l0.store(Some(Arc::new(seg)));
            }
        } else {
            index.freeze_flat_layer0();
        }
        Ok(index)
    }

    pub fn save_to_bytes(&self) -> Result<Vec<u8>, String> {
        let (max_layer, entry_point) = self.load_entry_state();

        let nodes_count = self.nodes.count();
        let mut snapshot_nodes = Vec::with_capacity(nodes_count);
        for (_, node) in &self.nodes {
            snapshot_nodes.push(SnapshotNode {
                id: node.id,
                layers: self.snapshot_layers(node),
            });
        }

        let mut inverted_vec = Vec::new();
        for item in &self.metadata.inverted {
            let mut buf = Vec::new();
            item.value()
                .serialize_into(&mut buf)
                .map_err(|e| e.to_string())?;
            inverted_vec.push((item.key().clone(), buf));
        }

        // The numeric range index is derived data: it is rebuilt from `forward` on load
        // (order-preserving f64 keys), so the legacy i64 section is written empty.
        let numeric_vec: Vec<(String, KeyedBitmaps)> = Vec::new();

        let mut deleted_buf = Vec::new();
        self.metadata
            .deleted
            .read()
            .serialize_into(&mut deleted_buf)
            .map_err(|e| e.to_string())?;

        let mut forward_vec = Vec::new();
        for item in &self.metadata.forward {
            let mut map_vec = Vec::with_capacity(item.value().len());
            for (kid, v) in item.value() {
                if let Some(k) = self.metadata.key_interner.resolve(*kid) {
                    map_vec.push((k.to_string(), v.clone()));
                }
            }
            forward_vec.push((*item.key(), map_vec));
        }

        let snapshot = SnapshotData {
            max_layer,
            entry_point,
            nodes: snapshot_nodes,
            metadata: SnapshotMetadata {
                inverted: inverted_vec,
                numeric: numeric_vec,
                deleted: deleted_buf,
                forward: forward_vec,
            },
        };

        let bytes = rkyv::to_bytes::<_, 1024>(&snapshot)
            .map_err(|e| format!("Serialization error: {e}"))?;

        Ok(bytes.into_vec())
    }

    pub fn load_from_bytes(
        data: &[u8],
        storage: Arc<VectorStore>,
        mode: QuantizationMode,
        config: Arc<GlobalConfig>,
        dimension: usize,
    ) -> Result<Self, String> {
        // The bytes come from outside and may start at any address.
        let mut aligned = rkyv::AlignedVec::with_capacity(data.len());
        aligned.extend_from_slice(data);
        let archived = rkyv::check_archived_root::<SnapshotData>(&aligned)
            .map_err(|e| format!("Snapshot corruption: {e}"))?;

        let deserialized: SnapshotData = archived
            .deserialize(&mut rkyv::Infallible)
            .map_err(|e| format!("Deserialization error: {e}"))?;

        let nodes_bc: boxcar::Vec<Node> = boxcar::Vec::with_capacity(deserialized.nodes.len());
        let mut layer0_lists: Vec<Vec<NodeId>> = Vec::with_capacity(deserialized.nodes.len());
        for s_node in deserialized.nodes {
            let mut s_layers = s_node.layers.into_iter();
            layer0_lists.push(s_layers.next().unwrap_or_default());
            nodes_bc.push(Node {
                id: s_node.id,
                upper: s_layers
                    .map(|l| RwLock::new(SmallVec::from_vec(l)))
                    .collect(),
            });
        }
        let layer0 = Self::build_layer0(&config, layer0_lists);

        storage.set_count(nodes_bc.count());

        let inverted = DashMap::new();
        let prefix_index: DashMap<String, crossbeam_skiplist::SkipSet<String>> = DashMap::new();
        for (k, v) in deserialized.metadata.inverted {
            let bitmap = RoaringBitmap::deserialize_from(&v[..]).unwrap_or_default();
            if let Some((field, val)) = k.split_once(':') {
                prefix_index
                    .entry(field.to_string())
                    .or_default()
                    .insert(val.to_string());
            }
            inverted.insert(k, bitmap);
        }

        // Legacy i64 numeric sections are ignored; the f64 range index is rebuilt from `forward`.
        let numeric = DashMap::new();

        let deleted =
            RoaringBitmap::deserialize_from(&deserialized.metadata.deleted[..]).unwrap_or_default();

        let key_interner = Arc::new(KeyInterner::new());
        let forward = DashMap::new();
        let mut has_nonempty_metadata = false;
        for (k, v) in deserialized.metadata.forward {
            let mut attributes = InternedMetaEntry::with_capacity(v.len());
            for (mk, mv) in v {
                let kid = key_interner.intern(&mk);
                attributes.push((kid, mv));
            }
            if !attributes.is_empty() {
                has_nonempty_metadata = true;
            }
            forward.insert(k, attributes);
        }

        let fast_routing = std::env::var("HS_FAST_ROUTING")
            .is_ok_and(|v| v.to_lowercase() == "true")
            && matches!(M::name(), "poincare" | "lorentz" | "hybrid")
            && matches!(mode, QuantizationMode::None);

        let density_pruning =
            std::env::var("HS_DENSITY_PRUNING").is_ok_and(|v| v.to_lowercase() == "true");
        let zonal =
            std::env::var("HS_ZONAL_QUANTIZATION").is_ok_and(|v| v.to_lowercase() == "true");

        let node_count = storage.count();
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

        let (rabitq, pq4) = Self::code_quantizers(mode, Self::code_dim(mode, dimension), None);
        let has_del = !deleted.is_empty();
        let index = Self {
            nodes: nodes_bc,
            layer0,
            append_lock: Mutex::new(()),
            metadata: MetadataIndex {
                inverted,
                prefix_index,
                numeric,
                deleted: RwLock::new(deleted),
                has_deletions: AtomicBool::new(has_del),
                key_interner,
                forward,
                token_df: DashMap::new(),
                doc_token_len: boxcar::Vec::new(),
                term_doc_freq: DashMap::new(),
                total_token_len: AtomicU64::new(0),
                has_lexical_index: AtomicBool::new(false),
            },
            entry_state: AtomicU64::new(Self::pack_entry_state(
                deserialized.max_layer,
                deserialized.entry_point,
            )),
            storage,
            mode,
            storage_f32: false,
            config,
            has_nonempty_metadata: AtomicBool::new(has_nonempty_metadata),
            fast_routing,
            density_pruning,
            zonal,
            zonal_storage: dashmap::DashMap::new(),
            node_counter: AtomicU32::new(node_count as u32),
            spatial_index: Arc::new(spatial_aabb::SpatialAabbIndex::new(dimension)),
            pq: arc_swap::ArcSwapOption::from(pq),
            flat_l0: arc_swap::ArcSwapOption::empty(),
            deletes_since_repair: AtomicUsize::new(0),
            rabitq: arc_swap::ArcSwapOption::from(rabitq),
            pq4: arc_swap::ArcSwapOption::from(pq4),
            // A byte snapshot carries no calibration marker; never re-calibrate it online.
            calibrated: AtomicBool::new(true),
            calibration_gate: RwLock::new(()),
            calibrated_at: AtomicUsize::new(0),
            tuned_ef: AtomicUsize::new(0),
            tuned_at: AtomicUsize::new(0),
            query_samples: Mutex::new(std::collections::VecDeque::new()),
            queries_seen: AtomicUsize::new(0),
            tuned_queries_seen: AtomicUsize::new(usize::MAX),
            tuned_at_ms: AtomicU64::new(0),
            // Byte snapshots are produced and read by the same build (wasm).
            sq8_scaled: Self::sq8_scaled_supported(mode),
            repair_running: AtomicBool::new(false),
            _marker: PhantomData,
            dimension,
        };
        index.rebuild_lexical_stats();
        index.rebuild_numeric_index();
        Ok(index)
    }
}
