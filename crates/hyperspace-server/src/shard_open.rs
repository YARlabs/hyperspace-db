//! Opening a shard: configuration, recovery and background tasks.

use crate::collection::{mrl_index_dimension, resolve_index_dim, CollectionImpl, ShardCore};
use crate::memtable::StorageLayout;
use crate::shard_storage::{recover, RecoverParams, Recovered};
use crate::tuning::{
    calibration_due, env_auto_calibrate_min, maybe_auto_calibrate, raw_cache_capacity,
    spawn_ef_tuner,
};
use crate::user_graph::UserGraph;
use arc_swap::ArcSwap;
use hyperspace_cache::VectorCache;
use hyperspace_core::{GlobalConfig, Metric, QuantizationMode, StorageMode};
use hyperspace_proto::hyperspace::CollectionSchema;
use hyperspace_store::wal::WalSyncMode;
use hyperspace_store::DEFAULT_ZSTD_LEVEL;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, OnceLock, Weak};
use std::time::{Duration, Instant};
use tokio::sync::{broadcast, mpsc, Notify, Semaphore};
use tokio::task::JoinHandle;

type OpenError = Box<dyn std::error::Error + Send + Sync>;

fn env_parse<T: std::str::FromStr>(key: &str) -> Option<T> {
    std::env::var(key).ok()?.trim().parse().ok()
}

fn index_config() -> Arc<GlobalConfig> {
    let config = Arc::new(GlobalConfig::new());
    let gossip_env = std::env::var("HS_GOSSIP_ENABLED").is_ok_and(|v| v.to_lowercase() == "true");
    let anisotropic_env =
        std::env::var("HS_ANISOTROPIC_REFINEMENT").map_or(true, |v| v.to_lowercase() != "false");

    config.set_gossip_enabled(gossip_env);
    config.set_anisotropic_enabled(anisotropic_env);

    let ef_cons_env = std::env::var("HS_HNSW_EF_CONSTRUCT")
        .unwrap_or_else(|_| "100".to_string())
        .parse()
        .unwrap_or(100);
    // RECALL FIX #1: Default ef_search raised from 10 → 64.
    // ef=10 is catastrophically low for HNSW on any real dataset.
    // The HNSW beam barely explores the graph at ef=10; recall collapses.
    // 64 is the VectorDBBench baseline (ef_search = max(64, top_k * 4)).
    // Default 100: the same beam the gRPC / HTTP layers used before per-request
    // `ef_search` existed, so a request without `ef_search` keeps its recall.
    let ef_search_env = std::env::var("HS_HNSW_EF_SEARCH")
        .unwrap_or_else(|_| "100".to_string())
        .parse()
        .unwrap_or(100);
    let m_env = std::env::var("HS_HNSW_M")
        .unwrap_or_else(|_| "16".to_string())
        .parse()
        .unwrap_or(16);

    config.set_ef_construction(ef_cons_env);
    config.set_ef_search(ef_search_env);
    config.set_m(m_env);

    let bm25_method = std::env::var("HS_BM25_METHOD")
        .unwrap_or_else(|_| "bm25plus".to_string())
        .to_lowercase();
    let method = match bm25_method.as_str() {
        "robertson" => hyperspace_core::bm25::Bm25Method::Robertson,
        "lucene" => hyperspace_core::bm25::Bm25Method::Lucene,
        "atire" => hyperspace_core::bm25::Bm25Method::Atire,
        "bm25l" => hyperspace_core::bm25::Bm25Method::Bm25l,
        _ => hyperspace_core::bm25::Bm25Method::Bm25Plus,
    };
    let k1 = std::env::var("HS_BM25_K1")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1.2);
    let b = std::env::var("HS_BM25_B")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.75);
    let delta = std::env::var("HS_BM25_DELTA")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.5);
    let language = std::env::var("HS_BM25_LANGUAGE").unwrap_or_else(|_| "english".to_string());
    let ngrams = std::env::var("HS_BM25_NGRAMS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1);
    let fusion_method = std::env::var("HS_FUSION_METHOD")
        .unwrap_or_else(|_| "rrf".to_string())
        .to_lowercase();
    config.set_fusion_method(fusion_method);

    config.set_bm25_params(hyperspace_core::bm25::Bm25Params {
        method,
        k1,
        b,
        delta,
        language,
        ngrams,
    });

    config
}

