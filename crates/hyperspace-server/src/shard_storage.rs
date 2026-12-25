//! Durability of a shard: `state.json`, log replay, checkpoints, sealing, rebuild and
//! semantic compaction.
//!
//! # On-disk layout
//! * `wal.log`, `wal.frozen.<n>`: every write since the last checkpoint.
//! * memtable directory (the shard directory itself until the first seal or rebuild, then a
//!   `chunk_<uuid>.hyp` directory): vector files, `index.snap`, `exact_f32/`.
//! * `chunk_<uuid>.hyp`: immutable chunks.
//! * `state.json`: which of the above are current, the id map, and the last WAL segment
//!   whose writes they contain. Replaced atomically; it is the commit point of every
//!   operation in this module.
//!
//! # Recovery
//! Load what `state.json` names, then apply every WAL segment after `wal_applied_through`.
//! Replay is idempotent over data that is newer than `state.json` (a crash can leave a
//! newer `index.snap` or updated vector files behind): nodes the id map does not know are
//! dropped on load and come back from the log, updates are applied again.
//!
//! # Locking order
//! `maintenance` (one structural operation at a time) → `write_gate` (shared by writers,
//! exclusive while state is captured or swapped) → `wal`.

use crate::chunk_searcher::{ChunkManifest, ChunkReader};
use crate::chunks::{Chunk, ChunkSet, ChunkState};
use crate::collection::{mrl_prefix, ShardCore};
use crate::exact_store::ExactVectorStore;
use crate::memtable::{Memtable, StorageLayout};
use crate::meta_router::CentroidAccumulator;
use crate::storage_util::{dir_size, link_or_copy, write_atomic};
use hyperspace_core::{GlobalConfig, Metric, QuantizationMode, VacuumFilterQuery};
use hyperspace_index::HnswIndex;
use hyperspace_store::wal::{sync_dir, Wal, WalEntry};
use hyperspace_store::PayloadStore;
use roaring::RoaringBitmap;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::OwnedRwLockWriteGuard;

const STATE_FILE: &str = "state.json";
const SNAPSHOT_FILE: &str = "index.snap";
/// Present while stored codes may not match the persisted quantizer: written before a
/// re-calibration re-encodes them, removed by the checkpoint that saves the new quantizer.
const CODES_DIRTY_MARKER: &str = "codes.dirty";

fn yes() -> bool {
    true
}

#[derive(Serialize, Deserialize, Default)]
pub(crate) struct ShardState {
    #[serde(default)]
    pub id_map: HashMap<u32, u32>,
    /// Written by versions before 4.3.0 only; derived from `id_map` since.
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub reverse_id_map: HashMap<u32, u32>,
    #[serde(default)]
    pub last_persisted_clock: u64,
    /// Newest WAL segment contained in this state. `None`: written before 4.3.0.
    #[serde(default)]
    pub wal_applied_through: Option<u64>,
    /// Memtable directory name inside the shard; `None` = the shard directory.
    #[serde(default)]
    pub memtable_dir: Option<String>,
    /// Payload store directory name inside the shard; `None` = the shard directory.
    #[serde(default)]
    pub payload_dir: Option<String>,
    /// Whether the memtable has an `index.snap`.
    #[serde(default = "yes")]
    pub has_index: bool,
    #[serde(default)]
    pub legacy_payload_exact: bool,
    /// Contains its part of the collection-wide log of versions before 4.3.0.
    #[serde(default)]
    pub log_merged: bool,
    #[serde(default)]
    pub chunks: Vec<ChunkState>,
}

impl ShardState {
    /// `Ok(None)` when there is no state yet. A state that cannot be read is an error:
    /// guessing would silently drop or mix up data.
    pub fn load(dir: &Path) -> Result<Option<Self>, String> {
        let path = dir.join(STATE_FILE);
        match std::fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map(Some)
                .map_err(|e| format!("{} is damaged: {e}", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(format!("Cannot read {}: {e}", path.display())),
        }
    }

    fn save(&self, dir: &Path) -> Result<(), String> {
        let bytes = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        write_atomic(&dir.join(STATE_FILE), &bytes)
            .map_err(|e| format!("Cannot write {}: {e}", dir.join(STATE_FILE).display()))
    }
}

/// Deletes the chunks of a collection that is about to be removed from tiered storage. The
/// collection is not loaded any more.
pub(crate) fn forget_chunks(collection_dir: &Path) {
    if !crate::chunk_backend::is_tiered() {
        return;
    }
    let shards = std::fs::read_dir(collection_dir).into_iter().flatten();
    for shard in shards.flatten().map(|e| e.path()).filter(|p| p.is_dir()) {
        match ShardState::load(&shard) {
            Ok(Some(state)) if !state.chunks.is_empty() => {
                let ids: Vec<String> = state.chunks.into_iter().map(|c| c.id).collect();
                crate::chunk_backend::create_backend(shard).forget(&ids);
            }
            Ok(_) => {}
            Err(e) => tracing::warn!("Its chunks stay in tiered storage: {e}"),
        }
    }
}

/// Which entries of a log written before 4.3.0 still have to be applied.
#[derive(Clone, Copy)]
struct LegacyLog {
    /// Clock of the state the log is applied to.
    loaded_clock: u64,
}

/// Applies WAL entries to a memtable without logging them again.
pub(crate) struct Replayer<'a, M: Metric> {
    mem: &'a Memtable<M>,
    chunks: &'a ChunkSet,
    legacy: Option<LegacyLog>,
    /// Nodes to link once every entry is applied.
    touched: HashSet<u32>,
    /// Clock of the last delete per user id.
    pub deletes: HashMap<u32, u64>,
    pub max_clock: u64,
    pub applied: u64,
    failed: u64,
}

impl<'a, M: Metric> Replayer<'a, M> {
    fn new(mem: &'a Memtable<M>, chunks: &'a ChunkSet, legacy: Option<LegacyLog>) -> Self {
        Self {
            mem,
            chunks,
            legacy,
            touched: HashSet::new(),
            deletes: HashMap::new(),
            max_clock: 0,
            applied: 0,
            failed: 0,
        }
    }

