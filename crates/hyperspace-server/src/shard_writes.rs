//! Write path of a shard.
//!
//! Every write takes the shard's log lock, appends, applies to memory and publishes to
//! replication before releasing it, so the log, memory and replicas see one order. The
//! fsync of a durable write is awaited after the lock is released and is shared between
//! concurrent writers.

use crate::collection::ShardCore;
use crate::memtable::Memtable;
use crate::replication::Event;
use crate::sync::CollectionDigest;
use hyperspace_core::{Durability, Metric};
use hyperspace_proto::hyperspace::{replication_log, DeleteOp, InsertOp, ReplicationLog};
use hyperspace_store::wal::{CommitTicket, Wal};
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::Arc;

/// Points waiting for the indexer are also searchable by brute force up to this many.
const WRITE_BUFFER_LIMIT: usize = 100_000;

/// Writers wait while more points than this are waiting for the indexer, but not longer than
/// `MAX_WRITE_DELAY`, so that clients do not run into their timeouts.
const MAX_INDEX_QUEUE: u64 = 16_384;
const MAX_WRITE_DELAY: std::time::Duration = std::time::Duration::from_secs(5);

/// A point ready to be written: validated, cut to the dimension and normalized.
pub(crate) struct Point<'a> {
    pub id: u32,
    pub vector: Cow<'a, [f64]>,
    pub metadata: HashMap<String, String>,
}

impl<M: Metric> ShardCore<M> {
    async fn wait_durable(&self, ticket: Option<CommitTicket>) -> Result<(), String> {
        let Some(ticket) = ticket else { return Ok(()) };
        if self.importing.load(Ordering::Acquire) {
            return Ok(());
        }
        tokio::task::spawn_blocking(move || ticket.wait())
            .await
            .map_err(|e| format!("WAL sync task failed: {e}"))?
            .map_err(|e| format!("WAL sync failed: {e}"))
    }

