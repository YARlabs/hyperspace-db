//! # ChunkSearcher — Cached Immutable Chunk Loader (Task 1.2 Part B)
//!
//! Loads frozen HNSW chunk segments from disk via `mmap`, runs search inside
//! them, and returns candidate results to be merged with the MemTable.
//!
//! ## Design
//! - Each chunk is a self-contained HNSW index persisted as `index.snap` inside
//!   a `chunk_<uuid>.hyp/` directory, alongside its `VectorStore` mmap files and a
//!   [`ChunkManifest`] (`chunk.manifest`).
//! - The manifest records the exact storage layout (`element_size`, `storage_f32`,
//!   `dimension`) the chunk was written with, plus the chunk-local → global user ID
//!   mapping. Readers never re-derive the layout from environment variables, so a
//!   chunk is always decoded with the precision it was encoded with.
//! - Loaded chunk indexes are kept in a small process-wide LRU (`HS_CHUNK_CACHE_SIZE`,
//!   default 64 chunks). Chunks are immutable, so an entry only needs to be dropped
//!   when its directory is deleted ([`invalidate_chunk_cache`]).
//!
//! ## Thread Safety
//! All operations are `Send + Sync`. Chunk loading and search must run on a
//! blocking/Rayon thread (never directly on the async executor).

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use crate::chunks::{Chunk, ChunkSet};
use crate::exact_store::ExactVectorStore;
use hyperspace_core::{FilterExpr, GlobalConfig, Metric, QuantizationMode, SearchParams};
use hyperspace_index::HnswIndex;
use hyperspace_store::VectorStore;
use parking_lot::Mutex;
use rayon::prelude::*;

/// File name of the per-chunk layout + ID manifest.
pub const CHUNK_MANIFEST_FILE: &str = "chunk.manifest";
const CHUNK_MANIFEST_MAGIC: &[u8; 8] = b"HSCHKMF1";
const MANIFEST_FLAG_STORAGE_F32: u32 = 1;

/// Returns `true` when unquantized collections should store vectors as `f32`.
/// Enabled by default; opt out with `HS_STORAGE_FLOAT32=0|false|no|off`.
pub fn storage_f32_enabled(mode: QuantizationMode) -> bool {
    let disabled = std::env::var("HS_STORAGE_FLOAT32")
        .is_ok_and(|v| matches!(v.to_lowercase().as_str(), "0" | "false" | "no" | "off"));
    !disabled && mode == QuantizationMode::None
}

/// Single source of truth for the per-vector byte size in `VectorStore`
/// (MemTable, flushed chunks and compacted chunks all share this layout).
pub fn storage_element_size<M: Metric>(
    mode: QuantizationMode,
    dimension: usize,
    storage_f32: bool,
) -> usize {
    let hybrid_head = if dimension == 801 && M::name() == "hybrid" {
        33
    } else {
        0
    };
    match mode {
        QuantizationMode::ScalarI8 => dimension + 4,
        QuantizationMode::Binary => dimension.div_ceil(8) + 4,
        QuantizationMode::AsymmetricHybrid801 => {
            if dimension > 33 {
                33 * 4 + (dimension - 33) + 4
            } else {
                dimension * 4 + 4
            }
        }
        QuantizationMode::AsymmetricHybridLowBit => {
            if dimension > 33 {
                let euc_dim = dimension - 33;
                33 * 4 + 4 + euc_dim.div_ceil(16) * 12
            } else {
                dimension * 4 + 4
            }
        }
        QuantizationMode::AsymmetricHybridExtreme => {
            if dimension > 33 {
                33 * 4 + 4 + (dimension - 33).div_ceil(8)
            } else {
                dimension * 4 + 4
            }
        }
        QuantizationMode::ScalarI4 => {
            let tail_dim = dimension.saturating_sub(hybrid_head);
            hybrid_head * 4 + 4 + tail_dim.div_ceil(16) * 12
        }
        QuantizationMode::Turbo => {
            let tail_dim = dimension.saturating_sub(hybrid_head);
            hybrid_head * 4 + 4 + tail_dim.div_ceil(2) + 4
        }
        QuantizationMode::Ternary => {
            let tail_dim = dimension.saturating_sub(hybrid_head);
            hybrid_head * 4 + 2 * tail_dim.div_ceil(8) + 8
        }
        QuantizationMode::ProductQuantization | QuantizationMode::OPQ => {
            hyperspace_core::pq::default_num_subvectors(dimension)
        }
        // Hybrid tail codes (4.2.5): exact f32 Lorentz head + code of the Euclidean tail.
        QuantizationMode::RaBitQ
        | QuantizationMode::RaBitQ4
        | QuantizationMode::RaBitQ2
        | QuantizationMode::PQ4
            if M::name() == "hybrid" && dimension > 33 =>
        {
            33 * 4
                + storage_element_size::<hyperspace_core::EuclideanMetric>(
                    mode,
                    dimension - 33,
                    storage_f32,
                )
        }
        QuantizationMode::RaBitQ => hyperspace_core::rabitq::code_size(dimension),
        QuantizationMode::RaBitQ4 => hyperspace_core::rabitq::code_size_bits(dimension, 4),
        QuantizationMode::RaBitQ2 => hyperspace_core::rabitq::code_size_bits(dimension, 2),
        QuantizationMode::PQ4 => {
            hyperspace_core::pq4::code_size(hyperspace_core::pq4::default_num_subvectors(dimension))
        }
        QuantizationMode::None => {
            if storage_f32 {
                dimension * 4 + 4
            } else {
                dimension * 8 + 8
            }
        }
    }
}

