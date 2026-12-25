//! A shard: one memtable plus immutable chunks behind the [`Collection`] interface.
//!
//! This file holds reads and the public interface. Opening is in `shard_open`, writes in
//! `shard_writes`, durability and compaction in `shard_storage`.

mod search;

use search::env_chunk_probe_k;

use crate::chunk_searcher::{self, ChunkReader};
use crate::chunks::ChunkSet;
use crate::memtable::{Memtable, StorageLayout};
use crate::storage_util::run_blocking;
use crate::tuning::ef_tuning_due;
use arc_swap::ArcSwap;
use hyperspace_cache::VectorCache;
use hyperspace_core::{
    Collection, FilterExpr, GlobalConfig, Metric, SearchParams, SearchResult, VacuumFilterOp,
    VacuumFilterQuery,
};
use hyperspace_store::{wal::Wal, PayloadStore};
use std::borrow::Cow;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use tokio::sync::{broadcast, mpsc, Notify, Semaphore};
use tokio::task::JoinHandle;

#[inline]
pub(crate) fn env_rerank_enabled() -> bool {
    static VAL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VAL.get_or_init(|| {
        // On by default since 4.2.5: quantized collections rerank their merged candidates
        // once against the exact store (≈3% QPS for exact top-k). Full precision skips it.
        std::env::var("HS_RERANK_ENABLED").map_or(true, |v| {
            !matches!(
                v.trim().to_lowercase().as_str(),
                "0" | "false" | "no" | "off"
            )
        })
    })
}

#[inline]
pub(crate) fn env_rerank_oversample() -> usize {
    static VAL: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *VAL.get_or_init(|| {
        std::env::var("HS_RERANK_OVERSAMPLE")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(4)
            .max(1)
    })
}

/// File (in a collection / shard data directory) recording the dimension of an MRL prefix
/// index. The index width is a property of the stored data: collections created before
/// 4.2.5 (or with `HS_MRL_INDEX=0`) index the full vector and have no marker.
const MRL_INDEX_MARKER: &str = "mrl_index.dim";

/// Prefix width an MRL collection indexes: the first cascade layer's `cutoff_dimension`
/// for a single-component L2 / cosine collection (8 ≤ cutoff < dimension). The graph and its
/// codes then hold only the prefix (cutoff / dimension of the RAM and distance cost) and
/// every search reranks a pool of candidates on the full vectors from the exact store.
/// `HS_MRL_INDEX=0` keeps full-dimension indexes.
pub(crate) fn mrl_index_dimension<M: Metric>(
    schema: &hyperspace_proto::hyperspace::CollectionSchema,
    dimension: usize,
) -> Option<usize> {
    if std::env::var("HS_MRL_INDEX").is_ok_and(|v| matches!(v.trim(), "0" | "false" | "no" | "off"))
    {
        return None;
    }
    if schema.components.len() > 1 || !matches!(M::name(), "l2" | "cosine") {
        return None;
    }
    let cut = schema.cascade_pipeline.first()?.cutoff_dimension as usize;
    (8..dimension).contains(&cut).then_some(cut)
}

/// Resolves the index width of a collection directory: the persisted marker, else the MRL
/// prefix for a brand-new directory (writing the marker), else the full dimension.
pub(crate) fn resolve_index_dim(
    data_dir: &std::path::Path,
    dimension: usize,
    mrl: Option<usize>,
) -> usize {
    let marker = data_dir.join(MRL_INDEX_MARKER);
    if let Some(d) = std::fs::read_to_string(&marker)
        .ok()
        .and_then(|s| s.trim().parse::<usize>().ok())
        .filter(|&d| d > 0 && d <= dimension)
    {
        return d;
    }
    let Some(cut) = mrl else {
        return dimension;
    };
    let has_data = data_dir.join("index.snap").exists()
        || std::fs::read_dir(data_dir).is_ok_and(|entries| {
            entries.flatten().any(|e| {
                let name = e.file_name();
                let name = name.to_string_lossy();
                name.ends_with(".hyp") || name == "memtable"
            })
        });
    if has_data {
        // Existing full-dimension data (pre-4.2.5 MRL collection): keep its layout.
        return dimension;
    }
    match std::fs::write(&marker, cut.to_string()) {
        Ok(()) => cut,
        Err(e) => {
            tracing::warn!(
                "⚠️ Cannot persist the MRL index marker ({e}); indexing the full vector."
            );
            dimension
        }
    }
}

/// First `d` coordinates of `v` (re-normalized for cosine), borrowed when `d` covers `v`.
pub(crate) fn mrl_prefix<M: Metric>(v: &[f64], d: usize) -> Cow<'_, [f64]> {
    if d >= v.len() {
        return Cow::Borrowed(v);
    }
    let mut p = v[..d].to_vec();
    if M::name() == "cosine" {
        let n = p.iter().map(|x| x * x).sum::<f64>().sqrt();
        if n > 1e-12 {
            for x in &mut p {
                *x /= n;
            }
        }
    }
    Cow::Owned(p)
}

