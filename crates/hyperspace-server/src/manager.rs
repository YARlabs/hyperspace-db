mod cluster;
mod metadata;

pub use cluster::{ClusterRole, ClusterState};
pub use metadata::CollectionMetadata;

use crate::collection::CollectionImpl;
use crate::replication::Event;
use crate::sharded_engine::ShardedCollection;
use crate::storage_util::write_atomic;
use dashmap::DashMap;
use hyperspace_core::VacuumFilterQuery;
use hyperspace_core::{
    AngularMetric, ChebyshevMetric, Collection, CosineMetric, DotProductMetric, EuclideanMetric,
    HammingMetric, HybridMetric, JaccardMetric, LorentzMetric, ManhattanMetric, PoincareMetric,
};
use hyperspace_proto::hyperspace::{
    replication::CollectionInfo, replication_log, DeleteCollectionOp, ReplicationLog,
};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use sysinfo::System;
use tokio::sync::broadcast;
use tokio::sync::RwLock;

/// Cached check: is the v4 Thread-per-Core sharded engine requested?
///
/// Reads `HS_V4_ENGINE` once at startup. Accepted values: `1`, `true`, `yes`, `on`.
/// This avoids a syscall + global-mutex on every collection operation.
static V4_ENGINE_ENABLED: OnceLock<bool> = OnceLock::new();

#[inline]
fn v4_engine_enabled() -> bool {
    *V4_ENGINE_ENABLED.get_or_init(|| {
        std::env::var("HS_V4_ENGINE")
            .map(|v| !matches!(v.to_lowercase().as_str(), "0" | "false" | "no" | "off"))
            .unwrap_or(true)
    })
}

static COARSE_TIME_SECS: AtomicU64 = AtomicU64::new(0);

fn current_time_secs() -> u64 {
    let t = COARSE_TIME_SECS.load(Ordering::Relaxed);
    if t != 0 {
        t
    } else {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        COARSE_TIME_SECS.store(now, Ordering::Relaxed);
        now
    }
}

pub struct CollectionEntry {
    pub collection: Arc<dyn Collection>,
    pub last_accessed: AtomicU64,
    pub meta: CollectionMetadata,
}

/// One lock per collection name: opening, creating, unloading and deleting exclude each
/// other, so a directory is never opened twice or removed while it is being opened.
type NameLocks = Arc<DashMap<String, Arc<tokio::sync::Mutex<()>>>>;

async fn lock_name(locks: &NameLocks, name: &str) -> tokio::sync::OwnedMutexGuard<()> {
    let lock = Arc::clone(&locks.entry(name.to_string()).or_default());
    lock.lock_owned().await
}

/// Saves a collection and drops it from memory unless someone is using it.
async fn unload_idle(
    collections: &DashMap<String, CollectionEntry>,
    base_path: &Path,
    name: &str,
    still_idle: impl Fn(&CollectionEntry) -> bool,
) -> Result<bool, String> {
    let Some(collection) = collections.get(name).map(|e| Arc::clone(&e.collection)) else {
        return Ok(false);
    };
    collection.create_snapshot().await?;
    let vector_count = collection.count();
    drop(collection);
    let removed = collections.remove_if(name, |_, e| {
        Arc::strong_count(&e.collection) == 1 && still_idle(e)
    });
    let Some((_, entry)) = removed else {
        return Ok(false);
    };
    let mut meta = entry.meta.clone();
    meta.vector_count = vector_count;
    meta.save(&base_path.join(name))
        .map_err(|e| format!("Cannot save meta.json: {e}"))?;
    Ok(true)
}

/// Names are directory names: a separator in one would reach the data of other tenants.
fn check_name(name: &str) -> Result<(), String> {
    let bad = |c: char| c.is_control() || matches!(c, '/' | '\\' | ':');
    if name.is_empty() || name.len() > 200 || name.starts_with('.') || name.contains(bad) {
        return Err(format!("Invalid collection name '{}'", name.escape_debug()));
    }
    Ok(())
}

/// Shard count for a new collection, `None` for the single-shard engine.
fn default_shards(expected_vectors: Option<u64>) -> Option<usize> {
    v4_engine_enabled().then(|| crate::sharded_engine::auto_shard_count(expected_vectors))
}

fn info_of(name: &str, meta: &CollectionMetadata) -> CollectionInfo {
    CollectionInfo {
        name: name.to_string(),
        schema: Some(meta.get_schema()),
        quantization: meta.quantization.clone(),
        shards: if meta.sharded {
            meta.shards.unwrap_or(1) as u32
        } else {
            0
        },
    }
}

