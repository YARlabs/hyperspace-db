mod search;

use crate::collection::CollectionImpl;
use crate::manager::CollectionMetadata;
use crate::storage_util::{replay_stream, run_blocking};
use crate::user_graph::UserGraph;
use async_trait::async_trait;
use hyperspace_core::{
    Collection, CollectionConfigUpdate, CollectionUsage, Durability, FilterExpr, HnswConfig,
    Metric, SearchParams, SearchResult, VacuumFilterQuery,
};
use hyperspace_proto::hyperspace::CollectionSchema;
use hyperspace_store::wal::{Wal, WalEntry};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use tokio::sync::broadcast;

/// Thread-Per-Core (Shared-Nothing) Sharded Collection for HyperspaceDB v4.0.0.
///
/// Divides vector storage, WriteBuffers, HNSW graphs, and Direct I/O blocks into N isolated shards.
/// Each CPU core processes shard-local ingestion and scatter-gather searches without cross-core locks.
pub struct ShardedCollection<M: Metric> {
    name: String,
    dimension: usize,
    mode: hyperspace_core::QuantizationMode,
    shards: Vec<Arc<CollectionImpl<M>>>,
    num_shards: usize,
    graph: UserGraph,
}

impl<M: Metric> ShardedCollection<M> {
    /// Creates a new `ShardedCollection` with the requested number of core shards.
    pub async fn new(
        name: String,
        node_id: String,
        col_dir: PathBuf,
        quant_mode: hyperspace_core::QuantizationMode,
        replication_tx: broadcast::Sender<crate::replication::Event>,
        dimension: usize,
        schema: CollectionSchema,
        num_shards_opt: Option<usize>,
    ) -> Result<Self, String> {
        let cpu_cores = std::thread::available_parallelism().map_or(8, std::num::NonZero::get);
        let requested_shards = num_shards_opt
            .unwrap_or_else(|| auto_shard_count(None))
            .max(1);

        // Shard routing is `id % num_shards`, so the shard count is part of the on-disk
        // layout. If shards already exist, they win over CPU count / HS_SHARDS — otherwise
        // a restart on a machine with a different core count (or a new k8s node) would
        // route IDs to the wrong shard and make existing vectors unreachable.
        let mut existing = 0usize;
        while col_dir.join(format!("shard_{existing}")).is_dir() {
            existing += 1;
        }
        let num_shards = if existing > 0 {
            if existing != requested_shards {
                tracing::warn!(
                    "[v4] '{name}' has {existing} shard(s) on disk; ignoring requested {requested_shards} (cores={cpu_cores}). Shard count is fixed at creation."
                );
            }
            existing
        } else {
            requested_shards
        };

        tracing::info!(
            "[v4.0.0 Thread-Per-Core] Initializing ShardedCollection '{name}' across {num_shards} core shard(s)"
        );

        let mut shards = Vec::with_capacity(num_shards);
        for i in 0..num_shards {
            let shard_dir = col_dir.join(format!("shard_{i}"));
            std::fs::create_dir_all(&shard_dir)
                .map_err(|e| format!("Failed to create shard dir {}: {e}", shard_dir.display()))?;
            let shard_wal = shard_dir.join("wal.log");

            let shard = CollectionImpl::<M>::new_shard(
                format!("{name}_shard_{i}"),
                node_id.clone(),
                shard_dir,
                shard_wal,
                quant_mode,
                replication_tx.clone(),
                dimension,
                schema.clone(),
                num_shards,
            )
            .await
            .map_err(|e| e.to_string())?;

            shards.push(Arc::new(shard));
        }

        for shard in &shards {
            let _ = shard.public_name.set(name.clone());
        }
        let shared_clocks = CollectionMetadata::counts_vectors(&col_dir);
        merge_unified_wal(&shards, &col_dir.join("wal.log"), shared_clocks).await?;

        let graph = run_blocking(|| {
            UserGraph::open(
                &col_dir,
                hyperspace_core::graph::GraphConfig::from_env(),
                crate::shard_open::strict_wal(),
                || {
                    // Versions before 4.2 numbered nodes in listing order.
                    let points = shards.iter().flat_map(|s| s.peek(s.count(), 0));
                    points.zip(0u32..).map(|((id, _, _), n)| (id, n)).collect()
                },
            )
        })?
        .announce_to(replication_tx, &name);

        Ok(Self {
            name,
            dimension,
            mode: quant_mode,
            shards,
            num_shards,
            graph,
        })
    }