/// State of a shard, shared by its public handle and its background tasks.
pub struct ShardCore<M: Metric> {
    pub(crate) name: String,
    pub(crate) node_id: String,
    /// Name of the collection this shard belongs to, when it differs from `name`.
    pub(crate) public_name: OnceLock<String>,
    pub(crate) mem: ArcSwap<Memtable<M>>,
    pub(crate) chunks: ChunkSet,

    pub(crate) wal: tokio::sync::Mutex<Wal>,
    pub(crate) wal_path: PathBuf,
    pub(crate) wal_segment_bytes: u64,
    /// `(internal id, write version)` of points waiting to be linked into the graph.
    pub(crate) index_tx: mpsc::UnboundedSender<(u32, u64)>,
    pub(crate) replication_tx: broadcast::Sender<crate::replication::Event>,
    pub(crate) config: Arc<GlobalConfig>,

    /// Anti-entropy digest: XOR of point hashes per bucket, and over all of them.
    pub(crate) buckets: Vec<AtomicU64>,
    pub(crate) root_hash: AtomicU64,

    pub(crate) data_dir: PathBuf,
    pub(crate) mode: hyperspace_core::QuantizationMode,
    pub(crate) layout: StorageLayout,
    /// Full vector dimension.
    pub(crate) dimension: usize,
    /// Width of the HNSW index: the MRL prefix (`mrl_index_dimension`) or `dimension`.
    pub(crate) index_dim: usize,
    pub(crate) schema: hyperspace_proto::hyperspace::CollectionSchema,
    pub(crate) vector_layout: hyperspace_core::vector::VectorLayout,
    /// Highest logical clock seen, restored on start.
    pub(crate) last_clock: AtomicU64,

    /// Document blobs by user id; on disk only.
    pub(crate) payload_store: ArcSwap<PayloadStore>,
    pub(crate) payload_dir: parking_lot::Mutex<Option<String>>,
    /// Payload files replaced by a compaction, deleted once `state.json` stops using them.
    pub(crate) stale_payloads: parking_lot::Mutex<Vec<PathBuf>>,

    pub(crate) cache: Option<Arc<VectorCache>>,
    pub(crate) write_buffer: crate::write_buffer::WriteBuffer,
    /// Counts every change of a point.
    pub(crate) write_version: AtomicU64,
    /// Max entries of the memtable's raw-vector cache (`HS_RAW_CACHE_MB`).
    pub(crate) raw_vector_cache_cap: usize,
    /// Upserts that move a vector by at most this much keep their graph links.
    pub(crate) fast_upsert_delta: f64,
    /// Limits CPU-bound search tasks to avoid scheduler thrashing.
    pub(crate) search_limiter: Arc<Semaphore>,
    /// Number of shards of the collection this one belongs to (1 = unsharded).
    pub(crate) shard_share: usize,
    pub(crate) auto_calibrate_min: usize,
    /// User-defined graph; unused (empty) in the shards of a sharded collection.
    pub(crate) graph: crate::user_graph::UserGraph,

    /// Held by checkpoint, seal, rebuild and compaction.
    pub(crate) maintenance: tokio::sync::Mutex<()>,
    /// Shared by writers; exclusive while state is captured or swapped.
    pub(crate) write_gate: Arc<tokio::sync::RwLock<()>>,
    /// Something changed since the last checkpoint.
    pub(crate) dirty: AtomicBool,
    /// The collection is being deleted: no more writes to its directory.
    pub(crate) closed: AtomicBool,
    pub(crate) checkpoint_wanted: Arc<Notify>,
    /// Zonal storage: the log is the only persistent copy and is never trimmed.
    pub(crate) wal_only: bool,
    /// Smallest memtable worth sealing (`HS_SEAL_MIN_VECTORS`).
    pub(crate) seal_min_vectors: usize,
    /// RAM budget of the memtable; beyond it the memtable is sealed into a chunk.
    pub(crate) memtable_budget: u64,
    /// Recovery facts for merging a collection-wide log of versions before 4.3.0.
    pub(crate) replayed_deletes: parking_lot::Mutex<HashMap<u32, u64>>,
    pub(crate) loaded_clock: u64,
    /// See `ShardState::log_merged`.
    pub(crate) log_merged: AtomicBool,
    /// Set while such a log is merged: it is kept until a checkpoint contains all of it, so
    /// strict mode need not sync every single entry.
    pub(crate) importing: AtomicBool,
    /// Exclusive lock on `data_dir`, released when the last user of the shard is gone.
    #[allow(dead_code)]
    pub(crate) lock: std::fs::File,
}

/// Public handle of a shard. Dropping it stops the background tasks; anything not yet
/// checkpointed is restored from the log on the next start.
pub struct CollectionImpl<M: Metric> {
    pub(crate) core: Arc<ShardCore<M>>,
    pub(crate) bg_tasks: Vec<JoinHandle<()>>,
}

impl<M: Metric> std::ops::Deref for CollectionImpl<M> {
    type Target = ShardCore<M>;
    fn deref(&self) -> &ShardCore<M> {
        &self.core
    }
}

impl<M: Metric> ShardCore<M> {
    pub(crate) fn shift_l2_sq(a: &[f64], b: &[f64]) -> f64 {
        a.iter()
            .zip(b.iter())
            .map(|(x, y)| {
                let d = x - y;
                d * d
            })
            .sum()
    }