fn vector_layout(
    schema: &CollectionSchema,
    mode: QuantizationMode,
) -> hyperspace_core::vector::VectorLayout {
    let mut components = Vec::new();
    let mut offset = 0;
    for c in &schema.components {
        components.push(hyperspace_core::vector::VectorComponentLayout {
            name: c.name.clone(),
            metric: c.metric.clone(),
            dimension: c.full_dimension as usize,
            weight: c.weight,
            offset,
        });
        offset += c.full_dimension as usize;
    }

    hyperspace_core::vector::VectorLayout {
        dimension: offset,
        bytes_per_element: 8, // f64
        is_quantized: mode != hyperspace_core::QuantizationMode::None,
        components,
    }
}

fn sync_mode() -> WalSyncMode {
    match std::env::var("HYPERSPACE_WAL_SYNC_MODE")
        .unwrap_or_default()
        .to_lowercase()
        .as_str()
    {
        "strict" | "fsync" => WalSyncMode::Strict,
        "batch" => WalSyncMode::Batch,
        _ => WalSyncMode::Async,
    }
}

/// Whether acknowledged writes must be on disk (`HYPERSPACE_WAL_SYNC_MODE=strict`).
pub(crate) fn strict_wal() -> bool {
    sync_mode() == WalSyncMode::Strict
}

fn storage_mode() -> StorageMode {
    match std::env::var("HS_MODE")
        .unwrap_or_default()
        .to_lowercase()
        .as_str()
    {
        "performance" => StorageMode::Performance,
        _ => StorageMode::Tiered,
    }
}

/// Bytes a shard's memtable may use before it is sealed into a chunk.
fn memtable_budget(mode: StorageMode, shard_share: usize) -> u64 {
    let total = env_parse::<u64>("HS_MAX_RAM_GB").map_or_else(
        || {
            let mut sys = sysinfo::System::new();
            sys.refresh_memory();
            let ram = hyperspace_store::cgroup_memory_limit()
                .map_or(sys.total_memory(), |limit| limit.min(sys.total_memory()));
            ram / 100 * 70
        },
        |gb| gb * 1024 * 1024 * 1024,
    );
    let share = total / shard_share as u64;
    match mode {
        StorageMode::Performance => share,
        // Leaves room for loaded chunks, metadata and the rest of the process.
        StorageMode::Tiered => share / 2,
    }
}

/// Takes the directory lock. Another process (or a previous instance of this collection
/// that is still finishing a checkpoint) would corrupt the files.
fn lock_dir(dir: &Path) -> Result<std::fs::File, String> {
    let path = dir.join(".lock");
    let file = std::fs::File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)
        .map_err(|e| format!("Cannot open {}: {e}", path.display()))?;
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(file),
            Err(std::fs::TryLockError::WouldBlock) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(std::fs::TryLockError::WouldBlock) => {
                return Err(format!(
                    "{} is in use by another HyperspaceDB process",
                    dir.display()
                ))
            }
            Err(std::fs::TryLockError::Error(e)) => {
                return Err(format!("Cannot lock {}: {e}", path.display()))
            }
        }
    }
}

fn open_cache<M: Metric>(
    name: &str,
    dimension: usize,
    shard_share: usize,
) -> Option<Arc<VectorCache>> {
    if std::env::var("HYPERSPACE_CACHE_ENABLED").map_or(true, |v| v.to_lowercase() != "false") {
        // Collection-wide capacity, split across the shards of a sharded collection.
        let l1_capacity = std::env::var("HYPERSPACE_CACHE_L1_CAPACITY")
            .ok()
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(10000)
            .div_ceil(shard_share)
            .max(1);

        let eviction_policy = match std::env::var("HYPERSPACE_CACHE_EVICTION_POLICY")
            .unwrap_or_default()
            .to_lowercase()
            .as_str()
        {
            "lfu" => hyperspace_cache::EvictionPolicy::Lfu,
            "ttl" => hyperspace_cache::EvictionPolicy::Ttl,
            _ => hyperspace_cache::EvictionPolicy::Lru,
        };

        let ann_threshold = std::env::var("HYPERSPACE_CACHE_ANN_THRESHOLD")
            .ok()
            .and_then(|s| s.parse::<f64>().ok());

        let ann_rebuild_batch = std::env::var("HYPERSPACE_CACHE_REBUILD_BATCH")
            .ok()
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(100);

        let cache_metric = match M::name() {
            "cosine" => hyperspace_cache::CacheMetricType::Cosine,
            "poincare" => hyperspace_cache::CacheMetricType::Poincare,
            "lorentz" => hyperspace_cache::CacheMetricType::Lorentz,
            "hybrid" => hyperspace_cache::CacheMetricType::Hybrid {
                lorentz_weight: 1.0,
                l2_weight: 1.0,
            },
            _ => hyperspace_cache::CacheMetricType::L2,
        };

        let cache_config = hyperspace_cache::CacheConfig {
            l1_capacity,
            eviction_policy,
            ann_threshold,
            ann_rebuild_batch,
            collection_name: name.to_string(),
            dimension,
            metric: cache_metric,
        };

        let c = Arc::new(VectorCache::new(cache_config));
        c.start_background_tasks();
        Some(c)
    } else {
        None
    }
}

