//! The interface of a collection and its request and response types.

use crate::filter::FilterExpr;
use crate::graph::MetadataInductionRule;

// Independent per-request switches, not a state machine.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Default)]
pub struct SearchParams {
    pub top_k: usize,
    pub ef_search: usize,
    pub hybrid_query: Option<String>,
    pub hybrid_alpha: Option<f32>,
    pub component_weights: Option<std::collections::HashMap<String, f32>>,
    pub use_wasserstein: bool,
    pub bm25_options: Option<crate::bm25::Bm25Params>,
    pub fusion_method: Option<String>,
    pub mrl_dimension: Option<usize>,
    /// Sidecar Payload Storage (v3.2): if true, the server performs lazy disk I/O
    /// for the final Top-K results. Default false = zero extra I/O.
    pub include_payload: bool,
    pub use_wave: bool,
    /// Return results without metadata. Set by the scatter-gather layer for per-shard
    /// searches, which fetch metadata only for the merged top-k.
    pub skip_metadata: bool,
    /// Return compact-code candidates without the exact rerank. Set by the scatter-gather
    /// layer, which reranks the merged candidate set once instead of once per shard.
    pub defer_rerank: bool,
    /// Follow the user's own edges from the hits this many steps (0 = off).
    pub graph_depth: usize,
    /// At most this many connected points are added after the hits (0 = the default).
    pub graph_limit: usize,
}

/// Steps along the graph that one search may take.
pub const MAX_GRAPH_DEPTH: usize = 5;

/// Upper bound on a per-request `ef_search` (`HS_MAX_EF_SEARCH`, default 4096). A beam
/// wider than this only burns CPU and memory; clamping it bounds the cost one request can
/// impose (denial-of-service guard).
#[must_use]
pub fn max_request_ef_search() -> usize {
    static MAX: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *MAX.get_or_init(|| {
        std::env::var("HS_MAX_EF_SEARCH")
            .ok()
            .and_then(|v| v.trim().parse::<usize>().ok())
            .filter(|&v| v > 0)
            .unwrap_or(4096)
    })
}

/// Beam width for one search request: the caller's `ef_search` clamped to
/// [`max_request_ef_search`], or `0` ("use the collection's configured `ef_search`",
/// which `HS_HNSW_EF_SEARCH` and `ConfigUpdate` control).
#[must_use]
pub fn request_ef_search(requested: Option<usize>) -> usize {
    match requested {
        Some(ef) if ef > 0 => ef.min(max_request_ef_search()),
        _ => 0,
    }
}

/// A single search result: (id, distance, metadata, `optional_payload`).
/// The `payload` field is `Some(bytes)` ONLY when `SearchParams::include_payload = true`
/// AND the vector was inserted with a payload. The bytes are the original uncompressed
/// document — all decompression is performed server-side via lazy disk I/O.
pub type SearchResult = (
    u32,
    f64,
    std::collections::HashMap<String, String>,
    Option<Vec<u8>>,
);