    /// Name used towards clients and replicas.
    pub(crate) fn collection_name(&self) -> &str {
        self.public_name.get().unwrap_or(&self.name)
    }

    /// Graph calls address points by internal id; unknown points map to a node that does
    /// not exist.
    fn node_of(mem: &Memtable<M>, user_id: u32) -> u32 {
        mem.internal(user_id).unwrap_or(u32::MAX)
    }

    pub(crate) fn ensure_open(&self) -> Result<(), String> {
        if self.closed.load(Ordering::Acquire) {
            return Err(format!(
                "Collection '{}' was deleted",
                self.collection_name()
            ));
        }
        Ok(())
    }

    /// Whether the shard has a live point with this id.
    pub(crate) fn contains(&self, user_id: u32) -> bool {
        self.mem.load().internal(user_id).is_some() || self.chunks.holder(user_id).is_some()
    }

    fn chunk_reader(&self) -> ChunkReader<'_> {
        ChunkReader {
            mode: self.mode,
            config: &self.config,
            dimension: self.dimension,
        }
    }

    /// Vector and metadata of a point stored in a chunk.
    #[allow(clippy::type_complexity)]
    pub(crate) fn chunk_point(
        &self,
        user_id: u32,
    ) -> Result<Option<(Vec<f64>, HashMap<String, String>)>, String> {
        let Some(chunk) = self.chunks.holder(user_id) else {
            return Ok(None);
        };
        run_blocking(|| {
            let dir = self.chunks.local_path(&chunk)?;
            self.chunk_reader().point::<M>(&chunk, &dir, user_id)
        })
    }

    /// Up to `limit` points stored in chunks, skipping `offset` and those `keep` rejects.
    #[allow(clippy::type_complexity)]
    pub(crate) fn chunk_points(
        &self,
        limit: usize,
        offset: usize,
        keep: impl Fn(u32) -> bool,
    ) -> Result<Vec<(u32, Vec<f64>, HashMap<String, String>)>, String> {
        let mut out = Vec::new();
        let mut position = 0usize;
        for chunk in self.chunks.all().iter() {
            if out.len() >= limit {
                break;
            }
            let points = run_blocking(|| {
                let dir = self.chunks.local_path(chunk)?;
                self.chunk_reader().points::<M>(chunk, &dir, |id| {
                    if !keep(id) {
                        return false;
                    }
                    position += 1;
                    position > offset && position - offset <= limit
                })
            })?;
            out.extend(points);
        }
        Ok(out)
    }

    fn meta_numeric_value(meta: &HashMap<String, String>, key: &str) -> Option<f64> {
        if let Some(raw) = meta.get(key) {
            return raw.parse::<f64>().ok();
        }
        let typed_key = format!("__hs_typed__{key}");
        let raw_typed = meta.get(&typed_key)?;
        let parsed = serde_json::from_str::<serde_json::Value>(raw_typed).ok()?;
        parsed.get("v")?.as_f64()
    }

    pub(crate) fn matches_vacuum_filter(
        meta: &HashMap<String, String>,
        filter: &VacuumFilterQuery,
    ) -> bool {
        let Some(current) = Self::meta_numeric_value(meta, &filter.key) else {
            return false;
        };
        match filter.op {
            VacuumFilterOp::Lt => current < filter.value,
            VacuumFilterOp::Lte => current <= filter.value,
            VacuumFilterOp::Gt => current > filter.value,
            VacuumFilterOp::Gte => current >= filter.value,
            VacuumFilterOp::Eq => (current - filter.value).abs() <= 1e-12,
            VacuumFilterOp::Ne => (current - filter.value).abs() > 1e-12,
        }
    }

    /// The vector the HNSW index sees: the first `index_dim` coordinates (MRL prefix index,
    /// re-normalized for cosine), or `v` itself for a full-dimension index.
    #[inline]
    pub(crate) fn index_view<'a>(&self, v: &'a [f64]) -> Cow<'a, [f64]> {
        mrl_prefix::<M>(v, self.index_dim)
    }

    pub(crate) fn normalize_if_cosine(vector: &[f64]) -> Cow<'_, [f64]> {
        if M::name() != "cosine" {
            return Cow::Borrowed(vector);
        }

        let norm_sq: f64 = vector.iter().map(|x| x * x).sum();
        // If already unit length (within epsilon) or zero, return as is to save allocation
        if (norm_sq - 1.0).abs() < 1e-9 || norm_sq <= 1e-18 {
            return Cow::Borrowed(vector);
        }

        let inv_norm = 1.0 / norm_sq.sqrt();
        let normalized: Vec<f64> = vector.iter().map(|x| x * inv_norm).collect();
        Cow::Owned(normalized)
    }
}