impl<M: Metric> CollectionImpl<M> {
    /// Opens one of `shard_share` shards of a collection: collection-wide memory budgets
    /// (hot-tier cache, raw-vector cache, memtable) are split across shards.
    #[allow(clippy::too_many_arguments)]
    pub async fn new_shard(
        name: String,
        node_id: String,
        data_dir: PathBuf,
        wal_path: PathBuf,
        mode: QuantizationMode,
        replication_tx: broadcast::Sender<crate::replication::Event>,
        dimension: usize,
        schema: CollectionSchema,
        shard_share: usize,
    ) -> Result<Self, OpenError> {
        let (index_tx, index_rx) = mpsc::unbounded_channel();
        let core = tokio::task::spawn_blocking(move || {
            open_core::<M>(
                name,
                node_id,
                data_dir,
                wal_path,
                mode,
                replication_tx,
                dimension,
                schema,
                shard_share.max(1),
                index_tx,
            )
        })
        .await??;
        let core = Arc::new(core);
        let bg_tasks = vec![
            spawn_indexer(Arc::downgrade(&core), index_rx),
            spawn_maintenance(&core),
            spawn_ef_tuner(Arc::downgrade(&core)),
        ];
        warm_cache(&core);
        Ok(Self { core, bg_tasks })
    }
}

#[allow(clippy::too_many_arguments)]
fn open_core<M: Metric>(
    name: String,
    node_id: String,
    data_dir: PathBuf,
    wal_path: PathBuf,
    mode: QuantizationMode,
    replication_tx: broadcast::Sender<crate::replication::Event>,
    dimension: usize,
    schema: CollectionSchema,
    shard_share: usize,
    index_tx: mpsc::UnboundedSender<(u32, u64)>,
) -> Result<ShardCore<M>, String> {
    std::fs::create_dir_all(&data_dir)
        .map_err(|e| format!("Cannot create {}: {e}", data_dir.display()))?;
    let lock = lock_dir(&data_dir)?;
    let config = index_config();
    let zonal = std::env::var("HS_ZONAL_QUANTIZATION").is_ok_and(|v| v.to_lowercase() == "true");

    // MRL collections index the vector prefix; the exact store keeps the full vector.
    let index_dim = resolve_index_dim(
        &data_dir,
        dimension,
        mrl_index_dimension::<M>(&schema, dimension),
    );
    let layout = StorageLayout::new::<M>(mode, dimension, index_dim, zonal);
    let Recovered {
        mem,
        chunks,
        payload,
        payload_dir,
        mut wal,
        last_clock,
        dirty,
        replayed_deletes,
        loaded_clock,
        log_merged,
    } = recover::<M>(&RecoverParams {
        name: &name,
        data_dir: &data_dir,
        wal_path: &wal_path,
        layout,
        config: &config,
        sync_mode: sync_mode(),
        zstd_level: env_parse("HS_PAYLOAD_ZSTD_LEVEL").unwrap_or(DEFAULT_ZSTD_LEVEL),
        wal_only: zonal,
    })?;

    let storage_mode = storage_mode();
    let wal_segment_bytes = env_parse::<u64>("HS_WAL_SEGMENT_SIZE_MB")
        .unwrap_or(match storage_mode {
            StorageMode::Performance => 4096,
            StorageMode::Tiered => 256,
        })
        .clamp(16, 16384)
        * 1024
        * 1024;
    wal.set_size_limit(wal_segment_bytes);

    let cpus = std::thread::available_parallelism().map_or(8, std::num::NonZero::get);
    let search_concurrency = match env_parse::<usize>("HS_SEARCH_CONCURRENCY").unwrap_or(0) {
        0 => cpus * 2,
        n => n.min(cpus * 4),
    };
    let graph = UserGraph::open(
        &data_dir,
        config.get_graph_config(),
        strict_wal(),
        // Graphs of versions before 4.3.0 use internal ids as node numbers.
        || mem.id_map.iter().map(|e| (*e.key(), *e.value())).collect(),
    )?
    .announce_to(replication_tx.clone(), &name);
    let raw_vector_cache_cap = raw_cache_capacity(dimension, shard_share, layout.has_exact);
    let core = ShardCore {
        cache: open_cache::<M>(&name, dimension, shard_share),
        vector_layout: vector_layout(&schema, mode),
        public_name: OnceLock::new(),
        name,
        node_id,
        mem: ArcSwap::from_pointee(mem),
        chunks,
        wal: tokio::sync::Mutex::new(wal),
        wal_path,
        wal_segment_bytes,
        index_tx,
        replication_tx,
        config,
        buckets: (0..crate::sync::SYNC_BUCKETS)
            .map(|_| AtomicU64::new(0))
            .collect(),
        root_hash: AtomicU64::new(0),
        data_dir,
        mode,
        layout,
        last_clock: AtomicU64::new(last_clock),
        search_limiter: Arc::new(Semaphore::new(search_concurrency)),
        fast_upsert_delta: env_parse::<f64>("HS_FAST_UPSERT_DELTA")
            .unwrap_or(0.0)
            .max(0.0),
        payload_store: ArcSwap::from_pointee(payload),
        payload_dir: parking_lot::Mutex::new(payload_dir),
        stale_payloads: parking_lot::Mutex::new(Vec::new()),
        dimension,
        index_dim,
        schema,
        write_buffer: crate::write_buffer::WriteBuffer::new(),
        write_version: AtomicU64::new(0),
        raw_vector_cache_cap,
        shard_share,
        graph,
        maintenance: tokio::sync::Mutex::new(()),
        write_gate: Arc::new(tokio::sync::RwLock::new(())),
        dirty: AtomicBool::new(dirty),
        closed: AtomicBool::new(false),
        checkpoint_wanted: Arc::new(Notify::new()),
        wal_only: zonal,
        seal_min_vectors: env_parse("HS_SEAL_MIN_VECTORS").unwrap_or(10_000),
        memtable_budget: memtable_budget(storage_mode, shard_share),
        auto_calibrate_min: env_auto_calibrate_min(),
        replayed_deletes: parking_lot::Mutex::new(replayed_deletes),
        loaded_clock,
        log_merged: AtomicBool::new(log_merged),
        importing: AtomicBool::new(false),
        lock,
    };
    core.calibrate_if_due();
    if core.config.is_gossip_enabled() {
        core.rebuild_digest()?;
    }
    Ok(core)
}