    pub fn segment(&mut self, path: &Path) -> Result<(), String> {
        let report = Wal::replay(path, |entry| self.apply(entry))
            .map_err(|e| format!("Cannot replay {}: {e}", path.display()))?;
        if report.corrupt_regions > 0 {
            tracing::error!(
                "{}: {} damaged region(s) skipped during replay",
                path.display(),
                report.corrupt_regions
            );
        }
        Ok(())
    }

    fn known(&self, user: u32) -> bool {
        self.mem.internal(user).is_some() || self.chunks.holder(user).is_some()
    }

    fn apply(&mut self, entry: WalEntry) {
        match entry {
            WalEntry::Insert {
                id,
                vector,
                metadata,
                logical_clock,
            } => self.insert(id, &vector, metadata, logical_clock),
            WalEntry::Insert64 {
                id,
                vector,
                metadata,
                logical_clock,
            } => {
                if let Ok(id) = u32::try_from(id) {
                    self.insert(id, &vector, metadata, logical_clock);
                } else {
                    self.failed += 1;
                }
            }
            WalEntry::Delete { id, logical_clock } => {
                let Ok(id) = u32::try_from(id) else { return };
                self.max_clock = self.max_clock.max(logical_clock);
                if let Some(l) = self.legacy {
                    let resurrected = self
                        .mem
                        .internal(id)
                        .is_some_and(|i| self.touched.contains(&i));
                    if logical_clock <= l.loaded_clock && !resurrected && self.known(id) {
                        return;
                    }
                }
                self.deletes.insert(id, logical_clock);
                if let Some(internal) = self.mem.remove(id) {
                    self.touched.remove(&internal);
                } else {
                    self.chunks.kill(id);
                }
                self.applied += 1;
            }
            WalEntry::UpdatePayload {
                id,
                metadata,
                logical_clock,
            } => {
                let Ok(id) = u32::try_from(id) else { return };
                self.max_clock = self.max_clock.max(logical_clock);
                let Some(internal) = self.mem.internal(id) else {
                    return;
                };
                if self.legacy.is_some_and(|l| {
                    logical_clock <= l.loaded_clock && !self.touched.contains(&internal)
                }) {
                    return;
                }
                if self
                    .mem
                    .index
                    .update_payload_metadata(internal, &metadata)
                    .is_err()
                {
                    self.mem.index.index_metadata(internal, metadata);
                }
                self.applied += 1;
            }
        }
    }

    fn insert(&mut self, id: u32, vector: &[f64], metadata: HashMap<String, String>, clock: u64) {
        self.max_clock = self.max_clock.max(clock);
        if let Some(l) = self.legacy {
            // Already in the loaded state, unless this replay put it there.
            let restored = self
                .mem
                .internal(id)
                .is_some_and(|i| self.touched.contains(&i));
            if clock <= l.loaded_clock && !restored && self.known(id) {
                return;
            }
        }
        let layout = &self.mem.layout;
        if vector.len() < layout.dimension {
            self.failed += 1;
            return;
        }
        let vector = &vector[..layout.dimension];
        let view = mrl_prefix::<M>(vector, layout.index_dim);
        match self.mem.store_vector(id, vector, &view) {
            Ok((internal, _)) => {
                self.mem.index.index_metadata(internal, metadata);
                self.mem.publish(id, internal);
                self.chunks.kill(id);
                self.deletes.remove(&id);
                self.touched.insert(internal);
                self.applied += 1;
            }
            Err(e) => {
                tracing::error!("Replay: point {id} not restored: {e}");
                self.failed += 1;
            }
        }
    }

    /// Links the restored nodes into the graph.
    pub fn finish(&mut self) -> Result<(), String> {
        let mut ids: Vec<u32> = self.touched.drain().collect();
        ids.sort_unstable();
        self.mem.index.link_nodes_parallel(&ids)?;
        if self.failed > 0 {
            tracing::error!("Replay: {} entries could not be applied", self.failed);
        }
        Ok(())
    }
}

/// Everything `open` recovers from a shard directory.
pub(crate) struct Recovered<M: Metric> {
    pub mem: Memtable<M>,
    pub chunks: ChunkSet,
    pub payload: PayloadStore,
    pub payload_dir: Option<String>,
    pub wal: Wal,
    pub last_clock: u64,
    /// Something was replayed or converted: the next checkpoint has work to do.
    pub dirty: bool,
    /// Deletes found in this shard's log (id → clock), for merging a legacy unified log.
    pub replayed_deletes: HashMap<u32, u64>,
    /// Clock of the loaded state, before replay.
    pub loaded_clock: u64,
    pub log_merged: bool,
}

pub(crate) struct RecoverParams<'a> {
    pub name: &'a str,
    pub data_dir: &'a Path,
    pub wal_path: &'a Path,
    pub layout: StorageLayout,
    pub config: &'a Arc<GlobalConfig>,
    pub sync_mode: hyperspace_store::wal::WalSyncMode,
    pub zstd_level: i32,
    /// Zonal storage lives in RAM only: snapshots cannot hold it, the log has to.
    pub wal_only: bool,
}