impl<M: Metric> CollectionImpl<M> {
    /// State of the result cache, when this shard has one.
    pub(crate) fn cache_info(&self) -> Option<hyperspace_cache::CacheStats> {
        self.cache.as_ref().map(|cache| cache.stats())
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn new(
        name: String,
        node_id: String,
        data_dir: std::path::PathBuf,
        wal_path: std::path::PathBuf,
        mode: hyperspace_core::QuantizationMode,
        replication_tx: broadcast::Sender<crate::replication::Event>,
        dimension: usize,
        schema: hyperspace_proto::hyperspace::CollectionSchema,
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        Self::new_shard(
            name,
            node_id,
            data_dir,
            wal_path,
            mode,
            replication_tx,
            dimension,
            schema,
            1,
        )
        .await
    }
}

#[async_trait::async_trait]
impl<M: Metric> Collection for CollectionImpl<M> {
    fn name(&self) -> &str {
        self.core.collection_name()
    }

    fn last_clock(&self) -> u64 {
        self.last_clock.load(Ordering::Acquire)
    }

    fn metric_name(&self) -> &'static str {
        M::name()
    }

    fn state_hash(&self) -> u64 {
        self.root_hash.load(Ordering::Relaxed)
    }

    fn quantization_mode(&self) -> hyperspace_core::QuantizationMode {
        self.mode
    }

    fn graph_stats(&self) -> (usize, usize, usize) {
        self.graph.stats()
    }

    fn get_usage(&self) -> hyperspace_core::CollectionUsage {
        let disk_usage = self.disk_usage();
        // Chunk vectors are paged in on demand and not counted.
        let count = self.mem.load().index.count();
        // In-RAM codes cover the indexed width (the MRL prefix for MRL collections).
        let dim = self.index_dim;
        let vector_bytes_per_doc: u64 = match self.mode {
            // Hybrid code layouts (exact head + coded tail): the storage slot size.
            _ if M::name() == "hybrid" && self.mode != hyperspace_core::QuantizationMode::None => {
                chunk_searcher::storage_element_size::<M>(self.mode, dim, self.layout.storage_f32)
                    as u64
            }
            hyperspace_core::QuantizationMode::RaBitQ => {
                hyperspace_core::rabitq::code_size(dim) as u64
            }
            hyperspace_core::QuantizationMode::RaBitQ4 => {
                hyperspace_core::rabitq::code_size_bits(dim, 4) as u64
            }
            hyperspace_core::QuantizationMode::RaBitQ2 => {
                hyperspace_core::rabitq::code_size_bits(dim, 2) as u64
            }
            hyperspace_core::QuantizationMode::PQ4 => {
                hyperspace_core::pq4::code_size(hyperspace_core::pq4::default_num_subvectors(dim))
                    as u64
            }
            hyperspace_core::QuantizationMode::None => dim as u64 * 8,
            hyperspace_core::QuantizationMode::ScalarI8 => dim as u64,
            hyperspace_core::QuantizationMode::Binary => (dim as u64).div_ceil(8),
            hyperspace_core::QuantizationMode::AsymmetricHybrid801 => {
                if dim == 801 {
                    33 * 4 + 768
                } else {
                    dim as u64
                }
            }
            hyperspace_core::QuantizationMode::AsymmetricHybridLowBit => {
                if dim >= 33 {
                    let euc = dim as u64 - 33;
                    33 * 4 + euc.div_ceil(2) + euc.div_ceil(16) * 4
                } else {
                    dim as u64
                }
            }
            hyperspace_core::QuantizationMode::AsymmetricHybridExtreme => {
                if dim >= 33 {
                    let euc = dim as u64 - 33;
                    33 * 4 + 4 + euc.div_ceil(8)
                } else {
                    dim as u64
                }
            }
            hyperspace_core::QuantizationMode::ScalarI4 => {
                let head_dim = if dim == 801 && self.metric_name() == "hybrid" {
                    33
                } else {
                    0
                };
                let tail_dim = (dim as u64).saturating_sub(head_dim as u64);
                let num_blocks = tail_dim.div_ceil(16);
                head_dim as u64 * 4 + tail_dim.div_ceil(2) + num_blocks * 4
            }
            hyperspace_core::QuantizationMode::Turbo => {
                let head_dim = if dim == 801 && self.metric_name() == "hybrid" {
                    33
                } else {
                    0
                };
                let tail_dim = (dim as u64).saturating_sub(head_dim as u64);
                head_dim as u64 * 4 + tail_dim.div_ceil(2) + 4
            }
            hyperspace_core::QuantizationMode::Ternary => {
                let head_dim = if dim == 801 && self.metric_name() == "hybrid" {
                    33
                } else {
                    0
                };
                let tail_dim = (dim as u64).saturating_sub(head_dim as u64);
                head_dim as u64 * 4 + 2 * tail_dim.div_ceil(8) + 8
            }
            hyperspace_core::QuantizationMode::ProductQuantization
            | hyperspace_core::QuantizationMode::OPQ => {
                hyperspace_core::pq::default_num_subvectors(dim) as u64
            }
        };

        // Estimate RAM: Vectors + Graph Topology (approx M neighbors per node * 4 bytes)
        let m = self.config.get_m();
        let graph_ram = count as u64 * m as u64 * 4;
        let vector_ram = count as u64 * vector_bytes_per_doc;

        hyperspace_core::CollectionUsage {
            disk_usage_bytes: disk_usage,
            ram_usage_bytes: graph_ram + vector_ram,
            active_indexing_tasks: self.config.active_indexing.load(Ordering::Relaxed),
        }
    }

