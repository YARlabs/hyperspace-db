//! Release verification benchmark for v4.3.0 P0-P1 improvements:
//! - `index_nodes_parallel` (warmup + atomic entry_state + Layer-0 connectivity repair)
//! - `FlatLayer0Segment` (immutable zero-barrier slice + prefetching) vs `Layer0Arena`

use hyperspace_core::{
    CosineMetric, EuclideanMetric, GlobalConfig, LorentzMetric, Metric, PoincareMetric,
    QuantizationMode, SearchParams,
};
use hyperspace_index::HnswIndex;
use hyperspace_store::VectorStore;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Instant;
use tempfile::tempdir;

fn sample_normal(rng: &mut StdRng) -> f64 {
    let u1 = rng.gen_range(1e-7f64..1.0);
    let u2 = rng.gen_range(0.0f64..std::f64::consts::TAU);
    (-2.0 * u1.ln()).sqrt() * u2.cos()
}

fn gen_clustered(
    n: usize,
    dim: usize,
    clusters: usize,
    dup_frac: f64,
    seed: u64,
) -> (Vec<Vec<f64>>, Vec<Vec<f64>>) {
    let mut rng = StdRng::seed_from_u64(seed);
    let centers: Vec<Vec<f64>> = (0..clusters)
        .map(|_| (0..dim).map(|_| sample_normal(&mut rng)).collect())
        .collect();
    let unique_n = ((n as f64) * (1.0 - dup_frac)).round() as usize;
    let mut vecs: Vec<Vec<f64>> = (0..unique_n)
        .map(|i| {
            let c = &centers[i % clusters];
            c.iter()
                .map(|&x| x + sample_normal(&mut rng) * 0.65)
                .collect()
        })
        .collect();
    for i in unique_n..n {
        vecs.push(vecs[(i * 17) % unique_n.max(1)].clone());
    }
    let queries: Vec<Vec<f64>> = (0..300)
        .map(|i| {
            let c = &centers[i % clusters];
            c.iter()
                .map(|&x| x + sample_normal(&mut rng) * 0.65)
                .collect()
        })
        .collect();
    (vecs, queries)
}

fn gen_cosine(n: usize, dim: usize, clusters: usize, seed: u64) -> (Vec<Vec<f64>>, Vec<Vec<f64>>) {
    let (mut v, mut q) = gen_clustered(n, dim, clusters, 0.0, seed);
    for vec in v.iter_mut().chain(q.iter_mut()) {
        let norm = vec.iter().map(|x| x * x).sum::<f64>().sqrt().max(1e-9);
        for x in vec.iter_mut() {
            *x /= norm;
        }
    }
    (v, q)
}

fn gen_poincare(
    n: usize,
    dim: usize,
    clusters: usize,
    seed: u64,
) -> (Vec<Vec<f64>>, Vec<Vec<f64>>) {
    let (mut v, mut q) = gen_clustered(n, dim, clusters, 0.0, seed);
    for vec in v.iter_mut().chain(q.iter_mut()) {
        let norm = vec.iter().map(|x| x * x).sum::<f64>().sqrt().max(1e-9);
        let r = 0.2 + (norm % 0.65);
        for x in vec.iter_mut() {
            *x = (*x / norm) * r;
        }
    }
    (v, q)
}

fn gen_lorentz(n: usize, dim: usize, clusters: usize, seed: u64) -> (Vec<Vec<f64>>, Vec<Vec<f64>>) {
    let mut rng = StdRng::seed_from_u64(seed);
    let centers: Vec<Vec<f64>> = (0..clusters)
        .map(|_| {
            (0..dim - 1)
                .map(|_| sample_normal(&mut rng) * 0.8)
                .collect()
        })
        .collect();
    let make_pt = |rng: &mut StdRng, c: &[f64]| -> Vec<f64> {
        let mut v = Vec::with_capacity(dim);
        v.push(1.0);
        let mut sp = 0.0;
        for &cx in c {
            let x = cx + sample_normal(rng) * 0.25;
            sp += x * x;
            v.push(x);
        }
        v[0] = (1.0 + sp).sqrt();
        v
    };
    let v = (0..n)
        .map(|i| make_pt(&mut rng, &centers[i % clusters]))
        .collect();
    let q = (0..300)
        .map(|i| make_pt(&mut rng, &centers[i % clusters]))
        .collect();
    (v, q)
}

