//! SemanticCompactor: Uses SuperKMeans to cluster and partition dataset vectors into Voronoi chunks.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use hyperspace_core::{GlobalConfig, Metric};
use roaring::RoaringBitmap;
use serde::{Deserialize, Serialize};

use crate::chunk_searcher::ChunkManifest;
use crate::chunks::Chunk;
use crate::memtable::StorageLayout;
use crate::shard_storage::{training_samples, write_segment};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompactionReport {
    pub compacted_chunks: usize,
    pub total_vectors: usize,
    pub clustering_time_ms: u64,
    pub total_time_ms: u64,
}

pub struct SemanticCompactor;

impl SemanticCompactor {
    /// Repartitions `points` into at most `target_partitions` Voronoi chunks. Each chunk is
    /// a complete directory (vectors, exact copies, graph snapshot, manifest) that is not
    /// referenced by anything yet; a point that cannot be written fails the compaction.
    pub(crate) fn compact_vectors<M: Metric>(
        points: &[(u32, Vec<f64>, HashMap<String, String>)],
        target_partitions: usize,
        data_dir: &Path,
        layout: &StorageLayout,
        config: &Arc<GlobalConfig>,
    ) -> Result<(CompactionReport, Vec<Chunk>), String> {
        let start = Instant::now();
        if points.is_empty() {
            return Err("No vectors provided for semantic compaction".into());
        }
        let k = target_partitions.clamp(1, points.len());

        let cluster_start = Instant::now();
        let vectors: Vec<Vec<f64>> = points.iter().map(|(_, v, _)| v.clone()).collect();
        let (centroids, assignments) = hyperspace_clustering::cluster_vectors_f64(&vectors, k)
            .ok_or_else(|| "SuperKMeans clustering failed to produce clusters".to_string())?;
        drop(vectors);
        let clustering_time_ms = cluster_start.elapsed().as_millis() as u64;

        let mut partitions: Vec<Vec<usize>> = vec![Vec::new(); centroids.len()];
        for (vec_idx, &cluster_idx) in assignments.iter().enumerate() {
            partitions
                .get_mut(cluster_idx)
                .ok_or("SuperKMeans returned an unknown cluster")?
                .push(vec_idx);
        }
        if assignments.len() != points.len() {
            return Err("SuperKMeans did not assign every vector".into());
        }

        let mut chunks = Vec::new();
        for (centroid, members) in centroids.into_iter().zip(partitions) {
            if members.is_empty() {
                continue;
            }
            let id = format!("chunk_compact_{}.hyp", uuid::Uuid::new_v4());
            let path = data_dir.join(&id);
            let samples =
                training_samples::<M>(layout, members.len(), |i| points[members[i]].1.clone());
            let id_map = write_segment::<M>(
                &path,
                layout,
                config,
                members.iter().map(|&i| points[i].clone()),
                &samples,
            )?;
            let mut ids = vec![u32::MAX; id_map.values().max().map_or(0, |m| *m as usize + 1)];
            for (user, internal) in &id_map {
                ids[*internal as usize] = *user;
            }
            ChunkManifest {
                element_size: u32::try_from(layout.element_size).unwrap_or(u32::MAX),
                dimension: u32::try_from(layout.index_dim).unwrap_or(u32::MAX),
                storage_f32: layout.storage_f32,
                ids,
            }
            .write(&path)
            .map_err(|e| format!("Failed to write chunk manifest for {id}: {e}"))?;
            let live: RoaringBitmap = id_map.keys().copied().collect();
            chunks.push(Chunk {
                id,
                path,
                centroid,
                total: members.len() as u32,
                ef: 0,
                live: parking_lot::RwLock::new(live),
            });
        }

        let report = CompactionReport {
            compacted_chunks: chunks.len(),
            total_vectors: points.len(),
            clustering_time_ms,
            total_time_ms: start.elapsed().as_millis() as u64,
        };
        Ok((report, chunks))
    }
}