    fn update_config(&self, update: hyperspace_core::CollectionConfigUpdate) -> Result<(), String> {
        if let Some(ef_s) = update.ef_search {
            self.config.set_ef_search(ef_s);
        }
        if let Some(ef_c) = update.ef_construction {
            self.config.set_ef_construction(ef_c);
        }
        if let Some(m) = update.m {
            self.config.set_m(m);
        }
        Ok(())
    }

    fn get_hnsw_config(&self) -> hyperspace_core::HnswConfig {
        hyperspace_core::HnswConfig {
            ef_search: self.config.get_ef_search(),
            ef_construction: self.config.get_ef_construction(),
            m: self.config.get_m(),
        }
    }

    fn buckets(&self) -> Vec<u64> {
        self.buckets
            .iter()
            .map(|b| b.load(Ordering::Relaxed))
            .collect()
    }

    fn write_buffer_size(&self) -> usize {
        self.write_buffer.size()
    }

    async fn back_up(&self, dir: &std::path::Path) -> Result<usize, String> {
        self.core.back_up(dir).await
    }

    async fn create_snapshot(&self) -> Result<(), String> {
        self.core.checkpoint(true).await.map(|_| ())
    }

    async fn insert(
        &self,
        vector: &[f64],
        id: u32,
        metadata: HashMap<String, String>,
        clock: u64,
        durability: hyperspace_core::Durability,
    ) -> Result<(), String> {
        let point = self.prepare(id, vector, metadata)?;
        self.write_points(vec![point], clock, durability).await
    }

    async fn insert_batch(
        &self,
        vectors: Vec<(Vec<f64>, u32, HashMap<String, String>)>,
        clock: u64,
        durability: hyperspace_core::Durability,
    ) -> Result<(), String> {
        let points = vectors
            .iter()
            .map(|(v, id, meta)| self.prepare(*id, v, meta.clone()))
            .collect::<Result<Vec<_>, _>>()?;
        self.write_points(points, clock, durability).await
    }

    async fn delete(&self, id: u32) -> Result<(), String> {
        self.delete_points(&[id]).await
    }

    fn point_ids(&self) -> Vec<u32> {
        // Memtable first: a point sealed in between is then seen in its chunk.
        let mem = self.mem.load_full();
        let mut ids: Vec<u32> = mem.id_map.iter().map(|e| *e.key()).collect();
        for chunk in self.chunks.all().iter() {
            let live = chunk.live.read();
            ids.extend(live.iter().filter(|id| mem.internal(*id).is_none()));
        }
        ids
    }

    async fn close(&self) {
        let _maintenance = self.maintenance.lock().await;
        let _gate = self.write_gate.write().await;
        self.closed.store(true, Ordering::Release);
    }

    async fn search(
        &self,
        query: &[f64],
        filters: &HashMap<String, String>,
        complex_filters: &[FilterExpr],
        params: &SearchParams,
    ) -> Result<Vec<SearchResult>, String> {
        self.search_points(query, filters, complex_filters, params)
            .await
    }

    async fn optimize(&self) -> Result<(), String> {
        self.core.rebuild().await
    }

    async fn optimize_with_filter(&self, filter: Option<VacuumFilterQuery>) -> Result<(), String> {
        if let Some(filter) = filter {
            // Ordinary deletes: logged, replicated and effective in chunks too.
            let ids = self.core.matching_ids(filter).await?;
            for batch in ids.chunks(1_000) {
                self.delete_points(batch).await?;
            }
        }
        self.core.rebuild().await
    }

    fn count(&self) -> usize {
        self.mem.load().len() + self.chunks.live_count()
    }

    fn dimension(&self) -> usize {
        self.dimension
    }

    fn index_dimension(&self) -> usize {
        self.index_dim
    }

    /// Peek/scroll return the stored (exact) vector, never the quantized index code: with
    /// `extreme`/binary quantization the index only keeps a 1-bit code per dimension.
    fn peek(&self, limit: usize, offset: usize) -> Vec<(u32, Vec<f64>, HashMap<String, String>)> {
        let mem = self.mem.load_full();
        let payload = self.payload_store.load_full();
        let nodes = mem.index.count_nodes() as u32;
        let mut out: Vec<_> = (0..nodes)
            .rev()
            .filter_map(|internal| Some((internal, mem.reverse.get(internal)?)))
            .skip(offset)
            .take(limit)
            .map(|(internal, user)| {
                (
                    user,
                    mem.vector(internal, &payload),
                    mem.index.metadata_by_id(internal),
                )
            })
            .collect();
        if out.len() < limit && !self.chunks.is_empty() {
            let offset = offset.saturating_sub(mem.len());
            match self.chunk_points(limit - out.len(), offset, |id| mem.internal(id).is_none()) {
                Ok(points) => out.extend(points),
                Err(e) => tracing::error!("[{}] cannot list chunk points: {e}", self.name),
            }
        }
        out
    }