pub struct CollectionManager {
    base_path: PathBuf,
    name_locks: NameLocks,
    // Stores entries with metadata (e.g., access time).
    collections: Arc<DashMap<String, CollectionEntry>>,
    replication_tx: broadcast::Sender<Event>,
    pub event_tx: broadcast::Sender<hyperspace_proto::hyperspace::EventMessage>,
    pub cluster_state: Arc<RwLock<ClusterState>>,
    pub cluster_clock: Arc<AtomicU64>,
    pub total_ops: Arc<AtomicU64>,
    pub system: Arc<Mutex<System>>,
    pub plugins: Arc<hyperspace_pdk::PluginRegistry>,
    /// How far replication is, for status pages and metrics.
    pub replication: crate::replication::Progress,
    pub backups: crate::backup::Backups,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct UserUsage {
    pub collection_count: usize,
    pub vector_count: usize,
    pub disk_usage_bytes: u64,
}

impl CollectionManager {
    pub(crate) fn get_internal_name(user_id: &str, collection_name: &str) -> String {
        format!("{user_id}_{collection_name}")
    }

    pub fn base_path(&self) -> &Path {
        &self.base_path
    }

    pub fn record_op(&self) {
        self.total_ops.fetch_add(1, Ordering::Relaxed);
    }

    pub fn total_ops(&self) -> u64 {
        self.total_ops.load(Ordering::Relaxed)
    }

    pub fn compute_qps(delta_ops: u64, elapsed_secs: f64) -> f64 {
        if elapsed_secs <= 0.0 {
            0.0
        } else {
            delta_ops as f64 / elapsed_secs
        }
    }