    #[inline]
    fn get_shard_index(&self, id: u32) -> usize {
        (id as usize) % self.num_shards
    }

    /// Decomposes a global 64-bit ID into a target shard index and local 32-bit ID.
    /// This enables collections with > 5B to 21.2B+ vectors (e.g. 34.3B vectors across 8 shards)
    /// without converting internal HNSW graph pointers to 64-bit (saving gigabytes/terabytes of RAM).
    #[inline]
    pub fn decompose_id64(&self, id: u64) -> Result<(usize, u32), String> {
        let n = self.num_shards as u64;
        let shard_idx = (id % n) as usize;
        let local_id = id / n;
        if local_id > u32::MAX as u64 {
            return Err(format!(
                "ID {} exceeds shard capacity with {} shards (local_id {} > u32::MAX)",
                id, self.num_shards, local_id
            ));
        }
        Ok((shard_idx, local_id as u32))
    }

    /// Composes a global 64-bit ID from shard index and local 32-bit ID.
    #[inline]
    pub fn compose_id64(&self, shard_idx: usize, local_id: u32) -> u64 {
        (local_id as u64) * (self.num_shards as u64) + (shard_idx as u64)
    }

    /// Flushes all pending writes, waits for asynchronous indexing to finish,
    /// and saves an HNSW snapshot along with state.json for every shard.
    /// While set, strict mode does not sync every write. Only for filling a collection that is
    /// thrown away if this is interrupted; `flush_and_snapshot` makes it durable.
    pub(crate) fn set_importing(&self, on: bool) {
        for shard in &self.shards {
            shard.core.importing.store(on, Ordering::Release);
        }
    }

    pub async fn flush_and_snapshot(&self) -> Result<(), String> {
        // Indexing many points takes long; give up only when nothing moves any more.
        let mut last_progress = std::time::Instant::now();
        let mut last = (0, 0);
        loop {
            let q = self.queue_size();
            let w = self.write_buffer_size();
            let a = self.get_usage().active_indexing_tasks;
            if q == 0 && w == 0 && a == 0 {
                break;
            }
            if (q, w) != last {
                last = (q, w);
                last_progress = std::time::Instant::now();
            }
            tokio::time::sleep(std::time::Duration::from_millis(15)).await;
            if last_progress.elapsed().as_secs() > 180 {
                return Err("Timeout waiting for sharded index queue to drain".to_string());
            }
        }
        self.create_snapshot().await
    }

    /// Splits a validated batch by shard and writes the parts concurrently. Nothing is
    /// written unless every point is valid.
    async fn write_split(
        &self,
        vectors: &[(Vec<f64>, usize, u32, HashMap<String, String>)],
        clock: u64,
        durability: Durability,
    ) -> Result<(), String> {
        let mut parts: Vec<Vec<_>> = (0..self.num_shards).map(|_| Vec::new()).collect();
        for (vector, shard, id, meta) in vectors {
            parts[*shard].push(self.shards[*shard].prepare(*id, vector, meta.clone())?);
        }
        let writes = parts
            .into_iter()
            .zip(&self.shards)
            .filter(|(part, _)| !part.is_empty())
            .map(|(part, shard)| shard.write_points(part, clock, durability));
        for res in futures::future::join_all(writes).await {
            res?;
        }
        Ok(())
    }
}