fn ground_truth<M: Metric>(vecs: &[Vec<f64>], queries: &[Vec<f64>]) -> Vec<HashSet<u32>> {
    queries
        .par_iter()
        .map(|q| {
            let mut dists: Vec<(f64, u32)> = vecs
                .iter()
                .enumerate()
                .map(|(i, v)| (M::distance(q, v), i as u32))
                .collect();
            dists.select_nth_unstable_by(9, |a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            dists.truncate(10);
            dists.into_iter().map(|(_, id)| id).collect()
        })
        .collect()
}

fn measure<M: Metric>(
    index: &HnswIndex<M>,
    queries: &[Vec<f64>],
    gt: &[HashSet<u32>],
    ef: usize,
) -> (f64, f64, f64, f64) {
    let params = SearchParams {
        top_k: 10,
        ef_search: ef,
        ..Default::default()
    };
    let empty = HashMap::new();
    let mut lats = Vec::with_capacity(queries.len());
    let mut hits = 0usize;
    let t0 = Instant::now();
    for (qi, q) in queries.iter().enumerate() {
        let qt0 = Instant::now();
        let res = index.search(q, &empty, &[], &params);
        lats.push(qt0.elapsed().as_secs_f64() * 1e6);
        for (id, _) in res.into_iter().take(10) {
            if gt[qi].contains(&id) {
                hits += 1;
            }
        }
    }
    let qps = queries.len() as f64 / t0.elapsed().as_secs_f64().max(1e-9);
    let recall = hits as f64 / (queries.len() * 10) as f64;
    lats.sort_by(f64::total_cmp);
    (
        recall,
        qps,
        lats[lats.len() / 2],
        lats[(lats.len() * 99) / 100],
    )
}

fn run_case<M: Metric>(
    name: &str,
    vecs: &[Vec<f64>],
    queries: &[Vec<f64>],
    mode: QuantizationMode,
    storage_f32: bool,
) {
    let n = vecs.len();
    let dim = vecs[0].len();
    let elem_size = if mode == QuantizationMode::ScalarI8 {
        dim + 4
    } else {
        dim * 4 + 4
    };
    let dir = tempdir().unwrap();
    let store = Arc::new(VectorStore::new(dir.path(), elem_size));
    let index = HnswIndex::<M>::new_with_storage_precision(
        store.clone(),
        mode,
        Arc::new(GlobalConfig::default()),
        storage_f32,
        dim,
    );

    let st0 = Instant::now();
    let mut items = Vec::with_capacity(n);
    for v in vecs {
        let id = index.insert_to_storage(v).unwrap();
        items.push((id, HashMap::new()));
    }
    let storage_s = st0.elapsed().as_secs_f64();

    let bt0 = Instant::now();
    index.index_nodes_parallel(items).unwrap();
    let build_s = bt0.elapsed().as_secs_f64();

    let gt = ground_truth::<M>(vecs, queries);
    let mut recs = Vec::new();
    let mut live_perf = (0.0, 0.0, 0.0);
    for &ef in &[32, 64, 100, 200] {
        let (r, qps, p50, p99) = measure(&index, queries, &gt, ef);
        recs.push(format!("ef{ef}={:.2}%", r * 100.0));
        if ef == 100 {
            live_perf = (qps, p50, p99);
        }
    }

    index.ensure_flat_layer0();
    let (_, flat_qps, flat_p50, flat_p99) = measure(&index, queries, &gt, 100);

    let snap_path = dir.path().join("index.snap");
    index.save_snapshot(&snap_path).unwrap();
    let loaded = HnswIndex::<M>::load_snapshot_with_storage_precision(
        &snap_path,
        store,
        mode,
        Arc::new(GlobalConfig::default()),
        storage_f32,
        dim,
    )
    .unwrap();
    let (_, mmap_qps, mmap_p50, mmap_p99) = measure(&loaded, queries, &gt, 100);

    let comps = index.graph_connected_components(0, 1, 100, n).len();
    let min_deg = (0..n as u32)
        .map(|id| index.graph_neighbors(id, 0, 128).map_or(0, |v| v.len()))
        .min()
        .unwrap_or(0);

    println!(
        "\n[{name}] N={n} D={dim} metric={} mode={mode:?}",
        M::name()
    );
    println!(
        "  storage={storage_s:.3}s | build_parallel={build_s:.3}s | comps={comps} min_deg={min_deg}"
    );
    println!("  Recall@10: {}", recs.join(" "));
    println!(
        "  Live Arena : QPS={:.0} (P50={:.1}us P99={:.1}us)",
        live_perf.0, live_perf.1, live_perf.2
    );
    println!(
        "  FlatL0 Heap: QPS={:.0} (P50={:.1}us P99={:.1}us)",
        flat_qps, flat_p50, flat_p99
    );
    println!(
        "  FlatL0 Mmap: QPS={:.0} (P50={:.1}us P99={:.1}us)",
        mmap_qps, mmap_p50, mmap_p99
    );
}

fn main() {
    let (v, q) = gen_clustered(10_000, 128, 100, 0.0, 101);
    run_case::<EuclideanMetric>("chunk_10k_128d_l2", &v, &q, QuantizationMode::None, true);

    let (v, q) = gen_clustered(100_000, 128, 250, 0.02, 102);
    run_case::<EuclideanMetric>(
        "mid_100k_128d_l2_dups",
        &v,
        &q,
        QuantizationMode::None,
        true,
    );

    let (v, q) = gen_cosine(50_000, 768, 200, 103);
    run_case::<CosineMetric>(
        "highdim_50k_768d_cosine",
        &v,
        &q,
        QuantizationMode::None,
        true,
    );

    let (v, q) = gen_poincare(50_000, 64, 200, 104);
    run_case::<PoincareMetric>(
        "hyperbolic_50k_64d_poincare",
        &v,
        &q,
        QuantizationMode::None,
        true,
    );

    let (v, q) = gen_lorentz(50_000, 64, 200, 105);
    run_case::<LorentzMetric>(
        "hyperbolic_50k_64d_lorentz",
        &v,
        &q,
        QuantizationMode::None,
        true,
    );

    let (v, q) = gen_clustered(100_000, 128, 250, 0.0, 106);
    run_case::<EuclideanMetric>(
        "quantized_100k_128d_sq8",
        &v,
        &q,
        QuantizationMode::ScalarI8,
        false,
    );

    let (v, q) = gen_clustered(250_000, 128, 500, 0.0, 107);
    run_case::<EuclideanMetric>("scale_250k_128d_l2", &v, &q, QuantizationMode::None, true);
}
