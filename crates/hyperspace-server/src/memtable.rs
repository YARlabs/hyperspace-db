//! The mutable part of a shard: one HNSW index with everything keyed by its internal ids.
//!
//! Internal ids are only meaningful together with the index that assigned them, so the
//! index, the id maps, the exact vectors and the raw cache live in one [`Memtable`] that is
//! swapped as a whole when it is sealed into a chunk or rebuilt. A reader that loaded a
//! memtable keeps a consistent view for as long as it holds the `Arc`.

use crate::chunk_searcher;
use crate::exact_store::ExactVectorStore;
use arc_swap::ArcSwap;
use dashmap::DashMap;
use hyperspace_core::{GlobalConfig, Metric, QuantizationMode};
use hyperspace_index::HnswIndex;
use hyperspace_store::{PayloadStore, VectorStore};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;

/// Lock-free O(1) dense reverse ID map (`internal_id -> user_id`) backed by `boxcar::Vec<AtomicU64>`.
/// Uses `u64::MAX` as sentinel so all `u32` user IDs (including `u32::MAX`) are valid.
pub(crate) struct DenseReverseIdMap {
    slots: ArcSwap<boxcar::Vec<AtomicU64>>,
    grow_lock: parking_lot::Mutex<()>,
}

impl DenseReverseIdMap {
    const EMPTY: u64 = u64::MAX;

    pub fn from_map(map: HashMap<u32, u32>) -> Self {
        let max_id = map.keys().copied().max();
        let vec = match max_id {
            Some(m) => {
                let v = boxcar::Vec::with_capacity(m as usize + 1);
                for _ in 0..=m {
                    v.push(AtomicU64::new(Self::EMPTY));
                }
                for (internal_id, user_id) in map {
                    if let Some(slot) = v.get(internal_id as usize) {
                        slot.store(u64::from(user_id), Ordering::Relaxed);
                    }
                }
                v
            }
            None => boxcar::Vec::new(),
        };
        Self {
            slots: ArcSwap::from_pointee(vec),
            grow_lock: parking_lot::Mutex::new(()),
        }
    }

    #[inline]
    pub fn get(&self, internal_id: u32) -> Option<u32> {
        let guard = self.slots.load();
        guard.get(internal_id as usize).and_then(|slot| {
            let v = slot.load(Ordering::Relaxed);
            (v != Self::EMPTY).then_some(v as u32)
        })
    }

    pub fn insert(&self, internal_id: u32, user_id: u32) {
        let idx = internal_id as usize;
        {
            let guard = self.slots.load();
            if let Some(slot) = guard.get(idx) {
                slot.store(u64::from(user_id), Ordering::Release);
                return;
            }
        }
        let _g = self.grow_lock.lock();
        let guard = self.slots.load();
        while guard.count() <= idx {
            guard.push(AtomicU64::new(Self::EMPTY));
        }
        if let Some(slot) = guard.get(idx) {
            slot.store(u64::from(user_id), Ordering::Release);
        }
    }

    pub fn remove(&self, internal_id: u32) {
        let guard = self.slots.load();
        if let Some(slot) = guard.get(internal_id as usize) {
            slot.store(Self::EMPTY, Ordering::Release);
        }
    }
}

/// Storage layout shared by every index of a shard.
#[derive(Debug, Clone, Copy)]
pub(crate) struct StorageLayout {
    pub mode: QuantizationMode,
    pub storage_f32: bool,
    /// Full vector dimension.
    pub dimension: usize,
    /// Indexed prefix (MRL collections) or `dimension`.
    pub index_dim: usize,
    /// Bytes per vector of the index storage.
    pub element_size: usize,
    /// Whether exact `f32` copies are kept next to the index.
    pub has_exact: bool,
}