    /// Checks a vector and brings it into stored form.
    pub(crate) fn prepare<'a>(
        &self,
        id: u32,
        vector: &'a [f64],
        metadata: HashMap<String, String>,
    ) -> Result<Point<'a>, String> {
        if vector.len() < self.dimension {
            return Err(format!(
                "Vector dimension mismatch. Expected {}, got {}",
                self.dimension,
                vector.len()
            ));
        }
        let vector = Self::normalize_if_cosine(&vector[..self.dimension]);
        // Anything the index would refuse must be refused before it reaches the log.
        M::validate(&vector)?;
        M::validate(&self.index_view(&vector))?;
        Ok(Point {
            id,
            vector,
            metadata,
        })
    }

    /// Slows writers down to the speed of the indexer. Checkpoints need an empty queue with
    /// writers stopped: without a limit that pause would grow with the backlog. It also keeps
    /// new points in the write buffer, where searches find them before they are linked.
    async fn wait_for_indexer(&self) {
        let deadline = tokio::time::Instant::now() + MAX_WRITE_DELAY;
        while self.config.get_queue_size() > MAX_INDEX_QUEUE
            && !self.closed.load(Ordering::Acquire)
            && tokio::time::Instant::now() < deadline
        {
            tokio::time::sleep(std::time::Duration::from_millis(1)).await;
        }
    }

    /// Inserts or replaces points.
    pub(crate) async fn write_points(
        &self,
        points: Vec<Point<'_>>,
        clock: u64,
        durability: Durability,
    ) -> Result<(), String> {
        if points.is_empty() {
            return Ok(());
        }
        self.wait_for_indexer().await;
        let gate = self.write_gate.read().await;
        self.ensure_open()?;
        let mem = self.mem.load_full();
        let mut wal = self.wal.lock().await;
        let records: Vec<_> = points
            .iter()
            .map(|p| (&p.vector[..], p.id, &p.metadata))
            .collect();
        let ticket = wal
            .append_batch_with_ticket(&records, clock, durability == Durability::Strict)
            .map_err(|e| format!("WAL write failed: {e}"))?;
        drop(records);
        self.last_clock.fetch_max(clock, Ordering::AcqRel);
        self.dirty.store(true, Ordering::Release);
        for point in &points {
            self.apply(&mem, point)?;
            self.publish_insert(point, clock);
        }
        self.after_append(&wal);
        drop(wal);
        drop(gate);

        if let Some(cache) = &self.cache {
            for p in points {
                let ttl = p
                    .metadata
                    .get("__ttl")
                    .or_else(|| p.metadata.get("ttl"))
                    .and_then(|s| s.parse::<u64>().ok())
                    .map(std::time::Duration::from_secs);
                cache.insert(p.id, p.vector.into_owned(), p.metadata, ttl);
            }
        }
        self.wait_durable(ticket).await
    }

    /// Deletes points with everything attached to them. Unknown ids are ignored.
    pub(crate) async fn delete_points(&self, ids: &[u32]) -> Result<(), String> {
        let gate = self.write_gate.read().await;
        self.ensure_open()?;
        let mem = self.mem.load_full();
        let payload = self.payload_store.load_full();
        let mut wal = self.wal.lock().await;
        let mut deleted = Vec::with_capacity(ids.len());
        for &id in ids {
            let internal = mem.internal(id);
            if internal.is_none() && self.chunks.holder(id).is_none() {
                continue;
            }
            let clock = self.last_clock.fetch_add(1, Ordering::AcqRel) + 1;
            wal.append_delete_deferred(u64::from(id), clock)
                .map_err(|e| format!("WAL write failed: {e}"))?;
            self.dirty.store(true, Ordering::Release);
            if self.config.is_gossip_enabled() {
                if let Some(v) = self.current_vector(&mem, id) {
                    self.toggle_digest(id, &v);
                }
            }
            if let Some(internal) = internal {
                self.write_buffer.remove(internal);
                mem.remove(id);
            } else {
                self.chunks.kill(id);
            }
            if payload.has_payload(id) {
                payload
                    .remove(id)
                    .map_err(|e| format!("Payload removal failed: {e}"))?;
            }
            self.write_version.fetch_add(1, Ordering::AcqRel);
            self.publish(clock, replication_log::Operation::Delete(DeleteOp { id }));
            deleted.push(id);
        }
        if deleted.is_empty() {
            return Ok(());
        }
        let ticket = if wal.is_strict() {
            Some(wal.commit_ticket().map_err(|e| format!("WAL: {e}"))?)
        } else {
            None
        };
        self.after_append(&wal);
        drop(wal);
        drop(gate);
        if let Some(cache) = &self.cache {
            for id in deleted {
                cache.invalidate(id);
            }
        }
        if mem.index.needs_repair() {
            // Graph consolidation off the request path (tombstones degrade recall/latency).
            let index = Arc::clone(&mem.index);
            let name = self.name.clone();
            tokio::task::spawn_blocking(move || {
                let repaired = index.repair_deleted();
                if repaired > 0 {
                    tracing::info!("[{name}] relinked {repaired} adjacency lists after deletes");
                }
            });
        }
        self.wait_durable(ticket).await
    }

    /// Merges `patch` into the metadata of a point.
    pub(crate) async fn patch_point(
        &self,
        id: u32,
        patch: HashMap<String, String>,
    ) -> Result<(), String> {
        let gate = self.write_gate.read().await;
        self.ensure_open()?;
        let mem = self.mem.load_full();
        let mut wal = self.wal.lock().await;
        if let Some(internal) = mem.internal(id) {
            let clock = self.last_clock.fetch_add(1, Ordering::AcqRel) + 1;
            wal.append_update_payload_deferred(u64::from(id), &patch, clock)
                .map_err(|e| format!("WAL write failed: {e}"))?;
            self.dirty.store(true, Ordering::Release);
            self.write_version.fetch_add(1, Ordering::AcqRel);
            self.write_buffer.update_payload(id, &patch);
            if mem.index.update_payload_metadata(internal, &patch).is_err() {
                // Nodes of old snapshots may have no metadata entry to merge into.
                mem.index.index_metadata(internal, patch);
            }
            if self.replication_tx.receiver_count() > 0 {
                // Replicas get the whole point: applying it twice or late is harmless.
                let point = Point {
                    id,
                    vector: Cow::Owned(mem.vector(internal, &self.payload_store.load())),
                    metadata: mem.index.metadata_by_id(internal),
                };
                self.publish_insert(&point, clock);
            }
        } else {
            // Chunks are immutable: the point moves back to the memtable.
            let Some((vector, mut metadata)) = self.chunk_point(id)? else {
                return Err(format!("Point {id} not found"));
            };
            metadata.extend(patch);
            let clock = self.last_clock.fetch_add(1, Ordering::AcqRel) + 1;
            let point = Point {
                id,
                vector: Cow::Owned(vector),
                metadata,
            };
            wal.append_batch_deferred(&[(&point.vector[..], id, &point.metadata)], clock)
                .map_err(|e| format!("WAL write failed: {e}"))?;
            self.dirty.store(true, Ordering::Release);
            self.apply(&mem, &point)?;
            self.publish_insert(&point, clock);
        }
        let ticket = if wal.is_strict() {
            Some(wal.commit_ticket().map_err(|e| format!("WAL: {e}"))?)
        } else {
            None
        };
        self.after_append(&wal);
        drop(wal);
        drop(gate);
        if let Some(cache) = &self.cache {
            cache.invalidate(id);
        }
        self.wait_durable(ticket).await
    }

    /// Applies a logged point to the memtable. The caller holds the log lock.
    fn apply(&self, mem: &Memtable<M>, point: &Point<'_>) -> Result<(), String> {
        let id = point.id;
        if self.config.is_gossip_enabled() {
            if let Some(old) = self.current_vector(mem, id) {
                self.toggle_digest(id, &old);
            }
            self.toggle_digest(id, &point.vector);
        }
        let version = self.write_version.fetch_add(1, Ordering::AcqRel) + 1;
        let mut relink = true;
        if self.fast_upsert_delta > 0.0 {
            // A tiny move of an existing vector keeps its links.
            if let Some(internal) = mem.internal(id) {
                let old = mem.vector(internal, &self.payload_store.load());
                relink = Self::shift_l2_sq(&old, &point.vector)
                    > self.fast_upsert_delta * self.fast_upsert_delta;
            }
        }
        let (internal, is_new) =
            mem.store_vector(id, &point.vector, &self.index_view(&point.vector))?;
        mem.index.index_metadata(internal, point.metadata.clone());
        if is_new {
            mem.publish(id, internal);
            self.chunks.kill(id);
        }
        if self.raw_vector_cache_cap > 0
            && mem.layout.has_exact
            && (mem.raw.contains_key(&internal)
                || mem.raw_len.load(Ordering::Relaxed) < self.raw_vector_cache_cap)
        {
            let v32 = point.vector.iter().map(|&x| x as f32).collect();
            if mem.raw.insert(internal, v32).is_none() {
                mem.raw_len.fetch_add(1, Ordering::Relaxed);
            }
        }
        if relink {
            if self.write_buffer.size() < WRITE_BUFFER_LIMIT {
                self.write_buffer.insert(
                    internal,
                    id,
                    point.vector.to_vec(),
                    Arc::new(point.metadata.clone()),
                    version,
                );
            }
            self.config.inc_queue();
            if self.index_tx.send((internal, version)).is_err() {
                self.config.dec_queue();
                return Err("Indexer is not running".into());
            }
        }
        Ok(())
    }

    fn after_append(&self, wal: &Wal) {
        if wal.is_full() {
            self.checkpoint_wanted.notify_one();
        }
    }

    fn publish(&self, clock: u64, operation: replication_log::Operation) {
        if self.replication_tx.receiver_count() == 0 {
            return;
        }
        let _ = self.replication_tx.send(Event::Log(ReplicationLog {
            logical_clock: clock,
            origin_node_id: self.node_id.clone(),
            collection: self.collection_name().to_string(),
            operation: Some(operation),
        }));
    }

    fn publish_insert(&self, point: &Point<'_>, clock: u64) {
        if self.replication_tx.receiver_count() > 0 {
            self.publish(
                clock,
                replication_log::Operation::Insert(InsertOp {
                    id: point.id,
                    vector: point.vector.to_vec(),
                    metadata: point.metadata.clone(),
                    typed_metadata: HashMap::new(),
                }),
            );
        }
    }

    /// Current vector of a point wherever it lives.
    fn current_vector(&self, mem: &Memtable<M>, id: u32) -> Option<Vec<f64>> {
        match mem.internal(id) {
            Some(i) => Some(mem.vector(i, &self.payload_store.load())),
            None => self.chunk_point(id).ok()?.map(|(v, _)| v),
        }
    }

    /// Adds or removes a point from the anti-entropy digest (XOR is its own inverse).
    pub(crate) fn toggle_digest(&self, id: u32, vector: &[f64]) {
        // Stored copies are f32: hash what a reader can get back.
        let hash = if self.layout.storage_f32 || self.layout.has_exact {
            let v: Vec<f64> = vector.iter().map(|&x| f64::from(x as f32)).collect();
            CollectionDigest::hash_entry(id, &v)
        } else {
            CollectionDigest::hash_entry(id, vector)
        };
        self.buckets[CollectionDigest::get_bucket_index(id)].fetch_xor(hash, Ordering::Relaxed);
        self.root_hash.fetch_xor(hash, Ordering::Relaxed);
    }
}