/// Storage layout + chunk-local → global user ID mapping of an immutable chunk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChunkManifest {
    pub element_size: u32,
    pub dimension: u32,
    pub storage_f32: bool,
    /// `ids[local_id] = user_id`.
    pub ids: Vec<u32>,
}

impl ChunkManifest {
    /// Atomically writes the manifest into `dir` (write to temp file, then rename).
    pub fn write(&self, dir: &Path) -> std::io::Result<()> {
        let mut buf = Vec::with_capacity(24 + self.ids.len() * 4);
        buf.extend_from_slice(CHUNK_MANIFEST_MAGIC);
        buf.extend_from_slice(&self.element_size.to_le_bytes());
        buf.extend_from_slice(&self.dimension.to_le_bytes());
        let flags = if self.storage_f32 {
            MANIFEST_FLAG_STORAGE_F32
        } else {
            0
        };
        buf.extend_from_slice(&flags.to_le_bytes());
        let count = u32::try_from(self.ids.len())
            .map_err(|_| std::io::Error::other("chunk manifest: too many ids"))?;
        buf.extend_from_slice(&count.to_le_bytes());
        for id in &self.ids {
            buf.extend_from_slice(&id.to_le_bytes());
        }

        let final_path = dir.join(CHUNK_MANIFEST_FILE);
        let tmp_path = dir.join(format!("{CHUNK_MANIFEST_FILE}.tmp"));
        {
            let mut f = std::fs::File::create(&tmp_path)?;
            f.write_all(&buf)?;
            f.sync_all()?;
        }
        std::fs::rename(tmp_path, final_path)
    }

    /// Reads the manifest from `dir`.
    pub fn read(dir: &Path) -> std::io::Result<Self> {
        let mut buf = Vec::new();
        std::fs::File::open(dir.join(CHUNK_MANIFEST_FILE))?.read_to_end(&mut buf)?;
        let invalid =
            |msg: &str| std::io::Error::new(std::io::ErrorKind::InvalidData, msg.to_string());
        if buf.len() < 24 || &buf[..8] != CHUNK_MANIFEST_MAGIC {
            return Err(invalid("chunk manifest: bad header"));
        }
        let read_u32 =
            |off: usize| u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]]);
        let element_size = read_u32(8);
        let dimension = read_u32(12);
        let flags = read_u32(16);
        let count = read_u32(20) as usize;
        if buf.len() != 24 + count * 4 {
            return Err(invalid("chunk manifest: truncated id table"));
        }
        let ids = buf[24..]
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| u32::from_le_bytes(*c))
            .collect();
        Ok(Self {
            element_size,
            dimension,
            storage_f32: flags & MANIFEST_FLAG_STORAGE_F32 != 0,
            ids,
        })
    }
}