    fn peek_buckets(
        &self,
        bucket_indices: &[u32],
    ) -> Vec<(u32, Vec<f64>, HashMap<String, String>)> {
        let wanted: std::collections::HashSet<usize> =
            bucket_indices.iter().map(|b| *b as usize).collect();
        let keep = |id: u32| wanted.contains(&crate::sync::CollectionDigest::get_bucket_index(id));
        let mem = self.mem.load_full();
        let payload = self.payload_store.load_full();
        let mut out: Vec<_> = mem
            .id_map
            .iter()
            .filter(|e| keep(*e.key()))
            .map(|e| {
                (
                    *e.key(),
                    mem.vector(*e.value(), &payload),
                    mem.index.metadata_by_id(*e.value()),
                )
            })
            .collect();
        match self.chunk_points(usize::MAX, 0, |id| keep(id) && mem.internal(id).is_none()) {
            Ok(points) => out.extend(points),
            Err(e) => tracing::error!("[{}] cannot list chunk points: {e}", self.name),
        }
        out
    }

    fn get_points(&self, ids: &[u32]) -> Vec<(u32, Vec<f64>, HashMap<String, String>)> {
        let mem = self.mem.load_full();
        let payload = self.payload_store.load_full();
        let mut out = Vec::with_capacity(ids.len());
        for &id in ids {
            if let Some(internal) = mem.internal(id) {
                out.push((
                    id,
                    mem.vector(internal, &payload),
                    mem.index.metadata_by_id(internal),
                ));
                continue;
            }
            match self.chunk_point(id) {
                Ok(Some((vector, metadata))) => out.push((id, vector, metadata)),
                Ok(None) => {}
                Err(e) => tracing::error!("[{}] cannot read point {id}: {e}", self.name),
            }
        }
        out
    }

    fn needs_calibration(&self) -> bool {
        self.mem.load().index.needs_calibration()
    }

    fn queue_size(&self) -> u64 {
        // Return only the active indexing queue size.
        // WAL pending and flushing counts are internal LSM state and don't
        // necessarily indicate "pending indexing" from a user/search perspective.
        // A due beam re-measurement counts as pending work, so callers that wait for the
        // queue to drain (benchmarks, readiness checks) search with the tuned beam.
        self.config.get_queue_size() + u64::from(ef_tuning_due(&self.mem.load().index))
    }

    fn graph_neighbors(&self, id: u32, layer: usize, limit: usize) -> Result<Vec<u32>, String> {
        if self.graph.is_active() {
            let linked = self.graph.neighbors(id, limit);
            if !linked.is_empty() {
                return Ok(linked);
            }
        }
        let mem = self.mem.load_full();
        let neighbors = mem
            .index
            .graph_neighbors(ShardCore::node_of(&mem, id), layer, limit)?;
        Ok(neighbors
            .into_iter()
            .filter_map(|n| mem.reverse.get(n))
            .collect())
    }

    fn graph_neighbor_distances(
        &self,
        source_id: u32,
        neighbor_ids: &[u32],
    ) -> Result<Vec<f64>, String> {
        let mut ids = Vec::with_capacity(1 + neighbor_ids.len());
        ids.push(source_id);
        ids.extend_from_slice(neighbor_ids);
        let points: HashMap<u32, Vec<f64>> = self
            .get_points(&ids)
            .into_iter()
            .map(|(id, v, _)| (id, v))
            .collect();
        let source = points
            .get(&source_id)
            .ok_or_else(|| format!("Point {source_id} not found"))?;
        Ok(neighbor_ids
            .iter()
            .map(|id| points.get(id).map_or(f64::MAX, |v| M::distance(source, v)))
            .collect())
    }

    fn graph_traverse(
        &self,
        start_id: u32,
        layer: usize,
        max_depth: usize,
        max_nodes: usize,
        breadth_limit: usize,
    ) -> Result<Vec<u32>, String> {
        if self.graph.is_active() {
            let reached = self.graph.traverse(start_id, max_depth, max_nodes);
            if !reached.is_empty() {
                return Ok(reached);
            }
        }
        let mem = self.mem.load_full();
        let traversed = mem.index.graph_traverse(
            ShardCore::node_of(&mem, start_id),
            layer,
            max_depth,
            max_nodes,
            breadth_limit,
        )?;
        Ok(traversed
            .into_iter()
            .filter_map(|n| mem.reverse.get(n))
            .collect())
    }

    fn graph_clusters(
        &self,
        layer: usize,
        min_cluster_size: usize,
        max_clusters: usize,
        max_nodes: usize,
    ) -> Result<Vec<Vec<u32>>, String> {
        let mem = self.mem.load_full();
        let points = self.peek(max_nodes.max(1), 0);
        if points.len() >= min_cluster_size.max(2) {
            let vectors: Vec<Vec<f64>> = points.iter().map(|(_, v, _)| v.clone()).collect();
            let user_ids: Vec<u32> = points.iter().map(|(id, _, _)| *id).collect();

            let max_leaf_size = (points.len() / max_clusters.max(1))
                .max(min_cluster_size)
                .max(2);
            if let Some(clustered) =
                hyperspace_clustering::hierarchical_cluster_f64(&vectors, max_leaf_size)
            {
                let mut res: Vec<Vec<u32>> = Vec::new();
                for (_centroid, member_indices) in clustered {
                    if member_indices.len() >= min_cluster_size {
                        let members: Vec<u32> = member_indices
                            .into_iter()
                            .map(|idx| user_ids[idx])
                            .collect();
                        res.push(members);
                    }
                }
                if !res.is_empty() {
                    res.sort_by_key(|a| std::cmp::Reverse(a.len()));
                    res.truncate(max_clusters);
                    return Ok(res);
                }
            }
        }

        let clusters =
            mem.index
                .graph_connected_components(layer, min_cluster_size, max_clusters, max_nodes);
        Ok(clusters
            .into_iter()
            .map(|c| c.into_iter().filter_map(|n| mem.reverse.get(n)).collect())
            .collect())
    }