impl<M: Metric> ShardCore<M> {
    /// Fits or refits the quantizer when the memtable has grown enough.
    fn calibrate_if_due(&self) {
        let mem = self.mem.load_full();
        if !calibration_due(&mem.index, self.auto_calibrate_min) {
            return;
        }
        if let Err(e) = self.mark_codes_dirty(&mem) {
            tracing::error!("[{}] quantizer calibration postponed: {e}", self.name);
            return;
        }
        let payload = mem
            .legacy_payload_exact
            .then(|| self.payload_store.load_full());
        maybe_auto_calibrate(
            &mem.index,
            &mem.raw,
            mem.exact.as_deref(),
            payload.as_deref(),
            self.auto_calibrate_min,
            &self.name,
        );
    }

    /// Recomputes the anti-entropy digest from the stored points.
    fn rebuild_digest(&self) -> Result<(), String> {
        let mem = self.mem.load_full();
        let payload = self.payload_store.load_full();
        for entry in &mem.id_map {
            self.toggle_digest(*entry.key(), &mem.vector(*entry.value(), &payload));
        }
        for (id, vector, _) in self.chunk_points(usize::MAX, 0, |_| true)? {
            self.toggle_digest(id, &vector);
        }
        Ok(())
    }
}

/// Backlog from which the indexer uses more than one thread by itself.
const PARALLEL_BACKLOG: u64 = 1024;