/// A single result produced by an immutable chunk, already resolved to the global user ID.
#[derive(Debug, Clone)]
pub struct ChunkHit {
    pub user_id: u32,
    pub distance: f64,
    pub metadata: HashMap<String, String>,
}

struct LoadedChunk<M: Metric> {
    index: HnswIndex<M>,
    /// `ids[local_id] = user_id`, `u32::MAX` for slots without a point.
    ids: Vec<u32>,
    /// Reverse of `ids`, built on the first lookup by user id.
    local_of: OnceLock<HashMap<u32, u32>>,
    /// Exact vectors (chunks of quantized and MRL collections written since 4.3.0).
    exact: Option<ExactVectorStore>,
}

impl<M: Metric> LoadedChunk<M> {
    fn local(&self, user_id: u32) -> Option<u32> {
        self.local_of
            .get_or_init(|| {
                self.ids
                    .iter()
                    .enumerate()
                    .filter(|(_, &u)| u != u32::MAX)
                    .map(|(l, &u)| (u, l as u32))
                    .collect()
            })
            .get(&user_id)
            .copied()
    }

    fn vector(&self, local: u32) -> Vec<f64> {
        self.exact.as_ref().and_then(|e| e.get(local)).map_or_else(
            || self.index.get_vector_original(local).coords,
            |v| v.into_iter().map(f64::from).collect(),
        )
    }
}

/// Type-erased view of a cached chunk, for callers that do not know its metric.
trait Tombstone: Send + Sync {
    fn tombstone(&self, user_id: u32);
}

impl<M: Metric> Tombstone for LoadedChunk<M> {
    fn tombstone(&self, user_id: u32) {
        if let Some(local) = self.local(user_id) {
            self.index.delete(local);
        }
    }
}

struct CacheEntry {
    chunk: Arc<dyn Any + Send + Sync>,
    tombstones: Arc<dyn Tombstone>,
    last_used: u64,
}

#[derive(Default)]
struct ChunkCache {
    entries: HashMap<(PathBuf, TypeId), CacheEntry>,
    tick: u64,
}

fn chunk_cache() -> &'static Mutex<ChunkCache> {
    static CACHE: OnceLock<Mutex<ChunkCache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(ChunkCache::default()))
}

fn chunk_cache_capacity() -> usize {
    static CAP: OnceLock<usize> = OnceLock::new();
    *CAP.get_or_init(|| {
        std::env::var("HS_CHUNK_CACHE_SIZE")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(64)
            .max(1)
    })
}

/// Drops every cached chunk whose directory lives under `prefix`.
/// Must be called before/after deleting chunk directories from disk.
pub fn invalidate_chunk_cache(prefix: &Path) {
    chunk_cache()
        .lock()
        .entries
        .retain(|(path, _), _| !path.starts_with(prefix));
}

/// Deletes `user_id` from the chunk in `dir` if that chunk is loaded. Chunks loaded later
/// start from the live set, so nothing else needs to know.
pub fn tombstone(dir: &Path, user_id: u32) {
    let hit = chunk_cache()
        .lock()
        .entries
        .iter()
        .find(|((path, _), _)| path == dir)
        .map(|(_, e)| Arc::clone(&e.tombstones));
    if let Some(chunk) = hit {
        chunk.tombstone(user_id);
    }
}