impl StorageLayout {
    pub fn new<M: Metric>(
        mode: QuantizationMode,
        dimension: usize,
        index_dim: usize,
        zonal: bool,
    ) -> Self {
        let storage_f32 = chunk_searcher::storage_f32_enabled(mode);
        Self {
            mode,
            storage_f32,
            dimension,
            index_dim,
            element_size: if zonal {
                0
            } else {
                chunk_searcher::storage_element_size::<M>(mode, index_dim, storage_f32)
            },
            has_exact: mode != QuantizationMode::None || index_dim < dimension,
        }
    }
}

pub(crate) struct Memtable<M: Metric> {
    /// Directory holding the vector files, `index.snap` and the exact store.
    pub dir: PathBuf,
    pub index: Arc<HnswIndex<M>>,
    /// Exact `f32` vectors by internal id (quantized modes and MRL prefix indexes).
    pub exact: Option<Arc<ExactVectorStore>>,
    /// User id -> internal id.
    pub id_map: DashMap<u32, u32>,
    /// Internal id -> user id. An internal id without an entry is dead.
    pub reverse: DenseReverseIdMap,
    pub raw: DashMap<u32, Vec<f32>>,
    pub raw_len: AtomicUsize,
    pub layout: StorageLayout,
    /// Collections created before 4.2.5 kept exact vectors in the payload store under the
    /// internal id; `true` while this memtable may still contain such vectors.
    pub legacy_payload_exact: bool,
}

