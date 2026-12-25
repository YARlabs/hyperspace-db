//! Regression tests for v4.3.0 parallel HNSW build connectivity, atomic entry_state,
//! and immutable vs live-mutated FlatLayer0Segment equivalence.

use hyperspace_core::{
    CosineMetric, EuclideanMetric, GlobalConfig, LorentzMetric, Metric, PoincareMetric,
    QuantizationMode, SearchParams,
};
use hyperspace_index::HnswIndex;
use hyperspace_store::VectorStore;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use tempfile::tempdir;

fn sample_normal(rng: &mut StdRng) -> f64 {
    let u1 = rng.gen_range(1e-7f64..1.0);
    let u2 = rng.gen_range(0.0f64..std::f64::consts::TAU);
    (-2.0 * u1.ln()).sqrt() * u2.cos()
}

fn gen_clustered(n: usize, dim: usize, clusters: usize, seed: u64) -> Vec<Vec<f64>> {
    let mut rng = StdRng::seed_from_u64(seed);
    let centers: Vec<Vec<f64>> = (0..clusters)
        .map(|_| (0..dim).map(|_| sample_normal(&mut rng)).collect())
        .collect();
    (0..n)
        .map(|i| {
            let c = &centers[i % clusters];
            c.iter()
                .map(|&x| x + sample_normal(&mut rng) * 0.65)
                .collect()
        })
        .collect()
}

fn gen_cosine(n: usize, dim: usize, clusters: usize, seed: u64) -> Vec<Vec<f64>> {
    let mut vecs = gen_clustered(n, dim, clusters, seed);
    for v in &mut vecs {
        let norm = v.iter().map(|x| x * x).sum::<f64>().sqrt().max(1e-9);
        for x in v.iter_mut() {
            *x /= norm;
        }
    }
    vecs
}

fn gen_poincare(n: usize, dim: usize, clusters: usize, seed: u64) -> Vec<Vec<f64>> {
    let mut vecs = gen_clustered(n, dim, clusters, seed);
    for v in &mut vecs {
        let norm = v.iter().map(|x| x * x).sum::<f64>().sqrt().max(1e-9);
        let target_r = 0.2 + (norm % 0.65);
        for x in v.iter_mut() {
            *x = (*x / norm) * target_r;
        }
    }
    vecs
}

fn gen_lorentz(n: usize, dim: usize, clusters: usize, seed: u64) -> Vec<Vec<f64>> {
    let mut rng = StdRng::seed_from_u64(seed);
    let centers: Vec<Vec<f64>> = (0..clusters)
        .map(|_| {
            (0..dim - 1)
                .map(|_| sample_normal(&mut rng) * 0.8)
                .collect()
        })
        .collect();
    (0..n)
        .map(|i| {
            let c = &centers[i % clusters];
            let mut v = Vec::with_capacity(dim);
            v.push(1.0);
            let mut sp_sq = 0.0;
            for &cx in c {
                let x = cx + sample_normal(&mut rng) * 0.25;
                sp_sq += x * x;
                v.push(x);
            }
            v[0] = (1.0 + sp_sq).sqrt();
            v
        })
        .collect()
}

fn recall_at_10<M: Metric>(
    index: &HnswIndex<M>,
    vecs: &[Vec<f64>],
    queries: &[Vec<f64>],
    ef: usize,
) -> f64 {
    let params = SearchParams {
        top_k: 10,
        ef_search: ef,
        ..Default::default()
    };
    let empty = HashMap::new();
    let mut hits = 0usize;
    for q in queries {
        let mut gt: Vec<(u32, f64)> = vecs
            .iter()
            .enumerate()
            .map(|(i, v)| (i as u32, M::distance(q, v)))
            .collect();
        gt.sort_by(|a, b| a.1.total_cmp(&b.1));
        let gt_set: HashSet<u32> = gt.into_iter().take(10).map(|(id, _)| id).collect();
        for (id, _) in index.search(q, &empty, &[], &params).into_iter().take(10) {
            if gt_set.contains(&id) {
                hits += 1;
            }
        }
    }
    hits as f64 / (queries.len() * 10) as f64
}

fn verify_parallel_build<M: Metric>(vecs: &[Vec<f64>], queries: &[Vec<f64>]) {
    let dir = tempdir().unwrap();
    let dim = vecs[0].len();
    let store = Arc::new(VectorStore::new(dir.path(), dim * 4 + 4));
    let index = HnswIndex::<M>::new_with_storage_precision(
        store,
        QuantizationMode::None,
        Arc::new(GlobalConfig::default()),
        true,
        dim,
    );
    let mut items = Vec::with_capacity(vecs.len());
    for v in vecs {
        let id = index.insert_to_storage(v).unwrap();
        items.push((id, HashMap::new()));
    }
    index.index_nodes_parallel(items).unwrap();

    let comps = index.graph_connected_components(0, 1, 100, vecs.len());
    assert_eq!(
        comps.len(),
        1,
        "{}: expected 1 connected component, got {}",
        M::name(),
        comps.len()
    );
    let min_deg = (0..vecs.len() as u32)
        .map(|id| index.graph_neighbors(id, 0, 128).unwrap().len())
        .min()
        .unwrap();
    assert!(min_deg >= 1, "{}: found degree-0 node", M::name());

    let r = recall_at_10(&index, vecs, queries, 64);
    assert!(
        r >= 0.95,
        "{}: expected Recall@10 >= 0.95, got {r:.4}",
        M::name()
    );
}