/// Moves the writes of a collection-wide log into the shards. Versions before 4.3.0 logged
/// multi-shard collections there; each shard has its own log since.
///
/// Only deletes of `u32` ids went to the shard logs, with clocks of the shard that say little
/// about the order relative to writes. So a deleted point stays deleted if the collection log
/// wrote it once. If it was written again the delete may lie in between: the last version is
/// kept, because bringing back a deleted point does less harm than losing a live one.
async fn merge_unified_wal<M: Metric>(
    shards: &[Arc<CollectionImpl<M>>],
    path: &Path,
    // Shard clocks follow writes to the collection (4.2.3 and later).
    shared_clocks: bool,
) -> Result<(), String> {
    let mut files: Vec<PathBuf> = Wal::frozen_segments(path)
        .into_iter()
        .map(|(_, p)| p)
        .collect();
    if path.exists() {
        files.push(path.to_path_buf());
    }
    if files.is_empty() {
        return Ok(());
    }
    let n = shards.len() as u64;
    // Deletes and payload updates logged ids of both APIs; u32 ids are stored unchanged.
    let locate = |id: u64| match u32::try_from(id) {
        Ok(local) => ((id % n) as usize, local),
        Err(_) => ((id % n) as usize, (id / n) as u32),
    };
    for shard in shards {
        shard.core.importing.store(true, Ordering::Release);
    }
    let mut writes: HashMap<(usize, u32), u32> = HashMap::new();
    for file in &files {
        run_blocking(|| {
            Wal::replay(file, |entry| {
                let key = match entry {
                    WalEntry::Insert { id, .. } => ((u64::from(id) % n) as usize, id),
                    WalEntry::Insert64 { id, .. } => ((id % n) as usize, (id / n) as u32),
                    _ => return,
                };
                *writes.entry(key).or_default() += 1;
            })
        })
        .map_err(|e| format!("Cannot read {}: {e}", file.display()))?;
    }
    let mut restored = std::collections::HashSet::new();
    let mut count = 0usize;
    let mut unclear = std::collections::HashSet::new();
    for file in &files {
        let mut entries = replay_stream(file);
        while let Some(entry) = entries.recv().await {
            let entry = entry?;
            let (shard, id, insert, clock) = match entry {
                WalEntry::Insert {
                    id,
                    vector,
                    metadata,
                    logical_clock,
                } => (
                    (u64::from(id) % n) as usize,
                    id,
                    Some((vector, metadata)),
                    logical_clock,
                ),
                WalEntry::Insert64 {
                    id,
                    vector,
                    metadata,
                    logical_clock,
                } => (
                    (id % n) as usize,
                    (id / n) as u32,
                    Some((vector, metadata)),
                    logical_clock,
                ),
                WalEntry::Delete { id, logical_clock } => {
                    let (shard, local) = locate(id);
                    (shard, local, None, logical_clock)
                }
                WalEntry::UpdatePayload {
                    id,
                    metadata,
                    logical_clock,
                } => {
                    let (shard, local) = locate(id);
                    let known = shards[shard].contains(local);
                    let newer = logical_clock > shards[shard].loaded_clock;
                    if known && (newer || restored.contains(&(shard, local))) {
                        shards[shard].patch_point(local, metadata).await?;
                        count += 1;
                    }
                    continue;
                }
            };
            let target = &shards[shard];
            if target.log_merged.load(Ordering::Acquire) {
                continue; // before an interruption
            }
            let newer = clock > target.loaded_clock || restored.contains(&(shard, id));
            match insert {
                Some((vector, metadata)) => {
                    let deleted = target.replayed_deletes.lock().get(&id).copied();
                    let once = writes.get(&(shard, id)).is_none_or(|&times| times < 2);
                    if deleted.is_some_and(|d| d >= clock || (once && !shared_clocks)) {
                        if once {
                            continue;
                        }
                        unclear.insert((shard, id));
                    } else if !newer && target.contains(id) {
                        continue;
                    }
                    match target.prepare(id, &vector, metadata) {
                        Ok(point) => {
                            target
                                .write_points(vec![point], clock, Durability::Default)
                                .await?;
                            restored.insert((shard, id));
                        }
                        Err(e) => tracing::error!("Log entry for point {id} is invalid: {e}"),
                    }
                }
                None if newer => target.delete_points(&[id]).await?,
                None => continue,
            }
            count += 1;
        }
    }
    for shard in shards {
        shard.core.log_merged.store(true, Ordering::Release);
        shard.core.checkpoint(true).await?;
        shard.core.importing.store(false, Ordering::Release);
    }
    for file in &files {
        std::fs::remove_file(file).map_err(|e| format!("Cannot remove {}: {e}", file.display()))?;
    }
    if !unclear.is_empty() {
        tracing::warn!(
            "{} points were both deleted and written again before the upgrade. Their order is \
             not recorded, so they were kept",
            unclear.len()
        );
    }
    if count > 0 {
        tracing::info!("Moved {count} entries of a pre-4.3.0 collection log into the shards");
    }
    Ok(())
}

#[async_trait]
impl<M: Metric> Collection for ShardedCollection<M> {
    fn name(&self) -> &str {
        &self.name
    }

    fn last_clock(&self) -> u64 {
        self.shards
            .iter()
            .map(|s| s.last_clock())
            .max()
            .unwrap_or(0)
    }

    async fn insert(
        &self,
        vector: &[f64],
        id: u32,
        metadata: HashMap<String, String>,
        clock: u64,
        durability: Durability,
    ) -> Result<(), String> {
        self.shards[self.get_shard_index(id)]
            .insert(vector, id, metadata, clock, durability)
            .await
    }