    fn graph_link(
        &self,
        source_id: u32,
        target_id: u32,
        relation: u16,
        weight: f32,
    ) -> Result<(), String> {
        run_blocking(|| self.graph.link(&[(source_id, target_id, relation, weight)]))
    }

    fn graph_link_batch(&self, edges: &[(u32, u32, u16, f32)]) -> Result<usize, String> {
        run_blocking(|| self.graph.link(edges))?;
        Ok(edges.len())
    }

    fn graph_unlink(&self, source_id: u32, target_id: u32, relation: u16) -> Result<bool, String> {
        run_blocking(|| self.graph.unlink(source_id, target_id, relation))
    }

    fn graph_edges(&self) -> Vec<(u32, u32, u16, f32)> {
        self.graph.edges()
    }

    fn graph_edges_of(&self, id: u32) -> Vec<(u32, u32, u16, f32)> {
        self.graph.edges_of(id)
    }

    fn graph_induce_from_metadata(
        &self,
        rules: &[hyperspace_core::graph::MetadataInductionRule],
    ) -> Result<usize, String> {
        let points = self
            .peek(self.count(), 0)
            .into_iter()
            .map(|(id, _, meta)| (id, meta));
        run_blocking(|| self.graph.induce(points, rules))
    }

    async fn compact_semantic_chunks(&self, target_partitions: usize) -> Result<String, String> {
        self.core.compact_semantic(target_partitions).await
    }

    fn evaluate_trust_score(&self, trajectory_ids: &[u32]) -> Result<f64, String> {
        if trajectory_ids.len() < 3 {
            return Err("Trust scoring requires a trajectory of at least 3 nodes".into());
        }

        let mut vectors = Vec::new();
        for &id in trajectory_ids {
            let pts = self.get_points(&[id]);
            if pts.is_empty() {
                return Err(format!("Node {id} not found"));
            }
            vectors.push(pts[0].1.clone());
        }

        let attractor = &vectors[vectors.len() - 1];
        let mut v_diff_sum = 0.0;

        for i in 0..vectors.len() - 1 {
            let v_t0 = M::distance(&vectors[i], attractor);
            let v_t1 = M::distance(&vectors[i + 1], attractor);
            v_diff_sum += v_t1 - v_t0;
        }

        let avg_change = v_diff_sum / (vectors.len() - 1) as f64;

        // Negative average change indicates convergence to the target.
        let score = 1.0 / (1.0 + avg_change.max(0.0).exp());
        Ok(score)
    }

    fn metadata_by_id(&self, id: u32) -> HashMap<String, String> {
        let mem = self.mem.load();
        if let Some(internal) = mem.internal(id) {
            return mem.index.metadata_by_id(internal);
        }
        match self.chunk_point(id) {
            Ok(point) => point.map(|(_, meta)| meta).unwrap_or_default(),
            Err(e) => {
                tracing::error!("[{}] cannot read point {id}: {e}", self.name);
                HashMap::new()
            }
        }
    }

    async fn update_payload(
        &self,
        id: u32,
        patch: std::collections::HashMap<String, String>,
    ) -> Result<(), String> {
        self.patch_point(id, patch).await
    }

    /// Write a heavy payload blob to the disk-only Payload Layer.
    /// Called AFTER a successful insert(). The blob is zstd-compressed before
    /// touching disk. ZERO bytes of payload content are kept in RAM after return.
    async fn insert_payload(&self, id: u32, payload: Vec<u8>) -> Result<(), String> {
        self.insert_payload_batch(vec![(id, payload)]).await
    }

    /// Write batch of heavy payload blobs to the disk-only Payload Layer.
    async fn insert_payload_batch(&self, entries: Vec<(u32, Vec<u8>)>) -> Result<(), String> {
        // Held until the write is done: a payload compaction swaps the store.
        let gate = Arc::clone(&self.write_gate).read_owned().await;
        self.ensure_open()?;
        let strict = self.wal.lock().await.is_strict();
        let store = self.payload_store.load_full();
        self.dirty.store(true, Ordering::Release);
        let events = self.replication_tx.clone();
        let collection = self.collection_name().to_string();
        tokio::task::spawn_blocking(move || {
            let _gate = gate;
            store
                .insert_batch(&entries)
                .and_then(|()| if strict { store.sync() } else { Ok(()) })
                .map_err(|e| format!("Payload write failed: {e}"))?;
            if events.receiver_count() > 0 {
                let _ = events.send(crate::replication::Event::Payloads {
                    collection,
                    entries,
                });
            }
            Ok(())
        })
        .await
        .map_err(|e| format!("Payload task failed: {e}"))?
    }