#[test]
fn parallel_build_is_connected_and_high_recall_across_metrics() {
    let n = 5_000;
    let dim = 64;
    let l2 = gen_clustered(n, dim, 50, 1);
    verify_parallel_build::<EuclideanMetric>(&l2, &l2[..80]);

    let cos = gen_cosine(n, dim, 50, 2);
    verify_parallel_build::<CosineMetric>(&cos, &cos[..80]);

    let poin = gen_poincare(n, dim, 50, 3);
    verify_parallel_build::<PoincareMetric>(&poin, &poin[..80]);

    let lor = gen_lorentz(n, dim, 50, 4);
    verify_parallel_build::<LorentzMetric>(&lor, &lor[..80]);
}

#[test]
fn flat_layer0_immutable_and_mutated_equivalence() {
    hyperspace_index::set_flat_scan_limit(Some(0));
    let dir = tempdir().unwrap();
    let dim = 32;
    let store = Arc::new(VectorStore::new(dir.path(), dim * 4 + 4));
    let index = HnswIndex::<EuclideanMetric>::new_with_storage_precision(
        store.clone(),
        QuantizationMode::None,
        Arc::new(GlobalConfig::default()),
        true,
        dim,
    );

    let vecs = gen_clustered(1_000, dim, 20, 77);
    let mut items = Vec::with_capacity(vecs.len());
    for v in &vecs {
        let id = index.insert_to_storage(v).unwrap();
        items.push((id, HashMap::new()));
    }
    index.index_nodes_parallel(items).unwrap();

    let params = SearchParams {
        top_k: 10,
        ef_search: 64,
        ..Default::default()
    };
    let empty = HashMap::new();
    let live_res = index.search(&vecs[0], &empty, &[], &params);

    let flat_seg = index.freeze_flat_layer0();
    assert!(flat_seg.is_immutable());
    assert!(flat_seg.neighbors_slice_if_immutable(0).is_some());
    let flat_res = index.search(&vecs[0], &empty, &[], &params);
    assert_eq!(
        live_res, flat_res,
        "Immutable FlatL0 must match live Layer0Arena"
    );

    // Mutate in place via update_neighbors_in_place -> must flip immutable flag cleanly
    let orig_nbrs = flat_seg.get_neighbors(0).to_vec();
    assert!(flat_seg.update_neighbors_in_place(0, &orig_nbrs));
    assert!(!flat_seg.is_immutable());
    assert!(flat_seg.neighbors_slice_if_immutable(0).is_none());
    let mutated_res = index.search(&vecs[0], &empty, &[], &params);
    assert_eq!(
        live_res, mutated_res,
        "Mutated FlatL0 must still match live Layer0Arena"
    );

    // Persist + reload (Mmap FlatL0 is always immutable)
    let snap_path = dir.path().join("index.snap");
    index.save_snapshot(&snap_path).unwrap();
    let loaded = HnswIndex::<EuclideanMetric>::load_snapshot_with_storage_precision(
        &snap_path,
        store,
        QuantizationMode::None,
        Arc::new(GlobalConfig::default()),
        true,
        dim,
    )
    .unwrap();
    assert!(loaded.has_flat_layer0());
    let loaded_res = loaded.search(&vecs[0], &empty, &[], &params);
    assert_eq!(
        live_res, loaded_res,
        "Mmap FlatL0 must match live Layer0Arena"
    );
}

#[test]
fn update_storage_invalidates_stale_flat_layer0() {
    hyperspace_index::set_flat_scan_limit(Some(0));
    let dir = tempdir().unwrap();
    let dim = 16;
    let store = Arc::new(VectorStore::new(dir.path(), dim * 4 + 4));
    let index = HnswIndex::<EuclideanMetric>::new_with_storage_precision(
        store,
        QuantizationMode::None,
        Arc::new(GlobalConfig::default()),
        true,
        dim,
    );

    let vecs = gen_clustered(400, dim, 10, 88);
    let mut items = Vec::with_capacity(vecs.len());
    for v in &vecs {
        let id = index.insert_to_storage(v).unwrap();
        items.push((id, HashMap::new()));
    }
    index.index_nodes_parallel(items).unwrap();
    index.ensure_flat_layer0();
    assert!(index.has_flat_layer0());

    // Move node 0 to a brand-new far coordinate and verify search sees the new position
    let new_pos = vec![100.0f64; dim];
    index.update_storage(0, &new_pos).unwrap();
    assert!(
        !index.has_flat_layer0(),
        "update_storage must invalidate stale FlatLayer0Segment"
    );
    index.index_node(0, HashMap::new()).unwrap();

    let params = SearchParams {
        top_k: 5,
        ef_search: 64,
        ..Default::default()
    };
    let res = index.search(&new_pos, &HashMap::new(), &[], &params);
    assert_eq!(
        res[0].0, 0,
        "Updated vector must be top-1 match at new coordinate"
    );
    assert!(res[0].1 < 1e-4);
}