fn load_chunk<M: Metric>(
    chunk: &Chunk,
    dir: &Path,
    mode: QuantizationMode,
    config: &Arc<GlobalConfig>,
    full_dimension: usize,
) -> Result<Arc<LoadedChunk<M>>, String> {
    let key = (chunk.path.clone(), TypeId::of::<M>());
    {
        let mut cache = chunk_cache().lock();
        cache.tick += 1;
        let tick = cache.tick;
        if let Some(entry) = cache.entries.get_mut(&key) {
            entry.last_used = tick;
            if let Ok(chunk) = Arc::clone(&entry.chunk).downcast::<LoadedChunk<M>>() {
                return Ok(chunk);
            }
        }
    }

    let manifest = ChunkManifest::read(dir)
        .map_err(|e| format!("Chunk {}: cannot read manifest: {e}", dir.display()))?;
    let snap_path = dir.join("index.snap");
    let store = Arc::new(VectorStore::new(dir, manifest.element_size as usize));
    let index = HnswIndex::<M>::load_snapshot_with_storage_precision(
        &snap_path,
        store,
        mode,
        Arc::clone(config),
        manifest.storage_f32,
        manifest.dimension as usize,
    )
    .map_err(|e| format!("Chunk {}: {e}", dir.display()))?;
    let nodes = index.count_nodes();
    {
        let live = chunk.live.read();
        for local in 0..nodes as u32 {
            let user = manifest.ids.get(local as usize).copied();
            if !user.is_some_and(|u| live.contains(u)) && !index.is_deleted(local) {
                index.delete(local);
            }
        }
    }
    let exact = dir
        .join(ExactVectorStore::DIR)
        .is_dir()
        .then(|| ExactVectorStore::open_with_hint(dir, full_dimension, nodes));
    let loaded = Arc::new(LoadedChunk {
        index,
        ids: manifest.ids,
        local_of: OnceLock::new(),
        exact,
    });

    let mut cache = chunk_cache().lock();
    cache.tick += 1;
    let tick = cache.tick;
    let capacity = chunk_cache_capacity();
    while cache.entries.len() >= capacity {
        let Some(oldest) = cache
            .entries
            .iter()
            .min_by_key(|(_, e)| e.last_used)
            .map(|(k, _)| k.clone())
        else {
            break;
        };
        cache.entries.remove(&oldest);
    }
    cache.entries.insert(
        key,
        CacheEntry {
            chunk: Arc::clone(&loaded) as Arc<dyn Any + Send + Sync>,
            tombstones: Arc::clone(&loaded) as Arc<dyn Tombstone>,
            last_used: tick,
        },
    );
    Ok(loaded)
}

/// How the chunks of a shard are read.
pub struct ChunkReader<'a> {
    pub mode: QuantizationMode,
    pub config: &'a Arc<GlobalConfig>,
    /// Full vector dimension of the collection.
    pub dimension: usize,
}