/// Links stored points into the graph with `HS_INDEXER_CONCURRENCY` threads (0 = all cores).
/// Without that setting one thread does it, and most cores as long as there is a backlog.
fn spawn_indexer<M: Metric>(
    core: Weak<ShardCore<M>>,
    mut queue: mpsc::UnboundedReceiver<(u32, u64)>,
) -> JoinHandle<()> {
    let cpus = std::thread::available_parallelism().map_or(8, std::num::NonZero::get);
    let (threads, busy_threads) = match env_parse::<usize>("HS_INDEXER_CONCURRENCY") {
        Some(0) => (cpus, cpus),
        Some(n) => (n.min(cpus), n.min(cpus)),
        // Leaves cores for searches.
        None => (1, (cpus * 3 / 4).max(1)),
    };
    tokio::task::spawn_blocking(move || {
        let mut batch: Vec<(u32, u64)> = Vec::with_capacity(64 * busy_threads);
        while let Some(first) = queue.blocking_recv() {
            // The queue closes when the shard is dropped; what is left is in the log.
            let Some(core) = core.upgrade() else { return };
            let threads = if core.config.get_queue_size() > PARALLEL_BACKLOG {
                busy_threads
            } else {
                threads
            };
            batch.push(first);
            while batch.len() < 64 * threads {
                match queue.try_recv() {
                    Ok(item) => batch.push(item),
                    Err(_) => break,
                }
            }
            let count = batch.len() as u64;
            core.config
                .active_indexing
                .fetch_add(count, Ordering::AcqRel);
            index_batch(&core, &batch, threads);
            // Calibrate before releasing the batch from the queue counters, so a caller
            // waiting for the queue to drain also waits for the re-encoding.
            let calibrated = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                core.calibrate_if_due();
            }));
            if calibrated.is_err() {
                tracing::error!("[{}] quantizer calibration panicked", core.name);
            }
            core.config.queue_size.fetch_sub(count, Ordering::AcqRel);
            core.config
                .active_indexing
                .fetch_sub(count, Ordering::AcqRel);
            batch.clear();
        }
    })
}

fn index_batch<M: Metric>(core: &ShardCore<M>, batch: &[(u32, u64)], threads: usize) {
    let mem = core.mem.load_full();
    let link = |&(id, version): &(u32, u64)| {
        if !mem.index.is_deleted(id) {
            // A panic must not stop the indexer: checkpoints wait for an empty queue.
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| mem.index.link_node(id)))
            {
                Ok(Ok(())) => {}
                Ok(Err(e)) => tracing::error!("[{}] cannot index node {id}: {e}", core.name),
                Err(_) => tracing::error!("[{}] indexing node {id} panicked", core.name),
            }
        }
        core.write_buffer.remove_version(id, version);
    };
    if threads <= 1 {
        batch.iter().for_each(link);
        return;
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..threads.min(batch.len()) {
            s.spawn(|| {
                while let Some(item) = batch.get(next.fetch_add(1, Ordering::Relaxed)) {
                    link(item);
                }
            });
        }
    });
}

/// Checkpoints every `HYPERSPACE_SNAPSHOT_INTERVAL_SEC` and whenever the log is full.
fn spawn_maintenance<M: Metric>(core: &Arc<ShardCore<M>>) -> JoinHandle<()> {
    let base = Duration::from_secs(
        env_parse::<u64>("HYPERSPACE_SNAPSHOT_INTERVAL_SEC")
            .unwrap_or(60)
            .max(1),
    );
    let wanted = Arc::clone(&core.checkpoint_wanted);
    let core = Arc::downgrade(core);
    tokio::spawn(async move {
        let mut interval = base;
        loop {
            tokio::select! {
                () = tokio::time::sleep(interval) => {}
                () = wanted.notified() => {}
            }
            let Some(core) = core.upgrade() else { return };
            let started = Instant::now();
            if let Err(e) = core.maintain().await {
                tracing::error!("[{}] checkpoint failed: {e}", core.name);
            }
            // A checkpoint pauses writers: keep that below ~5% of the time.
            interval = base.max(started.elapsed() * 20);
        }
    })
}

/// After a restart the hot tier is empty: fill it in the background with stored vectors.
/// Binary codes are too lossy for it and MRL indexes hold only a prefix.
fn warm_cache<M: Metric>(core: &Arc<ShardCore<M>>) {
    if core.mode == QuantizationMode::Binary || core.index_dim != core.dimension {
        return;
    }
    let Some(cache) = core.cache.clone() else {
        return;
    };
    let mem = core.mem.load_full();
    if mem.len() == 0 {
        return;
    }
    let core = Arc::downgrade(core);
    tokio::task::spawn_blocking(move || {
        let limit = cache.l1_capacity().min(mem.len());
        let mut entries: Vec<(u32, Vec<f64>, HashMap<String, String>)> = Vec::with_capacity(limit);
        let Some(core) = core.upgrade() else { return };
        let writes = core.write_version.load(Ordering::Acquire);
        for e in mem.id_map.iter().take(limit) {
            entries.push((
                *e.key(),
                mem.index.get_vector_original(*e.value()).coords,
                mem.index.metadata_by_id(*e.value()),
            ));
        }
        cache.warmup_from_entries_with_meta(&entries);
        // A write since then may have changed any of these points.
        if core.write_version.load(Ordering::Acquire) != writes {
            cache.clear();
        }
    });
}