impl<M: Metric> Memtable<M> {
    /// An empty memtable in `dir`.
    pub fn fresh(
        dir: &Path,
        layout: StorageLayout,
        config: &Arc<GlobalConfig>,
        expected_vectors: usize,
    ) -> Result<Self, String> {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("Cannot create {}: {e}", dir.display()))?;
        let store = Arc::new(VectorStore::new(dir, layout.element_size));
        let index = HnswIndex::new_with_storage_precision(
            store,
            layout.mode,
            Arc::clone(config),
            layout.storage_f32,
            layout.index_dim,
        );
        Ok(Self::from_index(dir, index, layout, expected_vectors))
    }

    /// Loads `snap` over the vector files in `dir` and drops everything `id_map` does not
    /// vouch for: nodes without a user id are deleted, mappings without a node removed.
    /// `None` maps every node to itself (collections older than the id map).
    pub fn load(
        dir: &Path,
        snap: &Path,
        layout: StorageLayout,
        config: &Arc<GlobalConfig>,
        id_map: Option<HashMap<u32, u32>>,
    ) -> Result<Self, String> {
        let store = Arc::new(VectorStore::new(dir, layout.element_size));
        let index = HnswIndex::<M>::load_snapshot_with_storage_precision(
            snap,
            store,
            layout.mode,
            Arc::clone(config),
            layout.storage_f32,
            layout.index_dim,
        )
        .map_err(|e| format!("Cannot load index snapshot {}: {e}", snap.display()))?;
        let nodes = index.count_nodes();
        let mem = Self::from_index(dir, index, layout, nodes);
        let id_map = id_map.unwrap_or_else(|| (0..nodes as u32).map(|i| (i, i)).collect());
        let mut reverse = HashMap::with_capacity(id_map.len());
        for (user, internal) in id_map {
            if (internal as usize) < nodes && !mem.index.is_deleted(internal) {
                mem.id_map.insert(user, internal);
                reverse.insert(internal, user);
            }
        }
        for internal in 0..nodes as u32 {
            if !reverse.contains_key(&internal) && !mem.index.is_deleted(internal) {
                mem.index.delete(internal);
            }
        }
        Ok(Self {
            reverse: DenseReverseIdMap::from_map(reverse),
            ..mem
        })
    }

    pub fn from_index(
        dir: &Path,
        index: HnswIndex<M>,
        layout: StorageLayout,
        expected_vectors: usize,
    ) -> Self {
        Self {
            dir: dir.to_path_buf(),
            index: Arc::new(index),
            exact: layout.has_exact.then(|| {
                Arc::new(ExactVectorStore::open_with_hint(
                    dir,
                    layout.dimension,
                    expected_vectors,
                ))
            }),
            id_map: DashMap::new(),
            reverse: DenseReverseIdMap::from_map(HashMap::new()),
            raw: DashMap::new(),
            raw_len: AtomicUsize::new(0),
            layout,
            legacy_payload_exact: false,
        }
    }

    #[inline]
    pub fn internal(&self, user_id: u32) -> Option<u32> {
        self.id_map.get(&user_id).map(|v| *v)
    }

    /// Live vectors.
    pub fn len(&self) -> usize {
        self.id_map.len()
    }

    /// Adds or replaces the stored vector of `user_id`; returns its internal id and whether
    /// the id is new here. The caller serializes writers.
    pub fn store_vector(
        &self,
        user_id: u32,
        vector: &[f64],
        index_view: &[f64],
    ) -> Result<(u32, bool), String> {
        let existing = self.internal(user_id);
        let internal = match existing {
            Some(internal) => self.index.update_storage(internal, index_view)?,
            None => self.index.insert_to_storage(index_view)?,
        };
        if let Some(exact) = &self.exact {
            let v32: Vec<f32> = vector.iter().map(|&x| x as f32).collect();
            exact.put(internal, &v32)?;
        }
        Ok((internal, existing.is_none()))
    }

    /// Makes `internal` the current version of `user_id`.
    pub fn publish(&self, user_id: u32, internal: u32) {
        self.reverse.insert(internal, user_id);
        self.id_map.insert(user_id, internal);
    }

    /// Deletes `user_id`; returns the internal id it had.
    pub fn remove(&self, user_id: u32) -> Option<u32> {
        let (_, internal) = self.id_map.remove(&user_id)?;
        self.reverse.remove(internal);
        self.index.delete(internal);
        if let Some(exact) = &self.exact {
            exact.remove(internal);
        }
        if self.raw.remove(&internal).is_some() {
            self.raw_len.fetch_sub(1, Ordering::Relaxed);
        }
        Some(internal)
    }

    /// The exact vector as inserted, when a copy besides the index codes exists.
    pub fn exact_coords(&self, internal: u32, payload: &PayloadStore) -> Option<Vec<f64>> {
        if let Some(v) = self.raw.get(&internal) {
            return Some(v.iter().map(|&x| f64::from(x)).collect());
        }
        if let Some(v) = self.exact.as_ref().and_then(|e| e.get(internal)) {
            return Some(v.into_iter().map(f64::from).collect());
        }
        if !self.legacy_payload_exact {
            return None;
        }
        let bytes = payload.fetch_blocking(internal).ok()??;
        (bytes.len() == self.layout.dimension * 4).then(|| {
            bytes
                .as_chunks::<4>()
                .0
                .iter()
                .map(|c| f64::from(f32::from_le_bytes(*c)))
                .collect()
        })
    }

    /// The best available copy of a vector: exact, else decoded from the index.
    pub fn vector(&self, internal: u32, payload: &PayloadStore) -> Vec<f64> {
        self.exact_coords(internal, payload)
            .unwrap_or_else(|| self.index.get_vector_original(internal).coords)
    }

    /// Rough RAM footprint: vector codes plus graph links and per-node bookkeeping.
    pub fn estimated_bytes(&self, m: usize) -> u64 {
        let per_node = self.layout.element_size + m * 2 * 4 + 96;
        self.index.count_nodes() as u64 * per_node as u64
    }

    /// Writes the vector files to stable storage.
    pub fn sync(&self) -> Result<(), String> {
        self.index
            .get_storage()
            .sync()
            .map_err(|e| format!("Vector store sync failed: {e}"))?;
        if let Some(exact) = &self.exact {
            exact
                .sync()
                .map_err(|e| format!("Exact store sync failed: {e}"))?;
        }
        Ok(())
    }
}