/// Restores a shard from its directory. Blocking.
pub(crate) fn recover<M: Metric>(p: &RecoverParams<'_>) -> Result<Recovered<M>, String> {
    let started = Instant::now();
    let loaded = if p.wal_only {
        None
    } else {
        ShardState::load(p.data_dir)?
    };
    let had_state = loaded.is_some();
    let snap_in_root = p.data_dir.join(SNAPSHOT_FILE).exists() && !p.wal_only;
    let log_bytes = Wal::frozen_segments(p.wal_path)
        .into_iter()
        .map(|(_, path)| path)
        .chain([p.wal_path.to_path_buf()])
        .filter_map(|path| std::fs::metadata(path).ok())
        .map(|m| m.len())
        .sum::<u64>();
    // A snapshot without a state file: with an empty log it is a pre-id-map collection
    // (user id = internal id). Otherwise a crash hit between the two files of an old
    // snapshot; its id map is unknown, but the log was never trimmed and has every point.
    let identity_snapshot = !had_state && snap_in_root && log_bytes == 0;
    let mut state = loaded.unwrap_or(ShardState {
        has_index: false,
        ..ShardState::default()
    });
    let applied_through = state.wal_applied_through;
    let is_legacy = had_state && applied_through.is_none();
    let loaded_clock = state.last_persisted_clock;

    let payload_path = state
        .payload_dir
        .as_ref()
        .map_or_else(|| p.data_dir.to_path_buf(), |d| p.data_dir.join(d));
    let payload = PayloadStore::open(&payload_path, p.zstd_level)
        .map_err(|e| format!("Cannot open payload store {}: {e}", payload_path.display()))?;

    let backend = crate::chunk_backend::create_backend(p.data_dir.to_path_buf());
    let (mem, chunk_list) = if is_legacy {
        load_legacy::<M>(p, &mut state)?
    } else {
        let dir = state
            .memtable_dir
            .as_ref()
            .map_or_else(|| p.data_dir.to_path_buf(), |d| p.data_dir.join(d));
        let id_map = std::mem::take(&mut state.id_map);
        let mem = if state.has_index || identity_snapshot {
            let id_map = (!identity_snapshot).then_some(id_map);
            Memtable::load(&dir, &dir.join(SNAPSHOT_FILE), p.layout, p.config, id_map)?
        } else {
            Memtable::fresh(&dir, p.layout, p.config, 0)?
        };
        let chunks = std::mem::take(&mut state.chunks)
            .into_iter()
            .map(|c| Chunk::from_state(c, p.data_dir))
            .collect::<Result<Vec<_>, _>>()?;
        (mem, chunks)
    };
    let mut mem = mem;
    mem.legacy_payload_exact =
        state.legacy_payload_exact || (is_legacy && p.layout.mode != QuantizationMode::None);
    let chunks = ChunkSet::new(chunk_list, backend);

    if mem.dir.join(CODES_DIRTY_MARKER).exists() {
        reencode(&mem, &payload, p.name)?;
    }

    // Segments the state already contains (a crash before they were deleted).
    let mut segments = Wal::frozen_segments(p.wal_path);
    if let Some(through) = applied_through {
        segments.retain(|(seq, path)| {
            let applied = *seq <= through;
            if applied {
                let _ = std::fs::remove_file(path);
            }
            !applied
        });
    }
    let (max_clock, replayed_deletes, applied) = {
        let mut replay = Replayer::new(
            &mem,
            &chunks,
            is_legacy.then_some(LegacyLog { loaded_clock }),
        );
        for (_, path) in &segments {
            replay.segment(path)?;
        }
        if p.wal_path.exists() {
            replay.segment(p.wal_path)?;
        }
        replay.finish()?;
        (
            replay.max_clock,
            std::mem::take(&mut replay.deletes),
            replay.applied,
        )
    };
    // A blob outlives its point when the crash hit between the two removals.
    for id in replayed_deletes.keys() {
        if payload.has_payload(*id) {
            let _ = payload.remove(*id);
        }
    }

    let mut wal = Wal::new(p.wal_path, p.sync_mode)
        .map_err(|e| format!("Cannot open {}: {e}", p.wal_path.display()))?;
    if let Some(through) = applied_through {
        wal.set_min_segment(through);
    }
    if !p.wal_only && !is_legacy && had_state {
        remove_orphans(p.data_dir, &mem, &chunks, state.payload_dir.as_deref());
    }
    if applied > 0 || is_legacy {
        tracing::info!(
            "[{}] recovered {} points ({} log entries applied) in {:?}",
            p.name,
            mem.len() + chunks.live_count(),
            applied,
            started.elapsed()
        );
    }
    Ok(Recovered {
        mem,
        chunks,
        payload,
        payload_dir: state.payload_dir,
        wal,
        last_clock: loaded_clock.max(max_clock),
        dirty: applied > 0 || is_legacy || !had_state,
        replayed_deletes,
        loaded_clock,
        log_merged: state.log_merged,
    })
}

/// Loads a shard written before 4.3.0, whose `state.json` lists neither chunks nor the
/// memtable directory. After a flush the memtable started over at internal id 0 while the
/// old mappings stayed in the id map, so a mapping only counts if both directions agree;
/// every other known user id lives in the newest chunk that has it.
fn load_legacy<M: Metric>(
    p: &RecoverParams<'_>,
    state: &mut ShardState,
) -> Result<(Memtable<M>, Vec<Chunk>), String> {
    let mut found: Vec<(std::time::SystemTime, PathBuf, ChunkManifest)> = Vec::new();
    for entry in std::fs::read_dir(p.data_dir)
        .map_err(|e| e.to_string())?
        .flatten()
    {
        let path = entry.path();
        if !path.is_dir() || !path.join(SNAPSHOT_FILE).exists() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with("chunk_") {
            continue;
        }
        match ChunkManifest::read(&path) {
            Ok(m) => {
                let at = std::fs::metadata(path.join(SNAPSHOT_FILE))
                    .and_then(|m| m.modified())
                    .unwrap_or(std::time::UNIX_EPOCH);
                found.push((at, path, m));
            }
            Err(e) => tracing::error!(
                "[{}] chunk {name} has no readable manifest and cannot be used: {e}",
                p.name
            ),
        }
    }
    found.sort_by_key(|f| std::cmp::Reverse(f.0));

    let id_map = std::mem::take(&mut state.id_map);
    let reverse = std::mem::take(&mut state.reverse_id_map);
    // The memtable moved to `memtable/` after the first flush, but its snapshot kept being
    // written to the shard directory.
    let mut dir = p.data_dir.to_path_buf();
    let snap = p.data_dir.join(SNAPSHOT_FILE);
    let moved = p.data_dir.join("memtable");
    if let (Ok(first), Ok(snap_meta)) = (
        std::fs::metadata(moved.join("chunk_0.hyp")),
        std::fs::metadata(&snap),
    ) {
        let created = first.created().or_else(|_| first.modified()).ok();
        if !found.is_empty() && snap_meta.modified().ok() > created {
            dir = moved;
        }
    }
    let valid: HashMap<u32, u32> = id_map
        .iter()
        .filter(|(user, internal)| {
            reverse.is_empty() || reverse.get(internal).is_none_or(|u| u == *user)
        })
        .map(|(u, i)| (*u, *i))
        .collect();
    let mem = if snap.exists() {
        Memtable::load(&dir, &snap, p.layout, p.config, Some(valid))?
    } else {
        Memtable::fresh(&dir, p.layout, p.config, 0)?
    };

    let mut taken: RoaringBitmap = mem.id_map.iter().map(|e| *e.key()).collect();
    let mut chunks = Vec::new();
    for (_, path, manifest) in found {
        let live: RoaringBitmap = manifest
            .ids
            .iter()
            .copied()
            .filter(|u| *u != u32::MAX && id_map.contains_key(u) && !taken.contains(*u))
            .collect();
        taken |= &live;
        let total = manifest.ids.iter().filter(|u| **u != u32::MAX).count() as u32;
        let mut chunk = Chunk {
            id: path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            path: path.clone(),
            centroid: Vec::new(),
            total,
            ef: 0,
            live: parking_lot::RwLock::new(live),
        };
        let reader = ChunkReader {
            mode: p.layout.mode,
            config: p.config,
            dimension: p.layout.dimension,
        };
        let mut acc = CentroidAccumulator::new(p.layout.dimension);
        for (_, v, _) in reader.points::<M>(&chunk, &path, |_| true)? {
            acc.add(&v);
        }
        chunk.centroid = acc
            .finish()
            .unwrap_or_else(|| vec![0.0; p.layout.dimension]);
        chunks.push(chunk);
    }
    if !chunks.is_empty() {
        tracing::info!(
            "[{}] registered {} chunk(s) written before 4.3.0",
            p.name,
            chunks.len()
        );
    }
    let lost = id_map.keys().filter(|u| !taken.contains(**u)).count();
    if lost > 0 {
        tracing::warn!(
            "[{}] {lost} point(s) of state.json are in neither the index nor a chunk; looking for them in the write-ahead log",
            p.name
        );
    }
    Ok((mem, chunks))
}