    /// Fetch decompressed payloads for final Top-K IDs via lazy disk I/O.
    /// Each ID is read concurrently on the blocking thread pool. Zero disk I/O
    /// for IDs with no stored payload (returns None at that index).
    async fn fetch_payloads(&self, ids: &[u32]) -> Vec<Option<Vec<u8>>> {
        PayloadStore::fetch_many(self.payload_store.load_full(), ids).await
    }

    fn cache_stats(&self) -> Result<String, String> {
        let stats = self.cache_info().ok_or("Cache not enabled")?;
        serde_json::to_string(&stats).map_err(|e| e.to_string())
    }

    fn cache_clear(&self) -> Result<(), String> {
        if let Some(ref cache) = self.cache {
            cache.clear();
            Ok(())
        } else {
            Err("Cache not enabled".to_string())
        }
    }

    fn cache_update_config(
        &self,
        policy: String,
        ann_threshold: Option<f64>,
    ) -> Result<(), String> {
        if let Some(ref cache) = self.cache {
            let policy_parsed = match policy.to_lowercase().as_str() {
                "lru" => hyperspace_cache::EvictionPolicy::Lru,
                "lfu" => hyperspace_cache::EvictionPolicy::Lfu,
                "ttl" => hyperspace_cache::EvictionPolicy::Ttl,
                _ => return Err("Invalid policy".to_string()),
            };
            cache.update_config(policy_parsed, ann_threshold);
            Ok(())
        } else {
            Err("Cache not enabled".to_string())
        }
    }

    async fn reconsolidate(
        &self,
        target_vector: &[f64],
        learning_rate: f64,
    ) -> Result<usize, String> {
        /// Points moved per call, nearest first.
        const MAX_POINTS: usize = 512;
        if !learning_rate.is_finite() || learning_rate <= 0.0 || learning_rate > 1.0 {
            return Err(format!(
                "learning_rate must be in (0.0, 1.0], got {learning_rate}"
            ));
        }
        let target = self
            .prepare(0, target_vector, HashMap::new())?
            .vector
            .into_owned();
        let core = Arc::clone(&self.core);
        let search_target = target.clone();
        let nearest = tokio::task::spawn_blocking(move || -> Result<Vec<u32>, String> {
            let params = SearchParams {
                top_k: MAX_POINTS,
                ef_search: MAX_POINTS,
                ..Default::default()
            };
            let none = HashMap::new();
            let mem = core.mem.load_full();
            let mut hits: Vec<(u32, f64)> = mem
                .index
                .search(&core.index_view(&search_target), &none, &[], &params)
                .into_iter()
                .filter_map(|(i, d)| Some((mem.reverse.get(i)?, d)))
                .collect();
            let routed = core.chunks.route(&search_target, env_chunk_probe_k());
            hits.extend(
                core.chunk_reader()
                    .search_all::<M>(
                        &core.chunks,
                        &routed,
                        &search_target,
                        &none,
                        &[],
                        &params,
                        false,
                    )?
                    .into_iter()
                    .map(|h| (h.user_id, h.distance)),
            );
            hits.sort_by(|a, b| a.1.total_cmp(&b.1));
            hits.truncate(MAX_POINTS);
            Ok(hits.into_iter().map(|(id, _)| id).collect())
        })
        .await
        .map_err(|e| format!("Reconsolidation task failed: {e}"))??;

        let recon = hyperspace_core::optim::MemoryReconsolidator::new(learning_rate);
        let mut moved = Vec::with_capacity(nearest.len());
        for (id, mut coords, metadata) in self.get_points(&nearest) {
            match M::name() {
                "poincare" => {
                    recon.step_towards_poincare_inplace(&mut coords, &target);
                }
                "cosine" => {
                    for (c, &t) in coords.iter_mut().zip(target.iter()) {
                        *c += learning_rate * (t - *c);
                    }
                    let norm = coords.iter().map(|x| x * x).sum::<f64>().sqrt();
                    if norm > 1e-12 {
                        for c in &mut coords {
                            *c /= norm;
                        }
                    }
                }
                "lorentz" => {
                    for i in 1..coords.len() {
                        coords[i] += learning_rate * (target[i] - coords[i]);
                    }
                    let sp_sq: f64 = coords[1..].iter().map(|x| x * x).sum();
                    coords[0] = (1.0f64 + sp_sq).sqrt();
                }
                _ => {
                    for (c, &t) in coords.iter_mut().zip(target.iter()) {
                        *c += learning_rate * (t - *c);
                    }
                }
            }

            moved.push((coords, id, metadata));
        }
        let count = moved.len();
        // The regular write path: logged, replicated, exact copies and caches updated.
        let clock = self.last_clock.load(Ordering::Acquire) + 1;
        self.insert_batch(moved, clock, hyperspace_core::Durability::Default)
            .await?;
        Ok(count)
    }
}

impl<M: Metric> Drop for CollectionImpl<M> {
    fn drop(&mut self) {
        // The indexer ends when its queue closes with the core.
        for task in &self.bg_tasks {
            task.abort();
        }
    }
}

#[cfg(test)]
mod mrl_index_tests;