impl ChunkReader<'_> {
    /// Every current point of a chunk as `(user_id, vector, metadata)`.
    #[allow(clippy::type_complexity)]
    pub fn points<M: Metric>(
        &self,
        chunk: &Chunk,
        dir: &Path,
        mut keep: impl FnMut(u32) -> bool,
    ) -> Result<Vec<(u32, Vec<f64>, HashMap<String, String>)>, String> {
        let loaded = load_chunk::<M>(chunk, dir, self.mode, self.config, self.dimension)?;
        let live = chunk.live.read().clone();
        Ok(loaded
            .ids
            .iter()
            .enumerate()
            .filter(|(_, &user)| user != u32::MAX && live.contains(user) && keep(user))
            .map(|(local, &user)| {
                let local = local as u32;
                (
                    user,
                    loaded.vector(local),
                    loaded.index.metadata_by_id(local),
                )
            })
            .collect())
    }

    /// Vector and metadata of one point.
    pub fn point<M: Metric>(
        &self,
        chunk: &Chunk,
        dir: &Path,
        user_id: u32,
    ) -> Result<Option<(Vec<f64>, HashMap<String, String>)>, String> {
        let loaded = load_chunk::<M>(chunk, dir, self.mode, self.config, self.dimension)?;
        Ok(loaded
            .local(user_id)
            .map(|local| (loaded.vector(local), loaded.index.metadata_by_id(local))))
    }

    /// Metadata of every current point.
    pub fn metadata<M: Metric>(
        &self,
        chunk: &Chunk,
        dir: &Path,
    ) -> Result<Vec<(u32, HashMap<String, String>)>, String> {
        let loaded = load_chunk::<M>(chunk, dir, self.mode, self.config, self.dimension)?;
        let live = chunk.live.read().clone();
        Ok(loaded
            .ids
            .iter()
            .enumerate()
            .filter(|(_, &user)| user != u32::MAX && live.contains(user))
            .map(|(local, &user)| (user, loaded.index.metadata_by_id(local as u32)))
            .collect())
    }

    /// Searches one chunk. `query` is the full (normalized) query, `params.top_k` the
    /// number of candidates; with `rerank` they are re-scored on exact vectors.
    pub fn search<M: Metric>(
        &self,
        chunk: &Chunk,
        dir: &Path,
        query: &[f64],
        filters: &HashMap<String, String>,
        complex_filters: &[FilterExpr],
        params: &SearchParams,
        rerank: bool,
    ) -> Result<Vec<ChunkHit>, String> {
        let loaded = load_chunk::<M>(chunk, dir, self.mode, self.config, self.dimension)?;
        let index_query = crate::collection::mrl_prefix::<M>(query, loaded.index.dimension);
        let mut params = params.clone();
        params.mrl_dimension = params.mrl_dimension.filter(|&d| d < loaded.index.dimension);
        let include_metadata = loaded.index.has_nonempty_metadata() && !params.skip_metadata;
        let hits = loaded
            .index
            .search(&index_query, filters, complex_filters, &params);
        let live = chunk.live.read().clone();
        let mut out: Vec<ChunkHit> = hits
            .into_iter()
            .filter_map(|(local, distance)| {
                let user_id = *loaded.ids.get(local as usize)?;
                // The point may have been superseded after the index was searched.
                if !live.contains(user_id) {
                    return None;
                }
                let exact = rerank
                    .then(|| loaded.exact.as_ref().and_then(|e| e.get(local)))
                    .flatten()
                    .map(|v| {
                        let v: Vec<f64> = v.into_iter().map(f64::from).collect();
                        let n = v.len().min(query.len());
                        M::distance(&v[..n], &query[..n])
                    });
                Some(ChunkHit {
                    user_id,
                    distance: exact.unwrap_or(distance),
                    metadata: if include_metadata {
                        loaded.index.metadata_by_id(local)
                    } else {
                        HashMap::new()
                    },
                })
            })
            .collect();
        out.sort_by(|a, b| a.distance.total_cmp(&b.distance));
        Ok(out)
    }

    /// Searches several chunks in parallel; hits are merged nearest first. Must run where
    /// blocking is allowed. A chunk that cannot be read fails the search: silently leaving
    /// its points out would look like they do not exist.
    pub fn search_all<M: Metric>(
        &self,
        set: &ChunkSet,
        chunks: &[Arc<Chunk>],
        query: &[f64],
        filters: &HashMap<String, String>,
        complex_filters: &[FilterExpr],
        params: &SearchParams,
        rerank: bool,
    ) -> Result<Vec<ChunkHit>, String> {
        let parts: Result<Vec<Vec<ChunkHit>>, String> = chunks
            .par_iter()
            .map(|chunk| {
                // One by one: tiered storage need not have all of them on the disk at once.
                let dir = set.local_path(chunk)?;
                self.search::<M>(chunk, &dir, query, filters, complex_filters, params, rerank)
            })
            .collect();
        let mut all: Vec<ChunkHit> = parts?.into_iter().flatten().collect();
        all.sort_by(|a, b| a.distance.total_cmp(&b.distance));
        all.truncate(params.top_k);
        Ok(all)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let manifest = ChunkManifest {
            element_size: 516,
            dimension: 128,
            storage_f32: true,
            ids: vec![7, 42, 1_000_000],
        };
        manifest.write(dir.path()).unwrap();
        assert_eq!(ChunkManifest::read(dir.path()).unwrap(), manifest);
    }

    #[test]
    fn manifest_rejects_garbage() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(CHUNK_MANIFEST_FILE), b"nope").unwrap();
        assert!(ChunkManifest::read(dir.path()).is_err());
    }
}