/// Rewrites every code with the persisted quantizer: an interrupted run may have stored
/// some with a quantizer that was never saved.
fn reencode<M: Metric>(
    mem: &Memtable<M>,
    payload: &PayloadStore,
    name: &str,
) -> Result<(), String> {
    let mut missing = 0usize;
    for entry in &mem.id_map {
        let internal = *entry.value();
        if let Some(v) = mem.exact_coords(internal, payload) {
            let view = mrl_prefix::<M>(&v, mem.layout.index_dim);
            mem.index.update_storage(internal, &view)?;
        } else {
            missing += 1;
        }
    }
    tracing::info!(
        "[{name}] re-encoded {} vectors after an interrupted calibration ({missing} without an exact copy)",
        mem.len()
    );
    Ok(())
}

/// Deletes directories left by an operation that never committed.
fn remove_orphans<M: Metric>(
    data_dir: &Path,
    mem: &Memtable<M>,
    chunks: &ChunkSet,
    payload_dir: Option<&str>,
) {
    let mut keep: HashSet<PathBuf> = chunks.all().iter().map(|c| c.path.clone()).collect();
    keep.insert(mem.dir.clone());
    if let Some(d) = payload_dir {
        keep.insert(data_dir.join(d));
        let _ = std::fs::remove_file(data_dir.join("payloads.hyp"));
        let _ = std::fs::remove_file(data_dir.join("payload_index.hyp"));
    }
    for entry in std::fs::read_dir(data_dir).into_iter().flatten().flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        let unfinished = name.starts_with("chunk_") && name.ends_with(".part");
        if unfinished && path.is_file() {
            let _ = std::fs::remove_file(&path);
        }
        let ours = (name.starts_with("chunk_") && name.ends_with(".hyp"))
            || unfinished
            || name.starts_with("payloads_")
            || name.starts_with("idx_opt_")
            || name.starts_with("payload_compact_");
        if ours && path.is_dir() && !keep.contains(&path) {
            tracing::info!("Removing unreferenced directory {}", path.display());
            let _ = std::fs::remove_dir_all(&path);
        }
    }
}

/// Files of a memtable that lives directly in the shard directory.
fn root_memtable_files(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let name = p
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            (p.is_file() && name.starts_with("chunk_") && name.ends_with(".hyp"))
                || name == SNAPSHOT_FILE
                || name == "flat_l0.bin"
                || name == ExactVectorStore::DIR
        })
        .collect()
}

fn new_segment_dir(data_dir: &Path) -> (String, PathBuf) {
    let name = format!("chunk_{}.hyp", uuid::Uuid::new_v4());
    let path = data_dir.join(&name);
    (name, path)
}

/// Ends the exclusive section when dropped.
type Quiesced = OwnedRwLockWriteGuard<()>;

impl<M: Metric> ShardCore<M> {
    fn idle(&self) -> bool {
        self.config.get_queue_size() == 0
            && self.config.active_indexing.load(Ordering::Acquire) == 0
    }

