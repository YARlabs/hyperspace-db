//! Background tuning of a shard: beam width (`ef_search`) and quantizer calibration.

use crate::collection::{env_rerank_enabled, env_rerank_oversample, ShardCore};
use crate::exact_store::ExactVectorStore;
use dashmap::DashMap;
use hyperspace_core::Metric;
use hyperspace_index::HnswIndex;
use hyperspace_store::PayloadStore;
use std::sync::Weak;
use tokio::task::JoinHandle;

/// `HS_AUTO_EF` (default on): tune the default `ef_search` from measured graph recall.
fn env_auto_ef() -> bool {
    std::env::var("HS_AUTO_EF").map_or(true, |v| {
        !matches!(
            v.trim().to_lowercase().as_str(),
            "0" | "false" | "no" | "off"
        )
    })
}

/// Graph recall the auto-tuned beam must reach (`HS_AUTO_EF_TARGET`, default 0.99).
fn env_auto_ef_target() -> f64 {
    std::env::var("HS_AUTO_EF_TARGET")
        .ok()
        .and_then(|v| v.trim().parse::<f64>().ok())
        .filter(|v| (0.5..=1.0).contains(v))
        .unwrap_or(0.99)
}

/// Smallest live node count worth tuning (below it the shard is flat-scanned anyway).
const AUTO_EF_MIN_NODES: usize = 1_000;
/// Re-tune whenever the graph has doubled since the last measurement.
const AUTO_EF_GROWTH: usize = 2;

/// Rerank candidates per result for coarse codes (1–2 bit, PQ) searched in one piece:
/// `top_k × oversample × COARSE_RERANK_POOL`. Their codes rank the true neighbours far
/// down the list; before 4.2.5 the pool came implicitly from 12 shards × `2 · top_k ×
/// oversample` (e.g. `extreme` + rerank ×4: 98.8% recall with that pool, 61% with 40).
const COARSE_RERANK_POOL: usize = 24;

/// Per-shard multiplier of `top_k × oversample` that gives a coarse-code collection a
/// total rerank pool of `top_k × oversample × COARSE_RERANK_POOL`. One shard is asked for
/// `top_k`; each of `S > 1` shards for `2 · top_k` (scatter-gather oversampling).
pub(crate) fn coarse_pool_factor(shards: usize) -> usize {
    if shards <= 1 {
        COARSE_RERANK_POOL
    } else {
        (COARSE_RERANK_POOL / 2).div_ceil(shards).max(1)
    }
}

/// Whether the background tuner will re-measure this graph's beam.
pub(crate) fn ef_tuning_due<M: Metric>(idx: &HnswIndex<M>) -> bool {
    if !env_auto_ef() {
        return false;
    }
    let live = idx.count_nodes();
    let last = idx.tuned_at();
    if live < AUTO_EF_MIN_NODES {
        return false;
    }
    if last == 0 || live >= last.saturating_mul(AUTO_EF_GROWTH) {
        return true;
    }
    // Re-measure on the real query distribution: first when enough queries are sampled,
    // then after every `AUTO_EF_REQUERY` new samples.
    let (fresh, enough) = idx.fresh_query_samples();
    enough
        && (!idx.tuned_with_real_queries()
            || (fresh >= AUTO_EF_REQUERY && idx.millis_since_tuning() >= AUTO_EF_REQUERY_MS))
}

/// New sampled queries after which the beam is re-measured on real queries ...
const AUTO_EF_REQUERY: usize = 512;
/// ... at most once a minute (a measurement costs ~64 flat scans + graph searches).
const AUTO_EF_REQUERY_MS: u64 = 60_000;

/// Background task that re-measures the beam width (`HnswIndex::tune_ef_search`) once the
/// indexing queue is idle and the graph has grown `AUTO_EF_GROWTH`× since the last run.
/// Candidates per query: `top_k × rerank oversample` when quantized collections rerank.
pub(crate) fn spawn_ef_tuner<M: Metric>(core: Weak<ShardCore<M>>) -> JoinHandle<()> {
    tokio::spawn(async move {
        if !env_auto_ef() {
            return;
        }
        let target = env_auto_ef_target();
        // Default top-k 10; reranked collections keep `10 × oversample` code candidates,
        // of which the exact top 10 must survive.
        let k = 10;
        loop {
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            let Some(core) = core.upgrade() else { return };
            let quantized = core.mode != hyperspace_core::QuantizationMode::None;
            let pool = k * if quantized && env_rerank_enabled() {
                env_rerank_oversample()
            } else {
                1
            };
            let idx = std::sync::Arc::clone(&core.mem.load().index);
            let live = idx.count_nodes();
            if !ef_tuning_due(&idx) || core.config.get_queue_size() > 0 {
                continue;
            }
            // Counted as an indexing task so readiness checks wait for the new beam.
            core.config.inc_queue();
            let started = std::time::Instant::now();
            let measured = std::sync::Arc::clone(&idx);
            let tuned =
                tokio::task::spawn_blocking(move || measured.tune_ef_search(k, pool, target, 96))
                    .await
                    .ok()
                    .flatten();
            core.config.dec_queue();
            if let Some(ef) = tuned {
                tracing::info!(
                    "[{}] auto ef_search = {ef} (exact top-{k} within {pool} graph candidates >= {target}, {live} nodes, {:?})",
                    core.name,
                    started.elapsed()
                );
            } else {
                // Flat-scanned or too small: mark as measured so we wait for growth.
                idx.mark_ef_tuned(live);
            }
        }
    })
}