    async fn insert_batch(
        &self,
        vectors: Vec<(Vec<f64>, u32, HashMap<String, String>)>,
        clock: u64,
        durability: Durability,
    ) -> Result<(), String> {
        let located: Vec<_> = vectors
            .into_iter()
            .map(|(v, id, meta)| (v, self.get_shard_index(id), id, meta))
            .collect();
        self.write_split(&located, clock, durability).await
    }

    async fn insert_u64(
        &self,
        vector: &[f64],
        id: u64,
        metadata: HashMap<String, String>,
        clock: u64,
        durability: Durability,
    ) -> Result<(), String> {
        let (shard, local_id) = self.decompose_id64(id)?;
        self.shards[shard]
            .insert(vector, local_id, metadata, clock, durability)
            .await
    }

    async fn insert_batch_u64(
        &self,
        vectors: Vec<(Vec<f64>, u64, HashMap<String, String>)>,
        clock: u64,
        durability: Durability,
    ) -> Result<(), String> {
        let located = vectors
            .into_iter()
            .map(|(v, id, meta)| {
                let (shard, local) = self.decompose_id64(id)?;
                Ok((v, shard, local, meta))
            })
            .collect::<Result<Vec<_>, String>>()?;
        self.write_split(&located, clock, durability).await
    }

    async fn delete(&self, id: u32) -> Result<(), String> {
        self.shards[self.get_shard_index(id)].delete(id).await
    }

    fn point_ids(&self) -> Vec<u32> {
        self.shards.iter().flat_map(|s| s.point_ids()).collect()
    }

    async fn close(&self) {
        for s in &self.shards {
            s.close().await;
        }
    }

    async fn delete_u64(&self, id: u64) -> Result<(), String> {
        let (shard, local_id) = self.decompose_id64(id)?;
        self.shards[shard].delete(local_id).await
    }

    async fn update_payload(
        &self,
        id: u32,
        metadata: HashMap<String, String>,
    ) -> Result<(), String> {
        self.shards[self.get_shard_index(id)]
            .update_payload(id, metadata)
            .await
    }

    fn metadata_by_id(&self, id: u32) -> HashMap<String, String> {
        let shard_idx = self.get_shard_index(id);
        self.shards[shard_idx].metadata_by_id(id)
    }

    async fn search(
        &self,
        vector: &[f64],
        filter: &HashMap<String, String>,
        complex_filters: &[FilterExpr],
        params: &SearchParams,
    ) -> Result<Vec<SearchResult>, String> {
        // u32 ids are routed by `id % shards` and stored unchanged in their shard.
        let mut hits: Vec<SearchResult> = self
            .scatter_gather(vector, filter, complex_filters, params)
            .await?
            .into_iter()
            .map(|(_, r)| r)
            .collect();
        if params.graph_depth > 0 && self.graph.is_active() {
            let connected = self.connected_points(vector, filter, complex_filters, params, &hits);
            let ids: Vec<u32> = connected.iter().map(|p| p.0).collect();
            let payloads = if params.include_payload {
                self.fetch_payloads(&ids).await
            } else {
                vec![None; ids.len()]
            };
            hits.extend(
                connected
                    .into_iter()
                    .zip(payloads)
                    .map(|((id, distance, metadata), payload)| (id, distance, metadata, payload)),
            );
        }
        Ok(hits)
    }

    async fn search_u64(
        &self,
        vector: &[f64],
        filter: &HashMap<String, String>,
        complex_filters: &[FilterExpr],
        params: &SearchParams,
    ) -> Result<Vec<hyperspace_core::SearchResultU64>, String> {
        // u64 ids are stored as `id / shards` in shard `id % shards`.
        Ok(self
            .scatter_gather(vector, filter, complex_filters, params)
            .await?
            .into_iter()
            .map(|(shard, (lid, d, m, p))| (self.compose_id64(shard, lid), d, m, p))
            .collect())
    }

    fn count(&self) -> usize {
        self.shards.iter().map(|s| s.count()).sum()
    }

    fn dimension(&self) -> usize {
        self.dimension
    }

    fn index_dimension(&self) -> usize {
        self.shards
            .first()
            .map_or(self.dimension, |s| s.index_dimension())
    }