    /// Stops writers with the indexer queue empty. Without `force` it gives up when the
    /// queue does not run dry by itself for a while.
    async fn quiesce(&self, force: bool) -> Option<Quiesced> {
        for _ in 0..50 {
            if self.idle() {
                let gate = Arc::clone(&self.write_gate).write_owned().await;
                if self.idle() {
                    return Some(gate);
                }
            }
            if force {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        if !force {
            return None;
        }
        let gate = Arc::clone(&self.write_gate).write_owned().await;
        while !self.idle() {
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
        Some(gate)
    }

    fn sync_stores(&self) -> Result<(), String> {
        self.mem.load_full().sync()?;
        self.payload_store
            .load_full()
            .sync()
            .map_err(|e| format!("Payload store sync failed: {e}"))
    }

    /// Persists the current memtable, chunks and id map, then trims the log. The caller
    /// holds the write gate exclusively with an idle indexer.
    fn commit(&self) -> Result<(), String> {
        let through = {
            let mut wal = self.wal.blocking_lock();
            wal.rotate().map_err(|e| format!("WAL rotation: {e}"))?;
            wal.last_segment()
        };
        // A failed commit leaves the directories to the orphan cleanup of the next start.
        let dead_chunks = self.chunks.take_dead();
        let mem = self.mem.load_full();
        let has_index = mem.index.count_nodes() > 0;
        if has_index {
            mem.index.save_snapshot(&mem.dir.join(SNAPSHOT_FILE))?;
        }
        self.sync_stores()?;
        let name_in_shard = |dir: &Path| {
            (dir != self.data_dir)
                .then(|| dir.file_name().map(|n| n.to_string_lossy().into_owned()))
                .flatten()
        };
        ShardState {
            id_map: mem.id_map.iter().map(|e| (*e.key(), *e.value())).collect(),
            reverse_id_map: HashMap::new(),
            last_persisted_clock: self.last_clock.load(Ordering::Acquire),
            wal_applied_through: Some(through),
            memtable_dir: name_in_shard(&mem.dir),
            payload_dir: self.payload_dir.lock().clone(),
            has_index,
            legacy_payload_exact: mem.legacy_payload_exact,
            log_merged: self.log_merged.load(Ordering::Acquire),
            chunks: self
                .chunks
                .all()
                .iter()
                .map(|c| c.to_state())
                .collect::<Result<_, _>>()?,
        }
        .save(&self.data_dir)?;
        self.dirty.store(false, Ordering::Release);
        let _ = std::fs::remove_file(mem.dir.join(CODES_DIRTY_MARKER));
        if !dead_chunks.is_empty() {
            self.chunks.delete(&dead_chunks);
        }
        for path in self.stale_payloads.lock().drain(..) {
            let _ = if path.is_dir() {
                std::fs::remove_dir_all(&path)
            } else {
                std::fs::remove_file(&path)
            };
        }
        for (seq, path) in Wal::frozen_segments(&self.wal_path) {
            if seq <= through {
                let _ = std::fs::remove_file(path);
            }
        }
        self.graph.save()
    }

    async fn blocking<T: Send + 'static>(
        self: &Arc<Self>,
        f: impl FnOnce(&Arc<Self>) -> Result<T, String> + Send + 'static,
    ) -> Result<T, String> {
        let core = Arc::clone(self);
        tokio::task::spawn_blocking(move || f(&core))
            .await
            .map_err(|e| format!("Storage task failed: {e}"))?
    }

    /// Persists everything written so far and trims the log. Returns `false` if it was
    /// skipped (nothing new, or the indexer is busy and `force` is not set).
    pub(crate) async fn checkpoint(self: &Arc<Self>, force: bool) -> Result<bool, String> {
        let _maintenance = self.maintenance.lock().await;
        self.ensure_open()?;
        if self.wal_only {
            let ticket = self
                .wal
                .lock()
                .await
                .commit_ticket()
                .map_err(|e| format!("WAL sync: {e}"))?;
            return self
                .blocking(move |_| ticket.wait().map_err(|e| format!("WAL sync: {e}")))
                .await
                .map(|()| true);
        }
        if !self.dirty.load(Ordering::Acquire) {
            return Ok(false);
        }
        // Most dirty pages go to disk before writers are paused.
        self.blocking(|core| core.sync_stores()).await?;
        let Some(gate) = self.quiesce(force).await else {
            return Ok(false);
        };
        self.blocking(move |core| {
            let _gate = gate;
            core.commit()
        })
        .await?;
        Ok(true)
    }

    /// Copies this shard to `dir` as a directory that can be opened. Writers are paused while
    /// the files that change are copied; chunks never change and are copied after that.
    pub(crate) async fn back_up(self: &Arc<Self>, dir: &Path) -> Result<usize, String> {
        let copy = |from: &Path, to: &Path| {
            crate::storage_util::copy_tree(from, to)
                .map_err(|e| format!("Cannot copy {}: {e}", from.display()))
        };
        // No chunk can be replaced or deleted before this is released.
        let _maintenance = self.maintenance.lock().await;
        self.ensure_open()?;
        // Most dirty pages go to disk before writers are paused.
        self.blocking(|core| core.sync_stores()).await?;
        let gate = self
            .quiesce(true)
            .await
            .ok_or_else(|| "indexer busy".to_string())?;
        let target = dir.to_path_buf();
        let points = self
            .blocking(move |core| {
                let _gate = gate;
                if core.wal_only {
                    let ticket = core.wal.blocking_lock().commit_ticket();
                    ticket
                        .and_then(|t| t.wait())
                        .map_err(|e| format!("WAL sync: {e}"))?;
                } else if core.dirty.load(Ordering::Acquire) {
                    core.commit()?;
                }
                std::fs::create_dir_all(&target).map_err(|e| e.to_string())?;
                let chunks: HashSet<PathBuf> =
                    core.chunks.all().iter().map(|c| c.path.clone()).collect();
                for entry in std::fs::read_dir(&core.data_dir).map_err(|e| e.to_string())? {
                    let entry = entry.map_err(|e| e.to_string())?;
                    // `.part`: transfers from and to tiered storage.
                    let transfer = entry.path().extension().is_some_and(|e| e == "part");
                    if !transfer && !chunks.contains(&entry.path()) {
                        copy(&entry.path(), &target.join(entry.file_name()))?;
                    }
                }
                Ok(core.mem.load().len() + core.chunks.live_count())
            })
            .await?;
        let target = dir.to_path_buf();
        self.blocking(move |core| {
            for chunk in core.chunks.all().iter() {
                // Tiered chunks are downloaded: a backup has to be complete by itself.
                copy(&core.chunks.local_path(chunk)?, &target.join(&chunk.id))?;
            }
            hyperspace_store::wal::sync_dir(&target).map_err(|e| e.to_string())
        })
        .await?;
        Ok(points)
    }

    /// Periodic work: checkpoint, and move a memtable that outgrew its budget to a chunk.
    pub(crate) async fn maintain(self: &Arc<Self>) -> Result<(), String> {
        if self.should_seal() {
            let _maintenance = self.maintenance.lock().await;
            self.ensure_open()?;
            if self.should_seal() {
                // Includes a checkpoint. Waits for the indexer with writers paused: under a
                // constant load it never runs idle by itself and memory would keep growing.
                return self.seal(None).await;
            }
        }
        let backlog = self.wal.lock().await.size();
        let force = backlog > self.wal_segment_bytes.saturating_mul(2);
        self.checkpoint(force).await.map(drop)
    }

    fn should_seal(&self) -> bool {
        if self.wal_only {
            return false;
        }
        let mem = self.mem.load();
        mem.len() >= self.seal_min_vectors
            && mem.estimated_bytes(self.config.get_m()) > self.memtable_budget
    }

    /// Turns the memtable into an immutable chunk and starts an empty one. The caller
    /// holds the maintenance lock and may pass an already closed gate.
    async fn seal(self: &Arc<Self>, gate: Option<Quiesced>) -> Result<(), String> {
        let gate = match gate {
            Some(g) => g,
            None => self
                .quiesce(true)
                .await
                .ok_or_else(|| "indexer busy".to_string())?,
        };
        self.blocking(move |core| {
            let _gate = gate;
            core.seal_blocking()
        })
        .await
    }

    fn seal_blocking(&self) -> Result<(), String> {
        let started = Instant::now();
        let mem = self.mem.load_full();
        if mem.len() == 0 {
            return Ok(());
        }
        let in_root = mem.dir == self.data_dir;
        let (chunk_id, chunk_dir) = if in_root {
            // The very first memtable shares the shard directory: give it its own.
            let (id, dir) = new_segment_dir(&self.data_dir);
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            for file in root_memtable_files(&self.data_dir) {
                let to = dir.join(file.file_name().unwrap_or_default());
                if file.is_dir() {
                    std::fs::create_dir_all(&to).map_err(|e| e.to_string())?;
                    for f in std::fs::read_dir(&file)
                        .map_err(|e| e.to_string())?
                        .flatten()
                    {
                        link_or_copy(&f.path(), &to.join(f.file_name()))
                            .map_err(|e| format!("Cannot link {}: {e}", f.path().display()))?;
                    }
                } else if to.extension().is_some_and(|x| x == "hyp") {
                    link_or_copy(&file, &to)
                        .map_err(|e| format!("Cannot link {}: {e}", file.display()))?;
                }
            }
            (id, dir)
        } else {
            let id = mem
                .dir
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            (id, mem.dir.clone())
        };
        // Copies (file systems without hard links) must see the final bytes.
        mem.sync()?;
        let nodes = mem.index.count_nodes() as u32;
        let ids: Vec<u32> = (0..nodes)
            .map(|i| mem.reverse.get(i).unwrap_or(u32::MAX))
            .collect();
        let live: RoaringBitmap = mem.id_map.iter().map(|e| *e.key()).collect();
        let payload = self.payload_store.load_full();
        let mut acc = CentroidAccumulator::new(self.dimension);
        for entry in &mem.id_map {
            acc.add(&mem.vector(*entry.value(), &payload));
        }
        ChunkManifest {
            element_size: u32::try_from(mem.layout.element_size).unwrap_or(u32::MAX),
            dimension: u32::try_from(mem.layout.index_dim).unwrap_or(u32::MAX),
            storage_f32: mem.layout.storage_f32,
            ids,
        }
        .write(&chunk_dir)
        .map_err(|e| format!("Cannot write chunk manifest: {e}"))?;
        mem.index.save_snapshot(&chunk_dir.join(SNAPSHOT_FILE))?;
        sync_dir(&chunk_dir).map_err(|e| e.to_string())?;

        let (_, next_dir) = new_segment_dir(&self.data_dir);
        let next = Memtable::fresh(&next_dir, self.layout, &self.config, 0)?;
        let total = live.len() as u32;
        // Searches read the memtable first and the chunk list second, so publishing the
        // chunk before the empty memtable never hides a point.
        self.chunks.push(Chunk {
            id: chunk_id.clone(),
            path: chunk_dir.clone(),
            centroid: acc.finish().unwrap_or_else(|| vec![0.0; self.dimension]),
            total,
            ef: mem.index.tuned_ef(),
            live: parking_lot::RwLock::new(live),
        });
        self.mem.store(Arc::new(next));
        // If this fails the old state still describes the old files, all of which remain;
        // the next checkpoint tries again.
        self.dirty.store(true, Ordering::Release);
        self.commit()?;
        if in_root {
            for file in root_memtable_files(&self.data_dir) {
                let _ = if file.is_dir() {
                    std::fs::remove_dir_all(&file)
                } else {
                    std::fs::remove_file(&file)
                };
            }
        }
        self.chunks.announce(&chunk_id, &chunk_dir);
        tracing::info!(
            "[{}] sealed {total} vectors into {chunk_id} in {:?}",
            self.name,
            started.elapsed()
        );
        Ok(())
    }

    fn reader(&self) -> ChunkReader<'_> {
        ChunkReader {
            mode: self.mode,
            config: &self.config,
            dimension: self.dimension,
        }
    }

    /// User ids whose metadata match a vacuum filter.
    pub(crate) async fn matching_ids(
        self: &Arc<Self>,
        filter: VacuumFilterQuery,
    ) -> Result<Vec<u32>, String> {
        self.blocking(move |core| {
            let mem = core.mem.load_full();
            let mut out: Vec<u32> = mem
                .id_map
                .iter()
                .filter(|e| {
                    Self::matches_vacuum_filter(&mem.index.metadata_by_id(*e.value()), &filter)
                })
                .map(|e| *e.key())
                .collect();
            for chunk in core.chunks.all().iter() {
                let dir = core.chunks.local_path(chunk)?;
                out.extend(
                    core.reader()
                        .metadata::<M>(chunk, &dir)?
                        .into_iter()
                        .filter(|(_, meta)| Self::matches_vacuum_filter(meta, &filter))
                        .map(|(id, _)| id),
                );
            }
            Ok(out)
        })
        .await
    }

    /// Builds a new graph over the live points, without tombstones and with a freshly
    /// trained quantizer, while writes continue; then switches over.
    pub(crate) async fn rebuild(self: &Arc<Self>) -> Result<(), String> {
        if self.wal_only {
            return Err("RebuildIndex does not support HS_ZONAL_QUANTIZATION".into());
        }
        let started = Instant::now();
        let _maintenance = self.maintenance.lock().await;
        self.ensure_open()?;

        // Everything up to `base` is in the memtable being copied; later segments are
        // replayed onto the copy. No checkpoint can delete them: it needs `maintenance`.
        let gate = self
            .quiesce(true)
            .await
            .ok_or_else(|| "indexer busy".to_string())?;
        let mut base = self.rotate_wal().await?;
        let old = self.mem.load_full();
        let mut order: Vec<u32> = old.id_map.iter().map(|e| *e.value()).collect();
        // Id order. Inserting in BFS order of the old graph (cluster by cluster) was
        // measured to degrade the new graph: recall 99.67% -> 98.70%, QPS -34%.
        order.sort_unstable();
        let users: Vec<u32> = order
            .iter()
            .map(|&i| old.reverse.get(i).unwrap_or(u32::MAX))
            .collect();
        drop(gate);

        let (_, new_dir) = new_segment_dir(&self.data_dir);
        let result = async {
            let dir = new_dir.clone();
            let source = Arc::clone(&old);
            let new_mem = Arc::new(
                self.blocking(move |core| core.build_copy(&source, &order, &users, &dir))
                    .await?,
            );
            // Catch up without stopping writers until little is left.
            for _ in 0..8 {
                if self.wal.lock().await.pending_entries() < 1_000 {
                    break;
                }
                let through = self.rotate_wal().await?;
                self.catch_up(&new_mem, base, through).await?;
                base = through;
            }
            let gate = self
                .quiesce(true)
                .await
                .ok_or_else(|| "indexer busy".to_string())?;
            let through = self.rotate_wal().await?;
            self.catch_up(&new_mem, base, through).await?;
            self.blocking(move |core| {
                let _gate = gate;
                let previous = core.mem.swap(Arc::clone(&new_mem));
                core.dirty.store(true, Ordering::Release);
                if let Err(e) = core.compact_payloads() {
                    tracing::error!("[{}] payload compaction skipped: {e}", core.name);
                }
                core.commit()?;
                core.remove_memtable_files(&previous);
                Ok(())
            })
            .await
        }
        .await;
        if let Err(e) = result {
            // Unless the swap already happened the half-built copy is garbage.
            if self.mem.load().dir != new_dir {
                let _ = std::fs::remove_dir_all(&new_dir);
            }
            return Err(e);
        }
        if let Some(cache) = &self.cache {
            cache.clear();
        }
        tracing::info!(
            "[{}] rebuilt {} vectors in {:?}",
            self.name,
            self.mem.load().len(),
            started.elapsed()
        );
        Ok(())
    }

    fn remove_memtable_files(&self, old: &Memtable<M>) {
        if old.dir == self.data_dir {
            for file in root_memtable_files(&self.data_dir) {
                let _ = if file.is_dir() {
                    std::fs::remove_dir_all(&file)
                } else {
                    std::fs::remove_file(&file)
                };
            }
        } else {
            let _ = std::fs::remove_dir_all(&old.dir);
        }
    }

    async fn rotate_wal(&self) -> Result<u64, String> {
        let mut wal = self.wal.lock().await;
        wal.rotate().map_err(|e| format!("WAL rotation: {e}"))?;
        Ok(wal.last_segment())
    }

    /// Applies the segments `(after, through]` to a memtable that is not in use yet.
    async fn catch_up(
        self: &Arc<Self>,
        mem: &Arc<Memtable<M>>,
        after: u64,
        through: u64,
    ) -> Result<(), String> {
        let mem = Arc::clone(mem);
        self.blocking(move |core| {
            let mut replay = Replayer::new(&mem, &core.chunks, None);
            for (seq, path) in Wal::frozen_segments(&core.wal_path) {
                if seq > after && seq <= through {
                    replay.segment(&path)?;
                }
            }
            replay.finish()
        })
        .await
    }

    /// Copies the points `order` (internal ids of `old`, owned by `users`) into a new
    /// memtable in `dir`.
    fn build_copy(
        &self,
        old: &Memtable<M>,
        order: &[u32],
        users: &[u32],
        dir: &Path,
    ) -> Result<Memtable<M>, String> {
        let env_usize = |k: &str| {
            std::env::var(k)
                .ok()
                .and_then(|v| v.trim().parse::<usize>().ok())
                .filter(|&v| v > 0)
        };
        // The collection's own M (a wider graph doubles layer-0 memory and slows every
        // later search); a deeper build beam is cheap and improves recall.
        let build_config = Arc::new(GlobalConfig::new());
        build_config.set_m(env_usize("HS_REBUILD_M").unwrap_or_else(|| self.config.get_m()));
        build_config.set_ef_construction(
            env_usize("HS_REBUILD_EF_CONSTRUCT")
                .unwrap_or_else(|| self.config.get_ef_construction().max(200)),
        );
        build_config.set_ef_search(self.config.get_ef_search());

        let payload = self.payload_store.load_full();
        let points = order.iter().zip(users).map(|(&internal, &user)| {
            (
                user,
                old.vector(internal, &payload),
                old.index.metadata_by_id(internal),
            )
        });
        let samples = training_samples::<M>(&self.layout, order.len(), |i| {
            old.vector(order[i], &payload)
        });
        let id_map = write_segment::<M>(dir, &self.layout, &build_config, points, &samples)?;
        if id_map.is_empty() {
            return Memtable::fresh(dir, self.layout, &self.config, 0);
        }
        // Reload with the live configuration: the build beam must not stick.
        Memtable::load(
            dir,
            &dir.join(SNAPSHOT_FILE),
            self.layout,
            &self.config,
            Some(id_map),
        )
    }

    /// Rewrites the payload store without blobs of deleted points. The caller holds the
    /// write gate and commits afterwards.
    fn compact_payloads(&self) -> Result<(), String> {
        let old = self.payload_store.load_full();
        let old_dir = self.payload_dir.lock().clone();
        if old.slot_count() == 0 {
            return Ok(());
        }
        let name = format!("payloads_{}", uuid::Uuid::new_v4());
        let dir = self.data_dir.join(&name);
        let new = PayloadStore::open(&dir, old.zstd_level()).map_err(|e| e.to_string())?;
        let mem = self.mem.load_full();
        let copy = |user: u32| {
            new.compact_copy_from(&old, user)
                .map_err(|e| format!("payload of {user}: {e}"))
        };
        for entry in &mem.id_map {
            copy(*entry.key())?;
        }
        for chunk in self.chunks.all().iter() {
            for user in chunk.live.read().iter() {
                copy(user)?;
            }
        }
        new.sync().map_err(|e| e.to_string())?;
        self.payload_store.store(Arc::new(new));
        *self.payload_dir.lock() = Some(name);
        // The new directory is referenced by the commit that follows; the old files are
        // dropped by the next start if this process dies before that.
        let previous = old_dir.map_or_else(
            || {
                vec![
                    self.data_dir.join("payloads.hyp"),
                    self.data_dir.join("payload_index.hyp"),
                ]
            },
            |d| vec![self.data_dir.join(d)],
        );
        self.stale_payloads.lock().extend(previous);
        Ok(())
    }

    /// Repartitions every point into `partitions` chunks by similarity.
    pub(crate) async fn compact_semantic(
        self: &Arc<Self>,
        partitions: usize,
    ) -> Result<String, String> {
        const MIN_POINTS: usize = 16;
        if self.wal_only {
            return Err("Semantic compaction is not available for this collection".into());
        }
        let _maintenance = self.maintenance.lock().await;
        self.ensure_open()?;
        let count = self.mem.load().len() + self.chunks.live_count();
        if count < MIN_POINTS {
            return Ok(format!(
                "Not enough vectors ({count}) for semantic compaction (minimum {MIN_POINTS} required)"
            ));
        }
        self.seal(None).await?;
        let old = self.chunks.all();
        let sources = Arc::clone(&old);
        let (report, new_chunks) = self
            .blocking(move |core| {
                let mut points = Vec::new();
                for chunk in sources.iter() {
                    let dir = core.chunks.local_path(chunk)?;
                    points.extend(core.reader().points::<M>(chunk, &dir, |_| true)?);
                }
                points.sort_unstable_by_key(|(id, _, _)| *id);
                crate::semantic_compactor::SemanticCompactor::compact_vectors::<M>(
                    &points,
                    partitions.clamp(2, 64),
                    &core.data_dir,
                    &core.layout,
                    &core.config,
                )
            })
            .await?;

        let gate = self
            .quiesce(true)
            .await
            .ok_or_else(|| "indexer busy".to_string())?;
        self.blocking(move |core| {
            let _gate = gate;
            // Points written or deleted meanwhile are no longer owned by the old chunks.
            let mut current = RoaringBitmap::new();
            for chunk in old.iter() {
                current |= &*chunk.live.read();
            }
            let new_chunks: Vec<Arc<Chunk>> = new_chunks.into_iter().map(Arc::new).collect();
            for chunk in &new_chunks {
                *chunk.live.write() &= &current;
            }
            core.chunks.replace(new_chunks.clone());
            core.dirty.store(true, Ordering::Release);
            core.commit()?;
            let old: Vec<PathBuf> = old.iter().map(|c| c.path.clone()).collect();
            core.chunks.delete(&old);
            for chunk in &new_chunks {
                core.chunks.announce(&chunk.id, &chunk.path);
            }
            Ok(())
        })
        .await?;
        Ok(format!(
            "Semantic compaction completed: {} vectors repartitioned into {} Voronoi chunks in {} ms (clustering: {} ms)",
            report.total_vectors, report.compacted_chunks, report.total_time_ms, report.clustering_time_ms
        ))
    }

    /// Records that a re-calibration is about to change stored codes.
    pub(crate) fn mark_codes_dirty(&self, mem: &Memtable<M>) -> Result<(), String> {
        self.dirty.store(true, Ordering::Release);
        write_atomic(&mem.dir.join(CODES_DIRTY_MARKER), b"1").map_err(|e| e.to_string())
    }

    pub(crate) fn disk_usage(&self) -> u64 {
        dir_size(&self.data_dir)
    }
}

/// Exact vectors (index view) to train a quantizer on; empty for modes without training.
pub(crate) fn training_samples<M: Metric>(
    layout: &StorageLayout,
    count: usize,
    vector: impl Fn(usize) -> Vec<f64>,
) -> Vec<Vec<f32>> {
    if !layout.mode.needs_training() || count == 0 {
        return Vec::new();
    }
    let limit = crate::tuning::AUTO_CALIBRATE_MAX_SAMPLES.min(count);
    (0..count)
        .step_by((count / limit).max(1))
        .take(limit)
        .map(|i| {
            mrl_prefix::<M>(&vector(i), layout.index_dim)
                .iter()
                .map(|&x| x as f32)
                .collect()
        })
        .collect()
}

/// Writes a complete index directory (vectors, exact copies, graph, snapshot) for `points`
/// and returns user id → internal id.
pub(crate) fn write_segment<M: Metric>(
    dir: &Path,
    layout: &StorageLayout,
    config: &Arc<GlobalConfig>,
    points: impl ExactSizeIterator<Item = (u32, Vec<f64>, HashMap<String, String>)>,
    samples: &[Vec<f32>],
) -> Result<HashMap<u32, u32>, String> {
    let count = points.len();
    if count == 0 {
        return Ok(HashMap::new());
    }
    std::fs::create_dir_all(dir).map_err(|e| format!("Cannot create {}: {e}", dir.display()))?;
    let store = Arc::new(hyperspace_store::VectorStore::new(dir, layout.element_size));
    let mut index = HnswIndex::<M>::new_with_storage_precision(
        store,
        layout.mode,
        Arc::clone(config),
        layout.storage_f32,
        layout.index_dim,
    );
    if !samples.is_empty() {
        let refs: Vec<&[f32]> = samples.iter().map(Vec::as_slice).collect();
        index.train_pq(&refs, 10);
    }
    let segment = Memtable::from_index(dir, index, *layout, count);
    let mut nodes = Vec::with_capacity(count);
    for (user, vector, metadata) in points {
        let view = mrl_prefix::<M>(&vector, layout.index_dim);
        let (internal, _) = segment
            .store_vector(user, &vector, &view)
            .map_err(|e| format!("point {user}: {e}"))?;
        segment.index.index_metadata(internal, metadata);
        segment.publish(user, internal);
        nodes.push(internal);
    }
    segment.index.link_nodes_parallel(&nodes)?;
    segment.index.save_snapshot(&dir.join(SNAPSHOT_FILE))?;
    segment.sync()?;
    Ok(segment
        .id_map
        .iter()
        .map(|e| (*e.key(), *e.value()))
        .collect())
}