/// Entries of the per-shard heap raw-vector cache (exact f32 copies for rerank and online
/// calibration; the memory-mapped exact store keeps every exact vector anyway). Budget:
/// `HS_RAW_CACHE_MB` per collection (default 0 with an exact store, else 256), split across
/// `shards`.
pub(crate) fn raw_cache_capacity(dimension: usize, shards: usize, has_exact_store: bool) -> usize {
    // With the memory-mapped exact store the page cache already serves exact vectors, so
    // the heap copy is opt-in (`HS_RAW_CACHE_MB`); legacy collections keep 256 MiB.
    let mb = std::env::var("HS_RAW_CACHE_MB")
        .ok()
        .and_then(|v| v.trim().parse::<usize>().ok())
        .unwrap_or(if has_exact_store { 0 } else { 256 });
    let per_vector = dimension.max(1) * 4 + 64; // f32 data + map / Vec overhead
    (mb * 1024 * 1024 / per_vector / shards.max(1)).max(if mb == 0 { 0 } else { 256 })
}

/// Minimum vectors a shard must hold before a trained quantizer (PQ / OPQ / PQ4 /
/// RaBitQ) is calibrated online. `HS_AUTO_CALIBRATE_MIN=0` disables auto-calibration
/// (calibrate explicitly with `RebuildIndex` instead).
pub(crate) fn env_auto_calibrate_min() -> usize {
    std::env::var("HS_AUTO_CALIBRATE_MIN")
        .ok()
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(1024)
}

/// Smallest shard a mode is calibrated on. PQ / OPQ fit 256 centroids per sub-space:
/// with fewer than ~16 samples per centroid the learned codebook generalizes worse than
/// the default one (measured: rerank x8 recall 86% -> 79% when fitted on 1,024 vectors).
pub(crate) fn auto_calibrate_floor(mode: hyperspace_core::QuantizationMode) -> usize {
    use hyperspace_core::QuantizationMode as Q;
    match mode {
        Q::ProductQuantization | Q::OPQ => 16 * 256,
        _ => 0,
    }
}

/// Upper bound on training samples for online calibration.
pub(crate) const AUTO_CALIBRATE_MAX_SAMPLES: usize = 10_000;

/// Growth factor between progressive re-calibrations of a shard's quantizer.
const AUTO_CALIBRATE_GROWTH: usize = 8;

/// Whether [`maybe_auto_calibrate`] would (re)fit the quantizer now.
pub(crate) fn calibration_due<M: Metric>(index: &HnswIndex<M>, min_vectors: usize) -> bool {
    if min_vectors == 0 || !index.mode.needs_training() {
        return false;
    }
    let count = index.count();
    if index.needs_calibration() {
        return count >= min_vectors.max(auto_calibrate_floor(index.mode));
    }
    // Already calibrated: refit while the training sample can still grow. An index
    // calibrated by RebuildIndex / a previous run (`last == 0`) is left alone.
    let last = index.calibrated_at();
    last > 0
        && last < AUTO_CALIBRATE_MAX_SAMPLES
        && count >= last.saturating_mul(AUTO_CALIBRATE_GROWTH)
}