    fn metric_name(&self) -> &'static str {
        M::name()
    }

    fn state_hash(&self) -> u64 {
        self.shards.iter().fold(0u64, |acc, s| acc ^ s.state_hash())
    }

    fn buckets(&self) -> Vec<u64> {
        let mut result = vec![0u64; crate::sync::SYNC_BUCKETS];
        for s in &self.shards {
            for (i, b) in s.buckets().into_iter().enumerate() {
                result[i] ^= b;
            }
        }
        result
    }

    fn cache_stats(&self) -> Result<String, String> {
        let caches: Vec<_> = self.shards.iter().filter_map(|s| s.cache_info()).collect();
        if caches.is_empty() {
            return Err("Cache not enabled".to_string());
        }
        serde_json::to_string(&hyperspace_cache::CacheStats::merge(&caches))
            .map_err(|e| e.to_string())
    }

    fn cache_clear(&self) -> Result<(), String> {
        self.shards.iter().try_for_each(|s| s.cache_clear())
    }

    fn cache_update_config(
        &self,
        policy: String,
        ann_threshold: Option<f64>,
    ) -> Result<(), String> {
        self.shards
            .iter()
            .try_for_each(|s| s.cache_update_config(policy.clone(), ann_threshold))
    }

    fn needs_calibration(&self) -> bool {
        self.shards.iter().any(|s| s.needs_calibration())
    }

    fn queue_size(&self) -> u64 {
        self.shards.iter().map(|s| s.queue_size()).sum()
    }

    fn write_buffer_size(&self) -> usize {
        self.shards.iter().map(|s| s.write_buffer_size()).sum()
    }

    fn quantization_mode(&self) -> hyperspace_core::QuantizationMode {
        self.mode
    }

    fn get_usage(&self) -> CollectionUsage {
        let mut total = CollectionUsage {
            disk_usage_bytes: 0,
            ram_usage_bytes: 0,
            active_indexing_tasks: 0,
        };
        for s in &self.shards {
            let u = s.get_usage();
            total.disk_usage_bytes += u.disk_usage_bytes;
            total.ram_usage_bytes += u.ram_usage_bytes;
            total.active_indexing_tasks += u.active_indexing_tasks;
        }
        total
    }

    fn get_hnsw_config(&self) -> HnswConfig {
        self.shards
            .first()
            .map(|s| s.get_hnsw_config())
            .unwrap_or(HnswConfig {
                ef_search: 64,
                ef_construction: 64,
                m: 16,
            })
    }

    fn update_config(&self, config: CollectionConfigUpdate) -> Result<(), String> {
        for s in &self.shards {
            s.update_config(config.clone())?;
        }
        Ok(())
    }

    async fn back_up(&self, dir: &std::path::Path) -> Result<usize, String> {
        let mut points = 0;
        for (i, shard) in self.shards.iter().enumerate() {
            points += shard.back_up(&dir.join(format!("shard_{i}"))).await?;
        }
        run_blocking(|| self.graph.copy_to(dir))?;
        Ok(points)
    }

    async fn create_snapshot(&self) -> Result<(), String> {
        let saves = self.shards.iter().map(|s| s.create_snapshot());
        for res in futures::future::join_all(saves).await {
            res?;
        }
        run_blocking(|| self.graph.save())
    }

    async fn optimize(&self) -> Result<(), String> {
        let mut futures = Vec::with_capacity(self.num_shards);
        for s in &self.shards {
            let s_ref = Arc::clone(s);
            futures.push(async move { s_ref.optimize().await });
        }
        for res in futures::future::join_all(futures).await {
            res?;
        }
        Ok(())
    }

    async fn optimize_with_filter(&self, filter: Option<VacuumFilterQuery>) -> Result<(), String> {
        let mut futures = Vec::with_capacity(self.num_shards);
        for s in &self.shards {
            let s_ref = Arc::clone(s);
            let f = filter.clone();
            futures.push(async move { s_ref.optimize_with_filter(f).await });
        }
        for res in futures::future::join_all(futures).await {
            res?;
        }
        Ok(())
    }

    fn peek(&self, limit: usize, offset: usize) -> Vec<(u32, Vec<f64>, HashMap<String, String>)> {
        let mut out = Vec::new();
        let mut skip = offset;
        for s in &self.shards {
            let count = s.count();
            if skip >= count {
                skip -= count;
                continue;
            }
            out.extend(s.peek(limit - out.len(), skip));
            skip = 0;
            if out.len() >= limit {
                break;
            }
        }
        out
    }

    /// Delta-sync bucket extraction. The default trait impl calls `peek(count, 0)` which on a
    /// sharded collection over-fetches `count` vectors from *every* shard; delegating to each
    /// shard keeps the work proportional to the shard size.
    fn peek_buckets(
        &self,
        bucket_indices: &[u32],
    ) -> Vec<(u32, Vec<f64>, HashMap<String, String>)> {
        let mut out = Vec::new();
        for s in &self.shards {
            out.extend(s.peek_buckets(bucket_indices));
        }
        out
    }

    fn get_points(&self, ids: &[u32]) -> Vec<(u32, Vec<f64>, HashMap<String, String>)> {
        let mut shard_buckets: Vec<Vec<(usize, u32)>> = vec![Vec::new(); self.num_shards];
        for (pos, &id) in ids.iter().enumerate() {
            let shard_idx = self.get_shard_index(id);
            shard_buckets[shard_idx].push((pos, id));
        }

        let active_shards: Vec<(usize, Vec<(usize, u32)>)> = shard_buckets
            .into_iter()
            .enumerate()
            .filter(|(_, reqs)| !reqs.is_empty())
            .collect();

        if active_shards.is_empty() {
            return Vec::new();
        }

        let shard_results: Vec<(
            Vec<(usize, u32)>,
            Vec<(u32, Vec<f64>, HashMap<String, String>)>,
        )> = if active_shards.len() == 1 {
            let (shard_idx, reqs) = active_shards.into_iter().next().unwrap();
            let local_ids: Vec<u32> = reqs.iter().map(|(_, lid)| *lid).collect();
            let points = self.shards[shard_idx].get_points(&local_ids);
            vec![(reqs, points)]
        } else {
            std::thread::scope(|s| {
                let handles: Vec<_> = active_shards
                    .into_iter()
                    .map(|(shard_idx, reqs)| {
                        s.spawn(move || {
                            let local_ids: Vec<u32> = reqs.iter().map(|(_, lid)| *lid).collect();
                            let points = self.shards[shard_idx].get_points(&local_ids);
                            (reqs, points)
                        })
                    })
                    .collect();
                handles.into_iter().map(|h| h.join().unwrap()).collect()
            })
        };

        let mut results = vec![None; ids.len()];
        for (reqs, points) in shard_results {
            let mut map: HashMap<u32, (Vec<f64>, HashMap<String, String>)> = points
                .into_iter()
                .map(|(lid, vec, meta)| (lid, (vec, meta)))
                .collect();
            for (pos, lid) in reqs {
                if let Some((vec, meta)) = map.remove(&lid) {
                    results[pos] = Some((lid, vec, meta));
                }
            }
        }

        results.into_iter().flatten().collect()
    }

    fn get_points_u64(&self, ids: &[u64]) -> Vec<(u64, Vec<f64>, HashMap<String, String>)> {
        let mut shard_buckets: Vec<Vec<(usize, u32)>> = vec![Vec::new(); self.num_shards];
        for (pos, &id) in ids.iter().enumerate() {
            if let Ok((shard_idx, local_id)) = self.decompose_id64(id) {
                shard_buckets[shard_idx].push((pos, local_id));
            }
        }

        let active_shards: Vec<(usize, Vec<(usize, u32)>)> = shard_buckets
            .into_iter()
            .enumerate()
            .filter(|(_, reqs)| !reqs.is_empty())
            .collect();

        if active_shards.is_empty() {
            return Vec::new();
        }

        let shard_results: Vec<(
            Vec<(usize, u32)>,
            Vec<(u32, Vec<f64>, HashMap<String, String>)>,
        )> = if active_shards.len() == 1 {
            let (shard_idx, reqs) = active_shards.into_iter().next().unwrap();
            let local_ids: Vec<u32> = reqs.iter().map(|(_, lid)| *lid).collect();
            let points = self.shards[shard_idx].get_points(&local_ids);
            vec![(reqs, points)]
        } else {
            std::thread::scope(|s| {
                let handles: Vec<_> = active_shards
                    .into_iter()
                    .map(|(shard_idx, reqs)| {
                        s.spawn(move || {
                            let local_ids: Vec<u32> = reqs.iter().map(|(_, lid)| *lid).collect();
                            let points = self.shards[shard_idx].get_points(&local_ids);
                            (reqs, points)
                        })
                    })
                    .collect();
                handles.into_iter().map(|h| h.join().unwrap()).collect()
            })
        };

        let mut results = vec![None; ids.len()];
        for (reqs, points) in shard_results {
            let mut map: HashMap<u32, (Vec<f64>, HashMap<String, String>)> = points
                .into_iter()
                .map(|(lid, vec, meta)| (lid, (vec, meta)))
                .collect();
            for (pos, lid) in reqs {
                if let Some((vec, meta)) = map.remove(&lid) {
                    let global_id = ids[pos];
                    results[pos] = Some((global_id, vec, meta));
                }
            }
        }

        results.into_iter().flatten().collect()
    }

    fn graph_stats(&self) -> (usize, usize, usize) {
        self.graph.stats()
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
            .shards
            .iter()
            .flat_map(|s| s.peek(s.count(), 0))
            .map(|(id, _, meta)| (id, meta));
        run_blocking(|| self.graph.induce(points, rules))
    }

    fn graph_neighbors(&self, id: u32, layer: usize, limit: usize) -> Result<Vec<u32>, String> {
        if self.graph.is_active() {
            return Ok(self.graph.neighbors(id, limit));
        }
        let shard_idx = self.get_shard_index(id);
        self.shards[shard_idx]
            .graph_neighbors(id, layer, limit)
            .or_else(|_| Ok(Vec::new()))
    }

    fn graph_parents(&self, id: u32, layer: usize, limit: usize) -> Result<Vec<u32>, String> {
        if self.graph.is_active() {
            return Ok(self.graph.parents(id, limit));
        }
        let shard = &self.shards[self.get_shard_index(id)];
        shard
            .graph_parents(id, layer, limit)
            .or_else(|_| Ok(Vec::new()))
    }

    fn graph_neighbor_distances(
        &self,
        source_id: u32,
        neighbor_ids: &[u32],
    ) -> Result<Vec<f64>, String> {
        if neighbor_ids.is_empty() {
            return Ok(Vec::new());
        }
        let mut all_ids = Vec::with_capacity(1 + neighbor_ids.len());
        all_ids.push(source_id);
        all_ids.extend_from_slice(neighbor_ids);
        let pts = self.get_points(&all_ids);
        let mut vec_map: HashMap<u32, Vec<f64>> =
            pts.into_iter().map(|(id, vec, _)| (id, vec)).collect();
        let Some(src_vec) = vec_map.remove(&source_id) else {
            return Ok(vec![0.0; neighbor_ids.len()]);
        };
        let mut out = Vec::with_capacity(neighbor_ids.len());
        for &nid in neighbor_ids {
            if nid == source_id {
                out.push(0.0);
            } else if let Some(n_vec) = vec_map.get(&nid) {
                out.push(M::distance(&src_vec, n_vec));
            } else {
                out.push(f64::MAX);
            }
        }
        Ok(out)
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
        let shard_idx = self.get_shard_index(start_id);
        self.shards[shard_idx]
            .graph_traverse(start_id, layer, max_depth, max_nodes, breadth_limit)
            .or_else(|_| Ok(vec![start_id]))
    }

    fn graph_clusters(
        &self,
        layer: usize,
        min_cluster_size: usize,
        max_clusters: usize,
        max_nodes: usize,
    ) -> Result<Vec<Vec<u32>>, String> {
        let mut all_clusters = Vec::new();
        for s in &self.shards {
            if let Ok(clusters) = s.graph_clusters(layer, min_cluster_size, max_clusters, max_nodes)
            {
                all_clusters.extend(clusters);
            }
        }
        all_clusters.truncate(max_clusters);
        Ok(all_clusters)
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
        let score = 1.0 / (1.0 + avg_change.max(0.0).exp());
        Ok(score)
    }

    async fn compact_semantic_chunks(&self, target_partitions: usize) -> Result<String, String> {
        let mut results = Vec::with_capacity(self.num_shards);
        for (idx, s) in self.shards.iter().enumerate() {
            let msg = s.compact_semantic_chunks(target_partitions).await?;
            results.push(format!("Shard {idx}: {msg}"));
        }
        Ok(results.join("; "))
    }

    async fn insert_payload(&self, id: u32, payload: Vec<u8>) -> Result<(), String> {
        let shard_idx = self.get_shard_index(id);
        self.shards[shard_idx].insert_payload(id, payload).await
    }

    async fn insert_payload_batch(&self, entries: Vec<(u32, Vec<u8>)>) -> Result<(), String> {
        let mut buckets: Vec<Vec<(u32, Vec<u8>)>> = vec![Vec::new(); self.num_shards];
        for item in entries {
            let shard_idx = self.get_shard_index(item.0);
            buckets[shard_idx].push(item);
        }

        let mut tasks = Vec::with_capacity(self.num_shards);
        for (shard_idx, batch) in buckets.into_iter().enumerate() {
            if !batch.is_empty() {
                let shard = Arc::clone(&self.shards[shard_idx]);
                tasks.push(tokio::spawn(async move {
                    shard.insert_payload_batch(batch).await
                }));
            }
        }

        for task in tasks {
            task.await
                .map_err(|e| format!("Shard insert payload task panicked: {e}"))??;
        }
        Ok(())
    }

    async fn fetch_payloads(&self, ids: &[u32]) -> Vec<Option<Vec<u8>>> {
        let mut shard_ids: Vec<Vec<(usize, u32)>> = vec![Vec::new(); self.num_shards];
        for (orig_idx, &id) in ids.iter().enumerate() {
            let s_idx = self.get_shard_index(id);
            shard_ids[s_idx].push((orig_idx, id));
        }

        let mut results = vec![None; ids.len()];
        let mut tasks = Vec::with_capacity(self.num_shards);
        for (shard_idx, items) in shard_ids.into_iter().enumerate() {
            if !items.is_empty() {
                let shard = Arc::clone(&self.shards[shard_idx]);
                tasks.push(tokio::spawn(async move {
                    let sub_ids: Vec<u32> = items.iter().map(|(_, id)| *id).collect();
                    let payloads = shard.fetch_payloads(&sub_ids).await;
                    (items, payloads)
                }));
            }
        }

        for task in tasks {
            if let Ok((items, payloads)) = task.await {
                for ((orig_idx, _), payload) in items.into_iter().zip(payloads) {
                    results[orig_idx] = payload;
                }
            }
        }

        results
    }

    async fn reconsolidate(
        &self,
        target_vector: &[f64],
        learning_rate: f64,
    ) -> Result<usize, String> {
        let mut total = 0usize;
        for shard in &self.shards {
            total += shard.reconsolidate(target_vector, learning_rate).await?;
        }
        Ok(total)
    }
}