/// A single search result with 64-bit ID for billion-scale collections.
pub type SearchResultU64 = (
    u64,
    f64,
    std::collections::HashMap<String, String>,
    Option<Vec<u8>>,
);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Durability {
    Default,
    Async,
    Batch,
    Strict,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VacuumFilterOp {
    Lt,
    Lte,
    Gt,
    Gte,
    Eq,
    Ne,
}

#[derive(Debug, Clone)]
pub struct VacuumFilterQuery {
    pub key: String,
    pub op: VacuumFilterOp,
    pub value: f64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CollectionUsage {
    pub disk_usage_bytes: u64,
    pub ram_usage_bytes: u64,
    pub active_indexing_tasks: u64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CollectionConfigUpdate {
    pub ef_search: Option<usize>,
    pub ef_construction: Option<usize>,
    pub m: Option<usize>,
}

/// Read-only snapshot of the current HNSW runtime configuration.
/// Returned by `Collection::get_hnsw_config()` to expose live values to the HTTP API.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct HnswConfig {
    pub ef_search: usize,
    pub ef_construction: usize,
    pub m: usize,
}

#[async_trait::async_trait]
pub trait Collection: Send + Sync + 'static {
    fn name(&self) -> &str;
    async fn insert(
        &self,
        vector: &[f64],
        id: u32,
        metadata: std::collections::HashMap<String, String>,
        clock: u64,
        durability: Durability,
    ) -> Result<(), String>;

    async fn insert_batch(
        &self,
        vectors: Vec<(Vec<f64>, u32, std::collections::HashMap<String, String>)>,
        clock: u64,
        durability: Durability,
    ) -> Result<(), String> {
        // Default implementation using single insert (slow fallback)
        for (vec, id, meta) in vectors {
            self.insert(&vec, id, meta, clock, durability).await?;
        }
        Ok(())
    }

    /// Insert vector with 64-bit ID for billion-scale collections (> 4.29B records).
    async fn insert_u64(
        &self,
        vector: &[f64],
        id: u64,
        metadata: std::collections::HashMap<String, String>,
        clock: u64,
        durability: Durability,
    ) -> Result<(), String> {
        if id > u32::MAX as u64 {
            return Err(format!(
                "Collection does not support 64-bit ID {} (> u32::MAX)",
                id
            ));
        }
        self.insert(vector, id as u32, metadata, clock, durability)
            .await
    }

    /// Batch insert vectors with 64-bit IDs.
    async fn insert_batch_u64(
        &self,
        vectors: Vec<(Vec<f64>, u64, std::collections::HashMap<String, String>)>,
        clock: u64,
        durability: Durability,
    ) -> Result<(), String> {
        for (vec, id, meta) in vectors {
            self.insert_u64(&vec, id, meta, clock, durability).await?;
        }
        Ok(())
    }

    async fn delete(&self, id: u32) -> Result<(), String>;

    /// Ids of all points.
    fn point_ids(&self) -> Vec<u32> {
        self.peek(self.count(), 0)
            .into_iter()
            .map(|(id, _, _)| id)
            .collect()
    }

    /// Refuses further writes and stops touching the files, which are about to be deleted.
    async fn close(&self) {}

    /// Delete vector by 64-bit ID.
    async fn delete_u64(&self, id: u64) -> Result<(), String> {
        if id > u32::MAX as u64 {
            return Err(format!(
                "Collection does not support 64-bit ID {} (> u32::MAX)",
                id
            ));
        }
        self.delete(id as u32).await
    }

    async fn search(
        &self,
        vector: &[f64],
        filter: &std::collections::HashMap<String, String>,
        complex_filters: &[FilterExpr],
        params: &SearchParams,
    ) -> Result<Vec<SearchResult>, String>;

    /// Search vector returning 64-bit IDs.
    async fn search_u64(
        &self,
        vector: &[f64],
        filter: &std::collections::HashMap<String, String>,
        complex_filters: &[FilterExpr],
        params: &SearchParams,
    ) -> Result<Vec<SearchResultU64>, String> {
        let res = self.search(vector, filter, complex_filters, params).await?;
        Ok(res
            .into_iter()
            .map(|(id, dist, meta, payload)| (id as u64, dist, meta, payload))
            .collect())
    }
    fn count(&self) -> usize;
    fn dimension(&self) -> usize;
    /// Width of the ANN index: smaller than [`Self::dimension`] for an MRL prefix index
    /// (the full vector is kept for the rerank).
    fn index_dimension(&self) -> usize {
        self.dimension()
    }
    fn metric_name(&self) -> &'static str;
    fn state_hash(&self) -> u64;
    fn buckets(&self) -> Vec<u64>; // New method
    fn queue_size(&self) -> u64; // Indexing queue size for eventual consistency
    /// `true` while a trained quantizer (PQ / OPQ / PQ4 / RaBitQ) still uses its default
    /// codebook; it is calibrated online (`HS_AUTO_CALIBRATE_MIN`) or by `RebuildIndex`.
    fn needs_calibration(&self) -> bool {
        false
    }
    fn write_buffer_size(&self) -> usize {
        0
    }
    fn quantization_mode(&self) -> crate::QuantizationMode;
    fn get_usage(&self) -> CollectionUsage;
    fn graph_stats(&self) -> (usize, usize, usize) {
        (0, 0, 0)
    }
    fn get_hnsw_config(&self) -> HnswConfig {
        // Default implementation — overridden by CollectionImpl with real atomics.
        HnswConfig {
            ef_search: 0,
            ef_construction: 0,
            m: 0,
        }
    }
    fn update_config(&self, config: CollectionConfigUpdate) -> Result<(), String>;
    async fn optimize(&self) -> Result<(), String> {
        // Default: No-op for collections lacking optimization support.
        Ok(())
    }
    async fn optimize_with_filter(&self, filter: Option<VacuumFilterQuery>) -> Result<(), String> {
        let _ = filter;
        self.optimize().await
    }
    fn peek(
        &self,
        limit: usize,
        offset: usize,
    ) -> Vec<(u32, Vec<f64>, std::collections::HashMap<String, String>)>;
    /// Returns all vectors belonging to the given sync buckets (id % 256 == `bucket_index`).
    /// Used by Delta Sync (Task 2.1) to transfer only changed partitions.
    fn peek_buckets(
        &self,
        bucket_indices: &[u32],
    ) -> Vec<(u32, Vec<f64>, std::collections::HashMap<String, String>)> {
        let set: std::collections::HashSet<u32> = bucket_indices.iter().copied().collect();
        self.peek(self.count().max(1), 0)
            .into_iter()
            .filter(|(id, _, _)| set.contains(&((*id as usize % 256) as u32)))
            .collect()
    }
    fn graph_neighbors(&self, id: u32, layer: usize, limit: usize) -> Result<Vec<u32>, String>;
    /// Parents of a point: with explicit edges the points that own, contain or supersede it,
    /// otherwise its neighbors in the next higher layer of the index.
    fn graph_parents(&self, id: u32, layer: usize, limit: usize) -> Result<Vec<u32>, String> {
        self.graph_neighbors(id, layer.saturating_add(1), limit)
            .or_else(|_| self.graph_neighbors(id, layer, limit))
    }
    fn graph_neighbor_distances(
        &self,
        source_id: u32,
        neighbor_ids: &[u32],
    ) -> Result<Vec<f64>, String>;
    fn graph_traverse(
        &self,
        start_id: u32,
        layer: usize,
        max_depth: usize,
        max_nodes: usize,
        breadth_limit: usize,
    ) -> Result<Vec<u32>, String>;
    fn graph_clusters(
        &self,
        layer: usize,
        min_cluster_size: usize,
        max_clusters: usize,
        max_nodes: usize,
    ) -> Result<Vec<Vec<u32>>, String>;

    /// Links two nodes with an explicit directed labeled edge.
    fn graph_link(
        &self,
        source_id: u32,
        target_id: u32,
        relation: u16,
        weight: f32,
    ) -> Result<(), String> {
        let _ = (source_id, target_id, relation, weight);
        Ok(())
    }

    /// Batch inserts multiple directed labeled edges.
    fn graph_link_batch(&self, edges: &[(u32, u32, u16, f32)]) -> Result<usize, String> {
        for &(src, tgt, rel, w) in edges {
            self.graph_link(src, tgt, rel, w)?;
        }
        Ok(edges.len())
    }

    /// Deletes an explicit directed edge with 0 μs invalidation lag.
    fn graph_unlink(&self, source_id: u32, target_id: u32, relation: u16) -> Result<bool, String> {
        let _ = (source_id, target_id, relation);
        Ok(false)
    }

    /// All explicit edges: `(source, target, relation, weight)`.
    fn graph_edges(&self) -> Vec<(u32, u32, u16, f32)> {
        Vec::new()
    }

    /// Explicit edges from and to a point.
    fn graph_edges_of(&self, id: u32) -> Vec<(u32, u32, u16, f32)> {
        let mut edges = self.graph_edges();
        edges.retain(|e| e.0 == id || e.1 == id);
        edges
    }

    /// Induces explicit edges from existing metadata fields according to declarative rules.
    fn graph_induce_from_metadata(&self, rules: &[MetadataInductionRule]) -> Result<usize, String> {
        let _ = rules;
        Ok(0)
    }

    /// Repartitions immutable chunks using SuperKMeans into Voronoi partitions.
    async fn compact_semantic_chunks(&self, target_partitions: usize) -> Result<String, String> {
        let _ = target_partitions;
        Ok("Semantic compaction not supported for this collection type".into())
    }

    /// Geometric Trust Scoring (Tribunal)
    /// Evaluates a trajectory of Node IDs and returns a trust score [0.0, 1.0]
    /// based on the Lyapunov stability / geometric distance in the local manifold.
    /// A score close to 0 indicates a hallucination / invalid jump.
    fn evaluate_trust_score(&self, trajectory_ids: &[u32]) -> Result<f64, String> {
        let _ = trajectory_ids;
        Err("Tribunal Trust Scoring not implemented for this collection".into())
    }

    /// Fetch raw point data for a given list of IDs. Returns (id, vector, metadata) tuples.
    fn get_points(
        &self,
        ids: &[u32],
    ) -> Vec<(u32, Vec<f64>, std::collections::HashMap<String, String>)> {
        // Default: use peek and filter by requested IDs
        let id_set: std::collections::HashSet<u32> = ids.iter().copied().collect();
        self.peek(self.count().max(1), 0)
            .into_iter()
            .filter(|(id, _, _)| id_set.contains(id))
            .collect()
    }

    /// Fetch raw point data for 64-bit IDs. Returns (id, vector, metadata) tuples.
    fn get_points_u64(
        &self,
        ids: &[u64],
    ) -> Vec<(u64, Vec<f64>, std::collections::HashMap<String, String>)> {
        let u32_ids: Vec<u32> = ids
            .iter()
            .filter_map(|&id| u32::try_from(id).ok())
            .collect();
        self.get_points(&u32_ids)
            .into_iter()
            .map(|(id, vec, meta)| (id as u64, vec, meta))
            .collect()
    }

    /// Patch-update a point's metadata without touching the vector.
    async fn update_payload(
        &self,
        id: u32,
        patch: std::collections::HashMap<String, String>,
    ) -> Result<(), String>;

    /// Look up the metadata `HashMap` for a given user-facing vector ID.
    fn metadata_by_id(&self, id: u32) -> std::collections::HashMap<String, String>;

    /// Write a heavy payload blob to the disk-only Payload Layer.
    /// Called AFTER a successful `insert()`. The payload is zstd-compressed
    /// before hitting disk. This method MUST NOT store any bytes in RAM.
    /// Default no-op: implementors without payload support silently ignore it.
    async fn insert_payload(&self, _id: u32, _payload: Vec<u8>) -> Result<(), String> {
        Ok(())
    }

    /// Write a batch of payload blobs to disk in a single I/O transaction.
    /// Default implementation loops over `insert_payload`.
    async fn insert_payload_batch(&self, entries: Vec<(u32, Vec<u8>)>) -> Result<(), String> {
        for (id, payload) in entries {
            self.insert_payload(id, payload).await?;
        }
        Ok(())
    }

    /// Fetch decompressed payloads for the given IDs via lazy disk I/O.
    /// MUST be called ONLY after HNSW traversal yields the final Top-K results.
    /// Uses `tokio::task::spawn_blocking` internally to avoid blocking the runtime.
    /// Returns a Vec aligned with `ids`: `None` if the ID has no payload.
    async fn fetch_payloads(&self, _ids: &[u32]) -> Vec<Option<Vec<u8>>> {
        vec![None; _ids.len()]
    }

    /// Iterate over all points, optionally filtered, for data export / Explorer.
    fn scroll(
        &self,
        limit: usize,
        offset: usize,
        filters: &[FilterExpr],
    ) -> Vec<(u32, Vec<f64>, std::collections::HashMap<String, String>)> {
        // Default implementation using peek + in-memory filter.
        self.peek(self.count().max(1), 0)
            .into_iter()
            .filter(|(_, _vec, meta)| {
                // Build a dummy HyperVector-like slice for geometric checks.
                // We pass the slice to check(); for geometric filters this is best-effort.
                filters.iter().all(|f| {
                    // For metadata-only filters (Match/Range/And/Or/Not)
                    // we can evaluate without a typed HyperVector.
                    // Geometric filters return true by default on unknown vectors.
                    f.check_meta(meta)
                })
            })
            // `offset` counts matching points: pages must not repeat or miss any.
            .skip(offset)
            .take(limit)
            .collect()
    }

    /// Count points matching a set of filters.
    fn count_filtered(&self, filters: &[FilterExpr]) -> usize {
        if filters.is_empty() {
            return self.count();
        }
        self.scroll(usize::MAX, 0, filters).len()
    }

    fn cache_stats(&self) -> Result<String, String> {
        Err("Cache not supported".to_string())
    }
    fn cache_clear(&self) -> Result<(), String> {
        Err("Cache not supported".to_string())
    }
    fn cache_update_config(
        &self,
        policy: String,
        ann_threshold: Option<f64>,
    ) -> Result<(), String> {
        let _ = policy;
        let _ = ann_threshold;
        Err("Cache not supported".to_string())
    }
    /// Makes everything acknowledged so far durable and trims the write-ahead log.
    async fn create_snapshot(&self) -> Result<(), String> {
        Ok(())
    }

    /// Copies the files of this collection to `dir` so that it can be opened from there.
    /// Writers may be paused meanwhile.
    async fn back_up(&self, dir: &std::path::Path) -> Result<usize, String> {
        let _ = dir;
        Err("Backups are not supported for this collection type".into())
    }

    /// Highest logical clock this collection has seen (0 when it does not track one).
    fn last_clock(&self) -> u64 {
        0
    }

    /// Performs Riemannian/manifold memory reconsolidation toward `target_vector`.
    async fn reconsolidate(
        &self,
        _target_vector: &[f64],
        _learning_rate: f64,
    ) -> Result<usize, String> {
        Ok(0)
    }
}