/// Online calibration of a shard's trained quantizer.
///
/// The first fit happens once the shard holds `min_vectors` vectors; it is re-fitted each
/// time the shard grows `AUTO_CALIBRATE_GROWTH`-fold, until the sample cap is reached
/// (re-encoding cost stays ~1.14 × N in total). Training uses exact vectors from the
/// raw-vector cache and every stored code is re-encoded (`HnswIndex::refit_online`).
/// Returns `(re_encoded, missing)` if it (re)calibrated.
pub(crate) fn maybe_auto_calibrate<M: Metric>(
    index: &HnswIndex<M>,
    raw_cache: &DashMap<u32, Vec<f32>>,
    exact: Option<&ExactVectorStore>,
    payload: Option<&PayloadStore>,
    min_vectors: usize,
    name: &str,
) -> Option<(usize, usize)> {
    if !calibration_due(index, min_vectors) {
        return None;
    }
    let min_vectors = min_vectors.max(auto_calibrate_floor(index.mode));
    let count = index.count();
    let mut samples: Vec<Vec<f32>> = raw_cache
        .iter()
        .take(AUTO_CALIBRATE_MAX_SAMPLES)
        .map(|e| e.value().clone())
        .collect();
    if let Some(exact) = exact {
        // The raw cache is bounded (or disabled): top the sample up from the exact store,
        // spread evenly over the shard.
        let want = AUTO_CALIBRATE_MAX_SAMPLES.min(count);
        if samples.len() < want {
            let step = (count / want.max(1)).max(1);
            let mut id = 0usize;
            while samples.len() < want && id < count {
                if !raw_cache.contains_key(&(id as u32)) {
                    if let Some(v) = exact.get(id as u32) {
                        samples.push(v);
                    }
                }
                id += step;
            }
        }
    }
    if samples.len() < min_vectors.min(256) {
        return None;
    }
    let started = std::time::Instant::now();
    let refs: Vec<&[f32]> = samples.iter().map(Vec::as_slice).collect();
    // Exact vectors: the bounded raw cache first, then the payload store (which keeps the
    // exact f32 copy of every vector of a quantized collection).
    let dim = index.dimension;
    let (re_encoded, missing) = index.refit_online(&refs, 10, |id| {
        if let Some(v) = exact.and_then(|e| e.get(id)) {
            return Some(v);
        }
        raw_cache.get(&id).map(|v| v.value().clone()).or_else(|| {
            let bytes = payload?.fetch_blocking(id).ok()??;
            (bytes.len() == dim * 4).then(|| {
                bytes
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|c| f32::from_le_bytes(*c))
                    .collect()
            })
        })
    });
    tracing::info!(
        "[{name}] Auto-calibrated {:?} quantizer on {} samples in {:?}: {re_encoded} codes re-encoded, {missing} without an exact copy",
        index.mode,
        samples.len(),
        started.elapsed()
    );
    Some((re_encoded, missing))
}

#[cfg(test)]
mod auto_calibration_tests {
    use super::{
        coarse_pool_factor, maybe_auto_calibrate, raw_cache_capacity, AUTO_CALIBRATE_GROWTH,
        COARSE_RERANK_POOL,
    };
    use dashmap::DashMap;
    use hyperspace_core::{EuclideanMetric, GlobalConfig, QuantizationMode};
    use hyperspace_index::HnswIndex;
    use hyperspace_store::PayloadStore;
    use hyperspace_store::VectorStore;
    use std::collections::HashMap;
    use std::sync::Arc;

    const DIM: usize = 16;

    fn fill(
        mode: QuantizationMode,
        n: u32,
    ) -> (
        tempfile::TempDir,
        HnswIndex<EuclideanMetric>,
        DashMap<u32, Vec<f32>>,
    ) {
        let dir = tempfile::tempdir().unwrap();
        let element = match mode {
            QuantizationMode::PQ4 => {
                hyperspace_core::pq4::code_size(hyperspace_core::pq4::default_num_subvectors(DIM))
            }
            _ => hyperspace_core::pq::default_num_subvectors(DIM),
        };
        let store = Arc::new(VectorStore::new(dir.path(), element));
        let index =
            HnswIndex::<EuclideanMetric>::new(store, mode, Arc::new(GlobalConfig::default()), DIM);
        let raw = DashMap::new();
        for i in 0..n {
            let v: Vec<f64> = (0..DIM)
                .map(|d| f64::from((i * 7 + d as u32 * 13) % 101) / 101.0)
                .collect();
            let id = index.insert_to_storage(&v).unwrap();
            index.index_node(id, HashMap::new()).unwrap();
            raw.insert(id, v.iter().map(|&x| x as f32).collect());
        }
        (dir, index, raw)
    }