/// Per-shard `top_k` and `ef_search` for a scatter-gather search.
///
/// Every shard runs the caller's full `ef_search`. Shards are hash-partitioned, so each
/// one holds N/S nodes, but HNSW cost grows only logarithmically with N: the beam a shard
/// needs for a given recall is close to the one the whole collection needs. Scaling the
/// beam down by sqrt(S) (v4.2.4) cut recall@10 from ~99.4% to ~93% at ef = 100 with
/// 12 shards on 20k x 1024-D cosine data.
///
/// Each shard returns `max(top_k + 6, 2 * top_k)` candidates so the merge still has the
/// true top-k when the nearest neighbors cluster in a few shards. `ef_search == 0` keeps
/// meaning "use the collection default" on the shard.
/// Vectors per shard targeted by [`auto_shard_count`] (`HS_SHARD_TARGET_VECTORS`).
fn shard_target_vectors() -> u64 {
    std::env::var("HS_SHARD_TARGET_VECTORS")
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok())
        .filter(|&v| v > 0)
        .unwrap_or(2_000_000)
}

/// Shard count for a new collection (fixed at creation: routing is `id % shards`).
///
/// Every shard is searched on every query, so on one node more shards multiply the work
/// per query: at equal recall 12 shards gave 4.3× less throughput than one on 100k ×
/// 1024-D (2.9× on 20k), and only shorten single-query latency for collections of many
/// millions of vectors. Hence one shard per `HS_SHARD_TARGET_VECTORS` (default 2M) of the
/// expected size, at most one per core, and a single shard without a size hint.
/// `HS_SHARDS=<n>` forces a count (`auto` / `0` / empty: this rule).
#[must_use]
pub fn auto_shard_count(expected_vectors: Option<u64>) -> usize {
    if let Some(n) = std::env::var("HS_SHARDS").ok().and_then(|s| {
        let t = s.trim();
        (!t.is_empty() && !t.eq_ignore_ascii_case("auto") && t != "0")
            .then(|| t.parse::<usize>().ok())
            .flatten()
    }) {
        return n.max(1);
    }
    shards_for(
        expected_vectors,
        shard_target_vectors(),
        std::thread::available_parallelism().map_or(8, std::num::NonZero::get),
    )
}

/// Pure part of [`auto_shard_count`].
fn shards_for(expected_vectors: Option<u64>, target: u64, cores: usize) -> usize {
    match expected_vectors {
        Some(n) if n > 0 => {
            let want = n.div_ceil(target.max(1));
            usize::try_from(want)
                .unwrap_or(usize::MAX)
                .clamp(1, cores.max(1))
        }
        _ => 1,
    }
}

#[cfg(test)]
mod tests;
