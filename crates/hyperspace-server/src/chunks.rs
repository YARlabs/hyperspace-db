//! Immutable chunks of a shard and which of their points are still current.
//!
//! A chunk file never changes, but its points can be superseded: an upsert puts the new
//! version into the memtable, a delete removes the id altogether. Every chunk therefore
//! carries the set of user ids it still owns. Invariant: a user id is live in at most one
//! place, the memtable or a single chunk.

use crate::chunk_backend::{ChunkBackend, LocalChunk};
use crate::meta_router::{ChunkMeta, MetaRouter};
use arc_swap::ArcSwap;
use base64::Engine;
use parking_lot::RwLock;
use roaring::RoaringBitmap;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;

pub struct Chunk {
    /// Directory name inside the shard, also the object name for tiered storage.
    pub id: String,
    pub path: PathBuf,
    pub centroid: Vec<f64>,
    /// Vectors written to the chunk, live or not.
    pub total: u32,
    /// Beam width measured for this graph while it was the memtable (0 = not measured).
    pub ef: usize,
    /// User ids whose current version is in this chunk.
    pub live: RwLock<RoaringBitmap>,
}

/// A chunk as recorded in `state.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkState {
    pub id: String,
    pub centroid: Vec<f64>,
    pub total: u32,
    #[serde(default)]
    pub ef: usize,
    /// Base64 of the serialized live-id bitmap.
    pub live: String,
}

impl Chunk {
    pub fn to_state(&self) -> Result<ChunkState, String> {
        let mut buf = Vec::new();
        self.live
            .read()
            .serialize_into(&mut buf)
            .map_err(|e| e.to_string())?;
        Ok(ChunkState {
            id: self.id.clone(),
            centroid: self.centroid.clone(),
            total: self.total,
            ef: self.ef,
            live: base64::engine::general_purpose::STANDARD.encode(buf),
        })
    }

    pub fn from_state(state: ChunkState, data_dir: &std::path::Path) -> Result<Self, String> {
        let raw = base64::engine::general_purpose::STANDARD
            .decode(&state.live)
            .map_err(|e| format!("chunk {}: bad live set: {e}", state.id))?;
        let live = RoaringBitmap::deserialize_from(&raw[..])
            .map_err(|e| format!("chunk {}: bad live set: {e}", state.id))?;
        Ok(Self {
            path: data_dir.join(&state.id),
            id: state.id,
            centroid: state.centroid,
            total: state.total,
            ef: state.ef,
            live: RwLock::new(live),
        })
    }
}

pub struct ChunkSet {
    list: ArcSwap<Vec<Arc<Chunk>>>,
    router: MetaRouter,
    backend: Arc<dyn ChunkBackend>,
}

impl ChunkSet {
    pub fn new(chunks: Vec<Chunk>, backend: Arc<dyn ChunkBackend>) -> Self {
        let set = Self {
            list: ArcSwap::from_pointee(Vec::new()),
            router: MetaRouter::new(),
            backend,
        };
        for chunk in chunks.iter().filter(|c| c.path.exists()) {
            set.backend.on_chunk_created(&chunk.id, &chunk.path);
        }
        set.replace(chunks.into_iter().map(Arc::new).collect());
        set
    }

    pub fn all(&self) -> Arc<Vec<Arc<Chunk>>> {
        self.list.load_full()
    }

    pub fn is_empty(&self) -> bool {
        self.list.load().is_empty()
    }

    /// Current points held by chunks.
    pub fn live_count(&self) -> usize {
        self.list
            .load()
            .iter()
            .map(|c| c.live.read().len() as usize)
            .sum()
    }

    /// Callers serialize structural changes (the shard's maintenance lock).
    pub fn replace(&self, chunks: Vec<Arc<Chunk>>) {
        self.router.replace_all(
            chunks
                .iter()
                .map(|c| ChunkMeta {
                    chunk_id: c.id.clone(),
                    path: c.path.clone(),
                    centroid: c.centroid.clone(),
                    vector_count: c.total,
                })
                .collect(),
        );
        self.list.store(Arc::new(chunks));
    }

    pub fn push(&self, chunk: Chunk) {
        let mut chunks = (*self.all()).clone();
        chunks.push(Arc::new(chunk));
        self.replace(chunks);
    }

    /// Forgets chunks without current points and returns their directories, which can be
    /// deleted once `state.json` no longer lists them.
    pub fn take_dead(&self) -> Vec<PathBuf> {
        let (live, dead): (Vec<_>, Vec<_>) = self
            .all()
            .iter()
            .cloned()
            .partition(|c| !c.live.read().is_empty());
        if !dead.is_empty() {
            self.replace(live);
        }
        dead.iter().map(|c| c.path.clone()).collect()
    }

    /// Widest measured beam of the chunks.
    pub fn tuned_ef(&self) -> usize {
        self.list.load().iter().map(|c| c.ef).max().unwrap_or(0)
    }

    /// The chunk holding the current version of `user_id`.
    pub fn holder(&self, user_id: u32) -> Option<Arc<Chunk>> {
        self.list
            .load()
            .iter()
            .find(|c| c.live.read().contains(user_id))
            .cloned()
    }

    /// Marks the chunk version of `user_id` as superseded. `true` if there was one.
    pub fn kill(&self, user_id: u32) -> bool {
        for chunk in self.list.load().iter() {
            if chunk.live.write().remove(user_id) {
                crate::chunk_searcher::tombstone(&chunk.path, user_id);
                return true;
            }
        }
        false
    }

    /// Chunks to search for `query`: the `probe_k` with the nearest centroids, or all of
    /// them when `probe_k` is 0. Fully superseded chunks are skipped.
    pub fn route(&self, query: &[f64], probe_k: usize) -> Vec<Arc<Chunk>> {
        let all = self.list.load();
        let picked: Vec<Arc<Chunk>> = if probe_k == 0 || probe_k >= all.len() {
            all.iter().cloned().collect()
        } else {
            self.router
                .route(query, probe_k)
                .into_iter()
                .filter_map(|(id, _, _)| all.iter().find(|c| c.id == id).cloned())
                .collect()
        };
        picked
            .into_iter()
            .filter(|c| !c.live.read().is_empty())
            .collect()
    }

    /// Local directory of a chunk; tiered storage may have to download it first, so this
    /// must run where blocking is allowed. The directory stays until the result is dropped.
    pub fn local_path(&self, chunk: &Chunk) -> Result<LocalChunk, String> {
        match self.backend.local(&chunk.id) {
            Some(dir) => Ok(dir),
            None => crate::storage_util::run_blocking(|| self.backend.resolve(&chunk.id)),
        }
    }

    /// Deletes chunks that `state.json` lists no more, here and in tiered storage.
    pub fn delete(&self, dirs: &[PathBuf]) {
        let ids: Vec<String> = dirs
            .iter()
            .filter_map(|dir| dir.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .collect();
        self.backend.forget(&ids);
        for dir in dirs {
            crate::chunk_searcher::invalidate_chunk_cache(dir);
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    pub fn announce(&self, chunk_id: &str, path: &std::path::Path) {
        self.backend.on_chunk_created(chunk_id, path);
    }
}