    #[test]
    fn calibrates_at_threshold_then_refits_after_growth() {
        let (_d, index, raw) = fill(QuantizationMode::PQ4, 300);
        assert!(
            maybe_auto_calibrate(&index, &raw, None, None, 400, "t").is_none(),
            "below threshold"
        );
        assert!(
            maybe_auto_calibrate(&index, &raw, None, None, 0, "t").is_none(),
            "0 disables"
        );
        assert_eq!(
            maybe_auto_calibrate(&index, &raw, None, None, 256, "t"),
            Some((300, 0)),
            "every stored code re-encoded"
        );
        assert!(!index.needs_calibration());
        assert_eq!(index.calibrated_at(), 300);
        assert!(
            maybe_auto_calibrate(&index, &raw, None, None, 256, "t").is_none(),
            "no refit before growth"
        );

        // Grow the shard past the growth factor: the next call re-fits.
        for i in 300..300 * AUTO_CALIBRATE_GROWTH as u32 {
            let v: Vec<f64> = (0..DIM)
                .map(|d| f64::from((i + d as u32) % 89) / 89.0)
                .collect();
            let id = index.insert_to_storage(&v).unwrap();
            raw.insert(id, v.iter().map(|&x| x as f32).collect());
        }
        assert!(maybe_auto_calibrate(&index, &raw, None, None, 256, "t").is_some());
        assert_eq!(index.calibrated_at(), 300 * AUTO_CALIBRATE_GROWTH);
    }

    #[test]
    fn pq_waits_for_enough_samples_per_centroid() {
        let (_d, index, raw) = fill(QuantizationMode::ProductQuantization, 1500);
        assert!(maybe_auto_calibrate(&index, &raw, None, None, 64, "t").is_none());
        assert!(
            index.needs_calibration(),
            "PQ keeps the default codebook below 4096 vectors"
        );
    }

    #[test]
    fn modes_without_training_are_ignored() {
        let dir = tempfile::tempdir().unwrap();
        let store = Arc::new(VectorStore::new(dir.path(), DIM + 4));
        let index = HnswIndex::<EuclideanMetric>::new(
            store,
            QuantizationMode::ScalarI8,
            Arc::new(GlobalConfig::default()),
            DIM,
        );
        assert!(maybe_auto_calibrate(&index, &DashMap::new(), None, None, 1, "t").is_none());
    }

    #[test]
    fn calibration_falls_back_to_the_payload_store() {
        // Raw cache holds only the training sample; every other exact vector comes from
        // the payload store, so all codes are still re-encoded.
        let (_d, index, full) = fill(QuantizationMode::PQ4, 600);
        let pdir = tempfile::tempdir().unwrap();
        let payload = PayloadStore::open(pdir.path(), 1).unwrap();
        for e in &full {
            let bytes: Vec<u8> = e.value().iter().flat_map(|x| x.to_le_bytes()).collect();
            payload.insert(*e.key(), &bytes).unwrap();
        }
        let partial: DashMap<u32, Vec<f32>> = DashMap::new();
        for e in full.iter().take(300) {
            partial.insert(*e.key(), e.value().clone());
        }
        assert_eq!(
            maybe_auto_calibrate(&index, &partial, None, Some(&payload), 256, "t"),
            Some((600, 0)),
            "vectors missing from the raw cache are read from the payload store"
        );
        // Without the payload store the other 300 keep their old code.
        let (_d2, index2, full2) = fill(QuantizationMode::PQ4, 600);
        let half: DashMap<u32, Vec<f32>> = DashMap::new();
        for e in full2.iter().take(300) {
            half.insert(*e.key(), e.value().clone());
        }
        assert_eq!(
            maybe_auto_calibrate(&index2, &half, None, None, 256, "t"),
            Some((300, 300))
        );
    }

    #[test]
    fn coarse_rerank_pool_is_the_same_for_any_shard_count() {
        // Total pool = shards × per-shard top_k × factor, in units of top_k × oversample.
        let total = |s: usize| s * if s == 1 { 1 } else { 2 } * coarse_pool_factor(s);
        assert_eq!(total(1), COARSE_RERANK_POOL);
        assert_eq!(total(12), COARSE_RERANK_POOL, "pre-4.2.5 default layout");
        for s in [2, 3, 4, 6, 8, 16, 32] {
            assert!(total(s) >= COARSE_RERANK_POOL, "{s} shards: {}", total(s));
            assert!(
                total(s) < 2 * COARSE_RERANK_POOL + 2 * s,
                "{s} shards: {}",
                total(s)
            );
        }
    }

    #[test]
    fn raw_cache_budget_is_split_across_shards() {
        // 256 MiB default, 1024-D vectors (4,160 B incl. overhead).
        let one = raw_cache_capacity(1024, 1, false);
        let twelve = raw_cache_capacity(1024, 12, false);
        assert!((60_000..=70_000).contains(&one), "{one}");
        assert!(twelve * 12 <= one + 12 && twelve >= 256);
        assert!(
            raw_cache_capacity(16, 1, false) > one,
            "small vectors fit more entries"
        );
    }
}