    pub fn new(
        base_path: PathBuf,
        replication_tx: broadcast::Sender<Event>,
        event_tx: broadcast::Sender<hyperspace_proto::hyperspace::EventMessage>,
    ) -> Self {
        // Try load cluster state
        let state_path = base_path.join("cluster.json");
        let state = if state_path.exists() {
            fs::read_to_string(&state_path)
                .map_err(|e| e.to_string())
                .and_then(|data| serde_json::from_str(&data).map_err(|e| e.to_string()))
                .unwrap_or_else(|e| {
                    tracing::error!("cluster.json is unreadable ({e}); using a new node id");
                    ClusterState::new()
                })
        } else {
            let s = ClusterState::new();
            if let Ok(data) = serde_json::to_string_pretty(&s) {
                // Create dir if needed
                let _ = fs::create_dir_all(&base_path);
                if let Err(e) = write_atomic(&state_path, data.as_bytes()) {
                    tracing::warn!("Cannot write cluster.json: {e}");
                }
            }
            s
        };

        let collections = Arc::new(DashMap::<String, CollectionEntry>::new());
        let mgr_weak = Arc::downgrade(&collections);
        let base_clone = base_path.clone();
        let name_locks = NameLocks::default();
        let reaper_locks = Arc::clone(&name_locks);

        // Background coarse clock ticker: updates atomic timestamp every second to avoid syscalls in hot path.
        tokio::spawn(async {
            let mut interval = tokio::time::interval(Duration::from_secs(1));
            loop {
                interval.tick().await;
                if let Ok(dur) = SystemTime::now().duration_since(UNIX_EPOCH) {
                    COARSE_TIME_SECS.store(dur.as_secs(), Ordering::Relaxed);
                }
            }
        });

        // Spawns background reaper for idle collection eviction.
        tokio::spawn(async move {
            let idle_timeout_sec = std::env::var("HS_IDLE_TIMEOUT_SEC")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(3600);
            if idle_timeout_sec == 0 {
                return; // 0 = keep collections loaded
            }
            let timeout = Duration::from_secs(idle_timeout_sec);

            // Check at least as often as the timeout, but not more than once a minute (unless timeout is small)
            let check_interval = if idle_timeout_sec < 60 {
                Duration::from_secs(idle_timeout_sec)
            } else {
                Duration::from_mins(1)
            };

            loop {
                tokio::time::sleep(check_interval).await;

                let Some(mgr_map) = mgr_weak.upgrade() else {
                    break;
                };

                let now_secs = current_time_secs();
                let mut to_remove = Vec::new();
                for r in mgr_map.iter() {
                    let key = r.key().clone();
                    let entry = r.value();
                    let last_secs = entry.last_accessed.load(Ordering::Relaxed);
                    if now_secs.saturating_sub(last_secs) > timeout.as_secs() {
                        to_remove.push(key);
                    }
                }

                for key in to_remove {
                    let _guard = lock_name(&reaper_locks, &key).await;
                    let idle = |e: &CollectionEntry| {
                        current_time_secs().saturating_sub(e.last_accessed.load(Ordering::Relaxed))
                            > timeout.as_secs()
                    };
                    match unload_idle(&mgr_map, &base_clone, &key, idle).await {
                        Ok(true) => tracing::info!("Idle collection '{key}' unloaded from memory"),
                        Ok(false) => {}
                        Err(e) => tracing::error!("Collection '{key}' stays loaded: {e}"),
                    }
                }
            }
        });

        let system = Arc::new(Mutex::new(System::new_all()));
        let sys_weak = Arc::downgrade(&system);

        // Spawn background task to refresh system metrics (CPU usage calculation requires history)
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(30)).await;
                let Some(sys) = sys_weak.upgrade() else {
                    break;
                };
                {
                    let mut s = sys.lock();
                    s.refresh_all();
                }
            }
        });

        let cluster_clock = Arc::new(AtomicU64::new(state.logical_clock));

        Self {
            base_path,
            name_locks,
            collections,
            replication_tx,
            event_tx,
            cluster_state: Arc::new(RwLock::new(state)),
            cluster_clock,
            total_ops: Arc::new(AtomicU64::new(0)),
            system,
            replication: crate::replication::Progress::default(),
            backups: crate::backup::Backups::default(),
            plugins: {
                let registry = hyperspace_pdk::PluginRegistry::new();
                // 1. Built-in core plugins compiled directly with host allocator
                registry.register_with_source(
                    std::sync::Arc::new(hyperspace_pdk::HsEmbedPlugin::new()),
                    "builtin",
                    true,
                );
                registry.register_with_source(
                    std::sync::Arc::new(hyperspace_pdk::HsShieldPlugin::new()),
                    "builtin",
                    true,
                );

                // 2. Discover external Hub plugins from ./plugins (skipping builtins)
                let dir = registry.get_plugins_dir();
                let _ = registry.load_plugins_from_dir(&dir);

                // 3. Apply .env activation rules
                registry.apply_env_config();
                Arc::new(registry)
            },
        }
    }

    pub async fn call_extension(
        &self,
        owner: &str,
        col_name: Option<&str>,
        plugin: &str,
        method: &str,
        args: serde_json::Value,
    ) -> Result<serde_json::Value, String> {
        let col = match col_name {
            Some(c) if !c.is_empty() => self.get(owner, c).await,
            _ => None,
        };
        let clock = self.cluster_clock.load(Ordering::Relaxed);
        let ctx = hyperspace_pdk::EngineContext::new(
            owner,
            col_name.filter(|s| !s.is_empty()).map(str::to_string),
            col,
            clock,
        );
        self.plugins
            .call_procedure(plugin, method, args, &ctx)
            .await
    }

    /// Opens every collection and returns the names of those that could not be opened.
    pub async fn load_existing(
        &self,
    ) -> Result<Vec<String>, Box<dyn std::error::Error + Send + Sync>> {
        let mut failed = Vec::new();
        if !self.base_path.exists() {
            fs::create_dir_all(&self.base_path)?;
        }

        for entry in fs::read_dir(&self.base_path)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    // Copies from before an upgrade and archives are not collections.
                    if name.starts_with('.')
                        || matches!(name, "legacy_v3_migrated" | "legacy_v3" | "legacy")
                    {
                        continue;
                    }

                    match CollectionMetadata::load(&path) {
                        // One damaged collection must not keep the others offline.
                        Ok(meta) => match self.instantiate_collection(name, meta, None).await {
                            Ok(()) => tracing::info!("Loaded collection: {name}"),
                            Err(e) => {
                                tracing::error!("Collection '{name}' could not be loaded: {e}");
                                failed.push(name.to_string());
                            }
                        },
                        Err(e) => tracing::warn!("Skipping directory '{name}': meta.json: {e}"),
                    }
                }
            }
        }
        Ok(failed)
    }

    async fn instantiate_collection(
        &self,
        name: &str,
        meta: CollectionMetadata,
        announce: Option<Event>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let col_dir = self.base_path.join(name);
        let wal_path = col_dir.join("wal.log");
        let quant_mode = meta.quantization_mode_in(&col_dir);
        let node_id = self.cluster_state.read().await.node_id.clone();
        let dim = meta.dimension();
        let schema = meta.get_schema();

        // ── Engine selection ────────────────────────────────────────────────────
        // Use the v4 Thread-per-Core ShardedCollection when:
        //   a) `meta.sharded` is true  → this collection was created as sharded, OR
        //   b) `shard_0/` dir exists   → auto-detect legacy sharded directories.
        // Otherwise fall back to the classic single-shard CollectionImpl (v3 compat).
        let use_sharded = meta.sharded || col_dir.join("shard_0").is_dir();

        // Fast-path macro for classic CollectionImpl.
        macro_rules! inst_classic {
            ($M:ty) => {
                Arc::new(
                    CollectionImpl::<$M>::new(
                        name.to_string(),
                        node_id.clone(),
                        col_dir.clone(),
                        wal_path.clone(),
                        quant_mode,
                        self.replication_tx.clone(),
                        dim,
                        schema.clone(),
                    )
                    .await?,
                ) as Arc<dyn Collection>
            };
        }

        // Fast-path macro for ShardedCollection (Thread-per-Core, v4).
        macro_rules! inst_sharded {
            ($M:ty) => {
                Arc::new(
                    ShardedCollection::<$M>::new(
                        name.to_string(),
                        node_id.clone(),
                        col_dir.clone(),
                        quant_mode,
                        self.replication_tx.clone(),
                        dim,
                        schema.clone(),
                        // Chosen at creation (expected size); existing shard dirs win.
                        meta.shards,
                    )
                    .await
                    .map_err(|e| -> Box<dyn std::error::Error + Send + Sync> { e.into() })?,
                ) as Arc<dyn Collection>
            };
        }

        let collection: Arc<dyn Collection> = if use_sharded {
            tracing::info!("[v4] Loading '{name}' as ShardedCollection (Thread-per-Core engine)");
            match meta.metric_name().trim().to_ascii_lowercase().as_str() {
                "poincare" => inst_sharded!(PoincareMetric),
                "euclidean" | "l2" => inst_sharded!(EuclideanMetric),
                "cosine" => inst_sharded!(CosineMetric),
                "dot" | "ip" | "inner_product" => inst_sharded!(DotProductMetric),
                "l1" | "manhattan" | "taxicab" => inst_sharded!(ManhattanMetric),
                "linf" | "chebyshev" | "chessboard" => inst_sharded!(ChebyshevMetric),
                "angular" => inst_sharded!(AngularMetric),
                "jaccard" | "tanimoto" => inst_sharded!(JaccardMetric),
                "hamming" => inst_sharded!(HammingMetric),
                "lorentz" => inst_sharded!(LorentzMetric),
                "hybrid" => inst_sharded!(HybridMetric),
                "wasserstein" | "emd" | "sinkhorn" => {
                    inst_sharded!(hyperspace_core::WassersteinMetric)
                }
                other => {
                    return Err(format!(
                        "[v4] Unsupported metric '{other}' for ShardedCollection (dim={dim})"
                    )
                    .into());
                }
            }
        } else {
            match meta.metric_name().trim().to_ascii_lowercase().as_str() {
                "poincare" => inst_classic!(PoincareMetric),
                "euclidean" | "l2" => inst_classic!(EuclideanMetric),
                "cosine" => inst_classic!(CosineMetric),
                "dot" | "ip" | "inner_product" => inst_classic!(DotProductMetric),
                "l1" | "manhattan" | "taxicab" => inst_classic!(ManhattanMetric),
                "linf" | "chebyshev" | "chessboard" => inst_classic!(ChebyshevMetric),
                "angular" => inst_classic!(AngularMetric),
                "jaccard" | "tanimoto" => inst_classic!(JaccardMetric),
                "hamming" => inst_classic!(HammingMetric),
                "lorentz" => inst_classic!(LorentzMetric),
                "hybrid" => inst_classic!(HybridMetric),
                "wasserstein" | "emd" | "sinkhorn" => {
                    inst_classic!(hyperspace_core::WassersteinMetric)
                }
                _ => {
                    return Err(format!(
                        "Unsupported configuration: dim={dim}, metric={}",
                        meta.metric_name()
                    )
                    .into());
                }
            }
        };

        self.cluster_clock
            .fetch_max(collection.last_clock(), Ordering::AcqRel);
        // Before anyone can write to it, so that replicas see the creation first.
        if let Some(event) = announce {
            let _ = self.replication_tx.send(event);
        }
        let entry = CollectionEntry {
            collection,
            last_accessed: AtomicU64::new(current_time_secs()),
            meta,
        };
        self.collections.insert(name.to_string(), entry);
        Ok(())
    }

    pub async fn create_collection(
        &self,
        user_id: &str,
        name: &str,
        schema: hyperspace_proto::hyperspace::CollectionSchema,
    ) -> Result<(), String> {
        let internal_name = Self::get_internal_name(user_id, name);
        self.create_collection_internal(&internal_name, schema, true, None, default_shards(None))
            .await
    }

    pub async fn create_collection_with_quantization(
        &self,
        user_id: &str,
        name: &str,
        schema: hyperspace_proto::hyperspace::CollectionSchema,
        quantization: Option<String>,
    ) -> Result<(), String> {
        self.create_collection_with_options(user_id, name, schema, quantization, None)
            .await
    }

    /// Creates a collection with an optional quantization override and an expected size,
    /// which sets the shard count of the v4 engine (see `auto_shard_count`).
    pub async fn create_collection_with_options(
        &self,
        user_id: &str,
        name: &str,
        schema: hyperspace_proto::hyperspace::CollectionSchema,
        quantization: Option<String>,
        expected_vectors: Option<u64>,
    ) -> Result<(), String> {
        let internal_name = Self::get_internal_name(user_id, name);
        self.create_collection_internal(
            &internal_name,
            schema,
            true,
            quantization,
            default_shards(expected_vectors),
        )
        .await
    }

    pub async fn create_collection_from_replication(
        &self,
        info: CollectionInfo,
    ) -> Result<(), String> {
        let schema = info.schema.ok_or("collection without a schema")?;
        self.create_collection_internal(
            &info.name,
            schema,
            false,
            Some(info.quantization),
            (info.shards > 0).then_some(info.shards as usize),
        )
        .await
    }

    pub async fn rebuild_collection(&self, user_id: &str, name: &str) -> Result<(), String> {
        self.rebuild_collection_with_filter(user_id, name, None)
            .await
    }

    pub async fn rebuild_collection_with_filter(
        &self,
        user_id: &str,
        name: &str,
        filter: Option<VacuumFilterQuery>,
    ) -> Result<(), String> {
        let internal_name = Self::get_internal_name(user_id, name);
        // Trigger optimization (Hot Vacuum)
        let collection = self
            .get_by_internal_name(&internal_name)
            .await
            .ok_or("Collection not found")?;
        collection
            .optimize_with_filter(filter)
            .await
            .map_err(|e| format!("Optimization failed: {e}"))
    }

    pub fn get_collection_counts(&self) -> (usize, usize) {
        // Active: currently in DashMap (RAM)
        let active = self.collections.len();

        let total = self.list_stored().len();

        // Idle = Total - Active
        let idle = total.saturating_sub(active);
        (active, idle)
    }

    async fn create_collection_internal(
        &self,
        name: &str,
        schema: hyperspace_proto::hyperspace::CollectionSchema,
        replicate: bool,
        quantization_override: Option<String>,
        // `None`: the single-shard engine.
        shards: Option<usize>,
    ) -> Result<(), String> {
        check_name(name)?;
        let _guard = lock_name(&self.name_locks, name).await;
        let col_dir = self.base_path.join(name);
        // Also when it is not loaded: its data must not be reinterpreted.
        if self.collections.contains_key(name) || col_dir.join("meta.json").exists() {
            return Err(format!("Collection '{name}' already exists"));
        }
        if !col_dir.exists() {
            fs::create_dir_all(&col_dir).map_err(|e| e.to_string())?;
        }

        let quantization = quantization_override
            .or_else(|| std::env::var("HS_QUANTIZATION_LEVEL").ok())
            .unwrap_or_else(|| "medium".to_string())
            .to_lowercase();
        // Normalise user-facing level names to canonical storage values:
        //   none   → "none"    (no quantization, full f64)
        //   medium → "medium"  (ScalarI8 for standard metrics; AsymmetricHybrid801 for hybrid dim=801)
        //   extreme → "extreme" (Binary: 1-bit per dimension)
        // Legacy aliases: "scalar" → "medium", "binary" → "extreme", "asymmetric_hybrid_801" → "medium"
        let quantization = match quantization.as_str() {
            "none" => "none".to_string(),
            "extreme" | "binary" => "extreme".to_string(),
            "medium_plus" => "medium_plus".to_string(),
            "turbo" | "turboquant" => "turbo".to_string(),
            "ternary" | "bitnet" => "ternary".to_string(),
            "pq" | "product_quantization" => "pq".to_string(),
            "rabitq" => "rabitq".to_string(),
            "rabitq4" | "rabitq_4bit" | "exrabitq" => "rabitq4".to_string(),
            "rabitq2" | "rabitq_2bit" => "rabitq2".to_string(),
            "pq4" | "pq_fastscan" | "fastscan" => "pq4".to_string(),
            "opq" | "optimized_product_quantization" => "opq".to_string(),
            _ => "medium".to_string(), // scalar, medium, asymmetric_hybrid_801, anything else
        };

        // Mark collection as sharded when the v4 engine is requested.
        // This flag is persisted in meta.json so subsequent restarts reload the
        // correct engine without needing HS_V4_ENGINE to be set again.
        let sharded = shards.is_some();
        if sharded {
            tracing::info!("[v4] Creating '{name}' with ShardedCollection (HS_V4_ENGINE=1)");
        }

        let encrypted = schema.encrypted.unwrap_or(false);
        let meta = CollectionMetadata {
            schema: Some(schema.clone()),
            dimension: None,
            metric: None,
            quantization,
            sharded,
            encrypted,
            vector_count: 0,
            shards,
        };

        meta.save(&col_dir).map_err(|e| e.to_string())?;

        let announce = replicate.then(|| Event::Created {
            info: info_of(name, &meta),
            clock: self.tick_cluster_clock(),
        });
        self.instantiate_collection(name, meta, announce)
            .await
            .map_err(|e| e.to_string())
    }

    /// Settings of a collection (by internal name), loaded or not.
    pub fn collection_info(&self, name: &str) -> Option<CollectionInfo> {
        if let Some(entry) = self.collections.get(name) {
            return Some(info_of(name, &entry.meta));
        }
        check_name(name).ok()?;
        let meta = CollectionMetadata::load(&self.base_path.join(name)).ok()?;
        Some(info_of(name, &meta))
    }

    /// Internal names of all collections, loaded or not.
    pub fn list_stored(&self) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(&self.base_path)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().join("meta.json").exists())
            .filter_map(|e| e.file_name().into_string().ok())
            .collect();
        names.sort();
        names
    }

    /// Collection by its internal (`{user}_{name}`) name, loading it if needed.
    pub async fn get_internal(&self, internal_name: &str) -> Option<Arc<dyn Collection>> {
        self.get_by_internal_name(internal_name).await
    }

    pub async fn get_metadata(&self, user_id: &str, name: &str) -> Option<CollectionMetadata> {
        let internal_name = Self::get_internal_name(user_id, name);
        self.collections
            .get(&internal_name)
            .map(|entry| entry.meta.clone())
    }

    pub fn is_active(&self, user_id: &str, name: &str) -> bool {
        let internal_name = Self::get_internal_name(user_id, name);
        self.collections.contains_key(&internal_name)
    }

    pub fn get_metadata_no_wake(&self, user_id: &str, name: &str) -> Option<CollectionMetadata> {
        let internal_name = Self::get_internal_name(user_id, name);
        if let Some(entry) = self.collections.get(&internal_name) {
            return Some(entry.meta.clone());
        }
        check_name(&internal_name).ok()?;
        let col_dir = self.base_path.join(&internal_name);
        if col_dir.exists() && col_dir.join("meta.json").exists() {
            if let Ok(meta) = CollectionMetadata::load(&col_dir) {
                return Some(meta);
            }
        }
        None
    }

    pub fn get_active_no_lru(&self, user_id: &str, name: &str) -> Option<Arc<dyn Collection>> {
        let internal_name = Self::get_internal_name(user_id, name);
        self.collections
            .get(&internal_name)
            .map(|entry| entry.collection.clone())
    }

    pub async fn get(&self, user_id: &str, name: &str) -> Option<Arc<dyn Collection>> {
        let internal_name = Self::get_internal_name(user_id, name);

        self.get_by_internal_name(&internal_name).await
    }

    fn loaded(&self, internal_name: &str) -> Option<Arc<dyn Collection>> {
        let entry = self.collections.get(internal_name)?;
        entry
            .last_accessed
            .store(current_time_secs(), Ordering::Relaxed);
        Some(Arc::clone(&entry.collection))
    }

    async fn get_by_internal_name(&self, internal_name: &str) -> Option<Arc<dyn Collection>> {
        if let Some(collection) = self.loaded(internal_name) {
            return Some(collection);
        }
        // Wake up a cold collection.
        check_name(internal_name).ok()?;
        let col_dir = self.base_path.join(internal_name);
        if !col_dir.join("meta.json").exists() {
            return None;
        }
        let _guard = lock_name(&self.name_locks, internal_name).await;
        if let Some(collection) = self.loaded(internal_name) {
            return Some(collection);
        }
        let result = match CollectionMetadata::load(&col_dir) {
            Ok(meta) => self.instantiate_collection(internal_name, meta, None).await,
            Err(e) => Err(e.into()),
        };
        if let Err(e) = result {
            tracing::error!("Collection '{internal_name}' could not be loaded: {e}");
            return None;
        }
        self.loaded(internal_name)
    }

    pub fn list(&self, user_id: &str) -> Vec<String> {
        let prefix = format!("{user_id}_");
        let mut collections: std::collections::HashSet<String> = self
            .collections
            .iter()
            .filter(|entry| entry.key().starts_with(&prefix))
            .map(|entry| {
                entry
                    .key()
                    .strip_prefix(&prefix)
                    .unwrap_or(entry.key())
                    .to_string()
            })
            .collect();

        // Also check disk for cold collections
        if let Ok(entries) = std::fs::read_dir(&self.base_path) {
            for entry in entries.flatten() {
                if let Ok(name) = entry.file_name().into_string() {
                    if name.starts_with(&prefix) && entry.path().is_dir() {
                        if let Some(stripped) = name.strip_prefix(&prefix) {
                            collections.insert(stripped.to_string());
                        }
                    }
                }
            }
        }

        let mut list: Vec<String> = collections.into_iter().collect();
        list.sort();
        list
    }

    pub async fn list_detailed(
        &self,
        user_id: &str,
    ) -> Vec<hyperspace_proto::hyperspace::CollectionSummary> {
        let names = self.list(user_id);
        let mut summaries = Vec::new();
        for name in names {
            if let Some(col) = self.get(user_id, &name).await {
                let meta = self.get_metadata(user_id, &name).await;
                let schema = meta.as_ref().and_then(|m| m.schema.clone());
                let encrypted = meta.map(|m| m.encrypted);
                summaries.push(hyperspace_proto::hyperspace::CollectionSummary {
                    name: name.clone(),
                    count: col.count() as u64,
                    schema,
                    encrypted,
                });
            }
        }
        summaries
    }

    pub fn list_all(&self) -> Vec<String> {
        self.collections
            .iter()
            .map(|entry| entry.key().clone())
            .collect()
    }

    pub fn list_active_collections(&self) -> Vec<(String, Arc<dyn Collection>)> {
        self.collections
            .iter()
            .map(|entry| (entry.key().clone(), entry.value().collection.clone()))
            .collect()
    }

    pub fn total_vector_count(&self) -> usize {
        let mut total = 0;
        let mut counted = std::collections::HashSet::new();

        // 1. Active collections in memory
        for entry in self.collections.iter() {
            counted.insert(entry.key().clone());
            total += entry.value().collection.count();
        }

        // 2. Idle collections on disk (from meta.json without waking up)
        if let Ok(entries) = std::fs::read_dir(&self.base_path) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() && path.join("meta.json").exists() {
                    if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                        if !counted.contains(name) {
                            if let Ok(meta) = CollectionMetadata::load(&path) {
                                total += meta.vector_count;
                            }
                        }
                    }
                }
            }
        }

        total
    }

    pub fn total_graph_stats(&self) -> (usize, usize) {
        let mut total_edges = 0;
        let mut total_nodes = 0;
        for entry in self.collections.iter() {
            let (nodes, edges, _) = entry.value().collection.graph_stats();
            total_edges += edges;
            total_nodes += nodes;
        }
        (total_edges, total_nodes)
    }

    pub fn total_write_buffer_size(&self) -> usize {
        self.collections
            .iter()
            .map(|entry| entry.value().collection.write_buffer_size())
            .sum()
    }

    pub fn total_indexing_queue_size(&self) -> u64 {
        self.collections
            .iter()
            .map(|entry| entry.value().collection.queue_size())
            .sum()
    }

    #[inline]
    pub fn get_cluster_clock(&self) -> u64 {
        self.cluster_clock.load(Ordering::Relaxed)
    }

    /// Next value of the logical clock.
    #[inline]
    pub fn tick_cluster_clock(&self) -> u64 {
        self.cluster_clock.fetch_add(1, Ordering::AcqRel) + 1
    }

    /// Moves the clock past one received from another node.
    pub fn merge_cluster_clock(&self, remote_clock: u64) {
        self.cluster_clock.fetch_max(remote_clock, Ordering::AcqRel);
    }

    pub async fn delete_collection(&self, user_id: &str, name: &str) -> Result<(), String> {
        let internal_name = Self::get_internal_name(user_id, name);
        self.delete_collection_internal(&internal_name, true).await
    }

    /// Before 4.3.0 collections made without an API key belonged to `anonymous`, so they went
    /// out of sight once a key was set. Now they belong to the main administrator. Call this
    /// before [`Self::load_existing`].
    pub async fn adopt_anonymous(&self) {
        const ADMIN: &str = "default_admin";
        for name in self.list("anonymous") {
            let from = self
                .base_path
                .join(Self::get_internal_name("anonymous", &name));
            let to = self.base_path.join(Self::get_internal_name(ADMIN, &name));
            // Old releases made an empty `default` themselves.
            if name == "default" && to.exists() {
                let empty = self.get(ADMIN, &name).await.is_some_and(|c| c.count() == 0);
                if empty {
                    if let Err(e) = self.delete_collection(ADMIN, &name).await {
                        tracing::warn!("The empty collection 'default' was not removed: {e}");
                    }
                }
            }
            if to.exists() {
                tracing::warn!(
                    "'{name}' exists both for `anonymous` and for `{ADMIN}`; the first one is \
                     reachable as 'anonymous/{name}'"
                );
            } else if let Err(e) = std::fs::rename(&from, &to) {
                tracing::error!("{} could not be renamed: {e}", from.display());
            } else {
                tracing::info!("Collection '{name}' of `anonymous` now belongs to `{ADMIN}`");
            }
        }
    }

    pub async fn freeze_collection(&self, user_id: &str, name: &str) -> Result<(), String> {
        let internal_name = Self::get_internal_name(user_id, name);
        check_name(&internal_name)?;
        let col_dir = self.base_path.join(&internal_name);

        // 1. Save, then remove from RAM if loaded. Requests in flight finish on their handle.
        let _guard = lock_name(&self.name_locks, &internal_name).await;
        let loaded = self
            .collections
            .get(&internal_name)
            .map(|e| (Arc::clone(&e.collection), e.meta.clone()));
        if let Some((collection, mut meta)) = loaded {
            collection.create_snapshot().await?;
            meta.vector_count = collection.count();
            meta.save(&col_dir).map_err(|e| e.to_string())?;
            self.collections.remove(&internal_name);
            tracing::info!("Collection '{internal_name}' frozen (unloaded from memory)");
            return Ok(());
        }

        // 2. If not in RAM, check if it exists on disk (already cold/frozen)
        if col_dir.exists() && col_dir.join("meta.json").exists() {
            return Ok(());
        }

        Err("Collection not found".to_string())
    }

    /// Tells followers about a change of this node, if there are any.
    pub fn announce(&self, event: Event) {
        let _ = self.replication_tx.send(event);
    }

    /// Copies a collection (internal name) to `dir`. Returns its number of vectors, `None` if
    /// it does not exist.
    pub async fn back_up_collection(
        &self,
        name: &str,
        dir: &Path,
    ) -> Result<Option<usize>, String> {
        if crate::chunk_backend::is_tiered() {
            // Its files alone need not be complete: some chunks may be in the cloud only.
            self.get_by_internal_name(name).await;
        }
        // Neither opened, unloaded nor deleted meanwhile.
        let _guard = lock_name(&self.name_locks, name).await;
        let col_dir = self.base_path.join(name);
        if !col_dir.join("meta.json").exists() {
            return Ok(None);
        }
        let loaded = self
            .collections
            .get(name)
            .map(|e| (Arc::clone(&e.collection), e.meta.clone()));
        let Some((collection, mut meta)) = loaded else {
            if crate::chunk_backend::is_tiered() {
                return Err("it cannot be loaded, see the log".into());
            }
            let to = dir.to_path_buf();
            tokio::task::spawn_blocking(move || crate::storage_util::copy_tree(&col_dir, &to))
                .await
                .map_err(|e| e.to_string())?
                .map_err(|e| e.to_string())?;
            let meta = CollectionMetadata::load(dir).map_err(|e| e.to_string())?;
            return Ok(Some(meta.vector_count));
        };
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        meta.vector_count = collection.back_up(dir).await?;
        meta.save(dir).map_err(|e| e.to_string())?;
        Ok(Some(meta.vector_count))
    }

    /// Adds a collection as `name` (internal) whose files `fill` writes to a directory.
    pub async fn adopt_directory(
        &self,
        name: &str,
        fill: impl FnOnce(&Path) -> Result<(), String> + Send + 'static,
    ) -> Result<(), String> {
        check_name(name)?;
        let _guard = lock_name(&self.name_locks, name).await;
        let col_dir = self.base_path.join(name);
        if self.collections.contains_key(name) || col_dir.exists() {
            return Err(format!("Collection '{name}' already exists"));
        }
        let partial = self.base_path.join(format!(".{name}.restoring"));
        let to = partial.clone();
        let copied = tokio::task::spawn_blocking(move || {
            if to.exists() {
                fs::remove_dir_all(&to).map_err(|e| e.to_string())?;
            }
            fill(&to)
        })
        .await
        .map_err(|e| e.to_string())?
        .and_then(|()| fs::rename(&partial, &col_dir).map_err(|e| e.to_string()));
        copied.inspect_err(|_| {
            let _ = fs::remove_dir_all(&partial);
        })
    }

    pub async fn unfreeze_collection(&self, user_id: &str, name: &str) -> Result<(), String> {
        // self.get() automatically wakes up the cold collection if it's on disk
        if self.get(user_id, name).await.is_some() {
            Ok(())
        } else {
            Err("Collection not found".to_string())
        }
    }

    pub async fn delete_collection_from_replication(&self, name: &str) -> Result<(), String> {
        self.delete_collection_internal(name, false).await
    }

    async fn delete_collection_internal(&self, name: &str, replicate: bool) -> Result<(), String> {
        check_name(name)?;
        let _guard = lock_name(&self.name_locks, name).await;
        let mut found = false;

        // 1. Remove from in-memory map
        if let Some((_, entry)) = self.collections.remove(name) {
            // A request may still hold the collection: it must not write to a directory
            // that a new collection of the same name will use.
            entry.collection.close().await;
            found = true;
        }

        // 2. Cleanup files (handles cold storage too)
        let col_dir = self.base_path.join(name);
        crate::chunk_searcher::invalidate_chunk_cache(&col_dir);
        if col_dir.exists() {
            crate::shard_storage::forget_chunks(&col_dir);
            fs::remove_dir_all(col_dir).map_err(|e| e.to_string())?;
            found = true;
        }

        // 3. Replicate if it was found or if we want to ensure eventual consistency
        if replicate && found {
            let clock = self.tick_cluster_clock();
            let log = ReplicationLog {
                logical_clock: clock,
                origin_node_id: self.cluster_state.read().await.node_id.clone(),
                collection: name.to_string(),
                operation: Some(replication_log::Operation::DeleteCollection(
                    DeleteCollectionOp {},
                )),
            };
            let _ = self.replication_tx.send(Event::Log(log));
        }

        // Idempotent: return success even if not found
        Ok(())
    }

    pub fn get_user_usage(&self, user_id: &str) -> UserUsage {
        let prefix = format!("{user_id}_");
        let mut usage = UserUsage::default();

        // 1. Scan memory for active collections vector count
        for entry in self.collections.iter() {
            if entry.key().starts_with(&prefix) {
                usage.vector_count += entry.value().collection.count();
                usage.collection_count += 1;
            }
        }

        // 2. Scan disk for all user directories (including cold ones)
        if let Ok(entries) = std::fs::read_dir(&self.base_path) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() && path.join("meta.json").exists() {
                    if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                        if name.starts_with(&prefix) {
                            usage.disk_usage_bytes += crate::storage_util::disk_usage(&path);

                            // If this collection wasn't found in memory during step 1,
                            // it means it's an idle collection on disk.
                            if !self.collections.contains_key(name) {
                                usage.collection_count += 1;
                                if let Ok(meta) = CollectionMetadata::load(&path) {
                                    usage.vector_count += meta.vector_count;
                                }
                            }
                        }
                    }
                }
            }
        }
        usage
    }

    pub fn get_usage_report(&self) -> std::collections::HashMap<String, UserUsage> {
        let mut report = std::collections::HashMap::new();

        // Scan data directory
        if let Ok(entries) = std::fs::read_dir(&self.base_path) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                        // Copies from before an upgrade are not collections.
                        if name.starts_with('.') || name == "legacy_v3_migrated" {
                            continue;
                        }
                        // `default_admin` is the only user id with an underscore.
                        let user_id = if name.starts_with("default_admin_") {
                            "default_admin"
                        } else {
                            name.split_once('_').map_or("unknown", |(user, _)| user)
                        };

                        let size = crate::storage_util::disk_usage(&path);
                        let usage = report
                            .entry(user_id.to_string())
                            .or_insert(UserUsage::default());
                        usage.disk_usage_bytes += size;
                        usage.collection_count += 1;

                        // Vector count: only if active in memory
                        if let Some(entry) = self.collections.get(name) {
                            usage.vector_count += entry.collection.count();
                        }
                    }
                }
            }
        }
        report
    }
}

impl Drop for CollectionManager {
    fn drop(&mut self) {
        self.collections.clear();
    }
}

#[cfg(test)]
mod tests;
