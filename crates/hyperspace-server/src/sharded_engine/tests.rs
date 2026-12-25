use super::search::{parallel_fanout, shard_fanout, InFlight, SEARCHES_IN_FLIGHT};
use super::*;
use hyperspace_core::{EuclideanMetric, Metric};
use tempfile::tempdir;

#[test]
fn fanout_goes_sequential_once_every_core_is_busy() {
    let cores = std::thread::available_parallelism().map_or(8, std::num::NonZero::get);
    assert!(parallel_fanout(1));
    assert!(parallel_fanout(cores - 1));
    assert!(!parallel_fanout(cores));
    let before = SEARCHES_IN_FLIGHT.load(Ordering::Relaxed);
    {
        let (_g, n) = InFlight::enter();
        assert!(n > before);
    }
    // Guards release on drop (other tests may run searches concurrently: only check
    // that this guard did not leak).
    assert!(SEARCHES_IN_FLIGHT.load(Ordering::Relaxed) <= before + 64);
}

#[test]
fn shard_count_follows_expected_size() {
    assert_eq!(shards_for(None, 2_000_000, 12), 1, "no hint: one shard");
    assert_eq!(shards_for(Some(0), 2_000_000, 12), 1);
    assert_eq!(shards_for(Some(100_000), 2_000_000, 12), 1);
    assert_eq!(shards_for(Some(2_000_000), 2_000_000, 12), 1);
    assert_eq!(shards_for(Some(2_000_001), 2_000_000, 12), 2);
    assert_eq!(shards_for(Some(9_000_000), 2_000_000, 12), 5);
    assert_eq!(
        shards_for(Some(1_000_000_000), 2_000_000, 12),
        12,
        "capped at cores"
    );
    assert_eq!(shards_for(Some(10), 0, 4), 4, "target 0 treated as 1");
}

#[test]
fn shard_fanout_keeps_full_ef_per_shard() {
    let p = SearchParams {
        top_k: 10,
        ef_search: 100,
        ..Default::default()
    };
    assert_eq!(shard_fanout(&p), (20, 100));

    // A beam smaller than the per-shard candidate count is widened to it.
    let p = SearchParams {
        top_k: 10,
        ef_search: 8,
        ..Default::default()
    };
    assert_eq!(shard_fanout(&p), (20, 20));

    // ef_search == 0 still means "collection default" on every shard.
    let p = SearchParams {
        top_k: 3,
        ef_search: 0,
        ..Default::default()
    };
    assert_eq!(shard_fanout(&p), (9, 0));
}

fn unit(i: u32, dim: usize) -> Vec<f64> {
    let v: Vec<f64> = (0..dim)
        .map(|d| {
            let mut x = (u64::from(i) << 20 | d as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
            x ^= x >> 31;
            (x % 20_001) as f64 / 10_000.0 - 1.0 + f64::from(i % 7) * 0.3
        })
        .collect();
    let n = v.iter().map(|x| x * x).sum::<f64>().sqrt();
    v.into_iter().map(|x| x / n).collect()
}

/// Quantized sharded collections rerank the merged candidates once against the exact
/// store: results are the exact top-k with exact distances, for batch and single
/// inserts alike (batch inserts used to have no exact copy beyond the heap cache).
#[tokio::test]
async fn deferred_rerank_returns_the_exact_top_k() {
    let dir = tempdir().unwrap();
    let (tx, _) = broadcast::channel(128);
    let dim = 48;
    let schema = CollectionSchema {
        components: vec![hyperspace_proto::hyperspace::VectorComponent {
            name: "default".to_string(),
            metric: "l2".to_string(),
            full_dimension: dim as u32,
            weight: 1.0,
        }],
        cascade_pipeline: vec![],
        encrypted: Some(false),
    };
    let col = ShardedCollection::<EuclideanMetric>::new(
        "rr".to_string(),
        "node_1".to_string(),
        dir.path().to_path_buf(),
        hyperspace_core::QuantizationMode::ScalarI8,
        tx,
        dim,
        schema,
        Some(4),
    )
    .await
    .unwrap();
    let n = 1200u32;
    let batch: Vec<(Vec<f64>, u32, HashMap<String, String>)> = (0..n - 100)
        .map(|i| (unit(i, dim), i, HashMap::new()))
        .collect();
    col.insert_batch(batch, 1, Durability::Default)
        .await
        .unwrap();
    for i in n - 100..n {
        col.insert(&unit(i, dim), i, HashMap::new(), 2, Durability::Default)
            .await
            .unwrap();
    }
    for _ in 0..400 {
        if col.queue_size() == 0 && col.write_buffer_size() == 0 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    let params = SearchParams {
        top_k: 10,
        ef_search: 64,
        ..Default::default()
    };
    let mut rerank = HashMap::new();
    rerank.insert("rerank".to_string(), "1".to_string());
    for qi in 0..15u32 {
        let q = unit(50_000 + qi, dim);
        let mut exact: Vec<(f64, u32)> = (0..n)
            .map(|i| (EuclideanMetric::distance(&unit(i, dim), &q), i))
            .collect();
        exact.sort_by(|a, b| a.0.total_cmp(&b.0));
        let got = col.search(&q, &rerank, &[], &params).await.unwrap();
        let ids: Vec<u32> = got.iter().map(|r| r.0).collect();
        let want: Vec<u32> = exact.iter().take(10).map(|e| e.1).collect();
        assert_eq!(ids, want, "query {qi}");
        for (r, e) in got.iter().zip(&exact) {
            assert!(
                (r.1 - e.0).abs() < 1e-4,
                "exact distance: {} vs {}",
                r.1,
                e.0
            );
        }
    }
}

/// `graph_depth` appends the points that the user's edges connect to the hits: with their
/// true distance, nearest first, within the filters and the limit.
#[tokio::test]
async fn search_follows_the_users_edges() {
    let dir = tempdir().unwrap();
    let (tx, _) = broadcast::channel(16);
    let col = ShardedCollection::<hyperspace_core::CosineMetric>::new(
        "linked".to_string(),
        "node_1".to_string(),
        dir.path().to_path_buf(),
        hyperspace_core::QuantizationMode::None,
        tx,
        2,
        CollectionSchema::default(),
        Some(4),
    )
    .await
    .unwrap();
    // Point i sits at i * 10 degrees; odd points are "b".
    let at = |i: u32| {
        let angle = (f64::from(i) * 10.0).to_radians();
        vec![3.0 * angle.cos(), 3.0 * angle.sin()]
    };
    for i in 0..12u32 {
        let kind = if i % 2 == 0 { "a" } else { "b" };
        let meta = HashMap::from([("kind".to_string(), kind.to_string())]);
        col.insert(&at(i), i, meta, 1, Durability::Default)
            .await
            .unwrap();
    }
    let search = |depth, limit, filter: &[(&str, &str)]| {
        let params = SearchParams {
            top_k: 1,
            graph_depth: depth,
            graph_limit: limit,
            ..Default::default()
        };
        let filter: HashMap<String, String> = filter
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect();
        let col = &col;
        async move {
            let hits = col.search(&[1.0, 0.0], &filter, &[], &params).await;
            hits.unwrap()
        }
    };
    let ids = |hits: &[SearchResult]| hits.iter().map(|h| h.0).collect::<Vec<_>>();

    // Without edges nothing is added.
    assert_eq!(ids(&search(3, 0, &[]).await), [0]);
    col.graph_link_batch(&[
        (0, 9, 1, 1.0),
        (0, 6, 1, 1.0),
        (6, 11, 1, 1.0),
        (11, 0, 1, 1.0),
    ])
    .unwrap();
    assert_eq!(ids(&search(0, 0, &[]).await), [0]);
    let hits = search(1, 0, &[]).await;
    assert_eq!(ids(&hits), [0, 6, 9]);
    assert_eq!(ids(&search(2, 0, &[]).await), [0, 6, 9, 11]);
    assert_eq!(ids(&search(2, 1, &[]).await), [0, 6]);
    assert_eq!(ids(&search(2, 0, &[("kind", "a")]).await), [0, 6]);

    // The distance is the one that a plain search gives the same point.
    let params = SearchParams {
        top_k: 12,
        ..Default::default()
    };
    let plain = col.search(&[1.0, 0.0], &HashMap::new(), &[], &params).await;
    let plain: HashMap<u32, f64> = plain.unwrap().into_iter().map(|h| (h.0, h.1)).collect();
    for hit in &hits {
        assert!((hit.1 - plain[&hit.0]).abs() < 1e-6, "{hit:?} {plain:?}");
    }
    // A deleted point is not followed to.
    col.delete(6).await.unwrap();
    assert_eq!(ids(&search(1, 0, &[]).await), [0, 9]);
}

/// 1-bit codes keep the true neighbours only within a wide candidate pool, so they keep
/// reranking inside every shard (in parallel) instead of after the merge.
#[tokio::test]
async fn deferred_rerank_keeps_recall_for_coarse_codes() {
    let dir = tempdir().unwrap();
    let (tx, _) = broadcast::channel(128);
    let dim = 64;
    let schema = CollectionSchema {
        components: vec![hyperspace_proto::hyperspace::VectorComponent {
            name: "default".to_string(),
            metric: "l2".to_string(),
            full_dimension: dim as u32,
            weight: 1.0,
        }],
        cascade_pipeline: vec![],
        encrypted: Some(false),
    };
    let col = ShardedCollection::<EuclideanMetric>::new(
        "rr_bin".to_string(),
        "node_1".to_string(),
        dir.path().to_path_buf(),
        hyperspace_core::QuantizationMode::Binary,
        tx,
        dim,
        schema,
        Some(4),
    )
    .await
    .unwrap();
    let n = 2000u32;
    let batch: Vec<(Vec<f64>, u32, HashMap<String, String>)> =
        (0..n).map(|i| (unit(i, dim), i, HashMap::new())).collect();
    col.insert_batch(batch, 1, Durability::Default)
        .await
        .unwrap();
    for _ in 0..400 {
        if col.queue_size() == 0 && col.write_buffer_size() == 0 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    let params = SearchParams {
        top_k: 10,
        ef_search: 64,
        ..Default::default()
    };
    let mut rerank = HashMap::new();
    rerank.insert("rerank".to_string(), "1".to_string());
    let mut hits = 0;
    for qi in 0..20u32 {
        let q = unit(90_000 + qi, dim);
        let mut exact: Vec<(f64, u32)> = (0..n)
            .map(|i| (EuclideanMetric::distance(&unit(i, dim), &q), i))
            .collect();
        exact.sort_by(|a, b| a.0.total_cmp(&b.0));
        let want: Vec<u32> = exact.iter().take(10).map(|e| e.1).collect();
        let got = col.search(&q, &rerank, &[], &params).await.unwrap();
        hits += got.iter().filter(|r| want.contains(&r.0)).count();
    }
    assert!(hits >= 180, "extreme + rerank recall {hits}/200");
}

/// `search_u64` shares the scatter-gather core: 64-bit ids, metadata fetched after the
/// merge, payloads from the owning shard and the exact rerank all apply to it.
#[tokio::test]
async fn search_u64_reranks_and_returns_metadata() {
    let dir = tempdir().unwrap();
    let (tx, _) = broadcast::channel(128);
    let dim = 32;
    let schema = CollectionSchema {
        components: vec![hyperspace_proto::hyperspace::VectorComponent {
            name: "default".to_string(),
            metric: "l2".to_string(),
            full_dimension: dim as u32,
            weight: 1.0,
        }],
        cascade_pipeline: vec![],
        encrypted: Some(false),
    };
    let col = ShardedCollection::<EuclideanMetric>::new(
        "u64".to_string(),
        "node_1".to_string(),
        dir.path().to_path_buf(),
        hyperspace_core::QuantizationMode::ScalarI8,
        tx,
        dim,
        schema,
        Some(3),
    )
    .await
    .unwrap();
    let base: u64 = 5_000_000_000;
    for i in 0..600u32 {
        let mut meta = HashMap::new();
        meta.insert("i".to_string(), i.to_string());
        let id = base + u64::from(i) * 7;
        col.insert_u64(&unit(i, dim), id, meta, 1, Durability::Default)
            .await
            .unwrap();
    }
    for _ in 0..400 {
        if col.queue_size() == 0 && col.write_buffer_size() == 0 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    let mut rerank = HashMap::new();
    rerank.insert("rerank".to_string(), "1".to_string());
    for qi in [3u32, 250, 599] {
        let q = unit(qi, dim);
        let got = col
            .search_u64(
                &q,
                &rerank,
                &[],
                &SearchParams {
                    top_k: 5,
                    ef_search: 64,
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert_eq!(got[0].0, base + u64::from(qi) * 7, "self match for {qi}");
        assert!(got[0].1 < 1e-6, "exact distance after rerank: {}", got[0].1);
        assert_eq!(
            got[0].2.get("i"),
            Some(&qi.to_string()),
            "metadata after merge"
        );
        for w in got.windows(2) {
            assert!(w[0].1 <= w[1].1, "ascending distances");
        }
    }
}

#[tokio::test]
async fn test_sharded_collection_insert_and_scatter_gather_search() {
    let dir = tempdir().unwrap();
    let (tx, _) = broadcast::channel(128);
    let schema = CollectionSchema {
        components: vec![hyperspace_proto::hyperspace::VectorComponent {
            name: "default".to_string(),
            metric: "euclidean".to_string(),
            full_dimension: 4,
            weight: 1.0,
        }],
        cascade_pipeline: vec![],
        encrypted: Some(false),
    };

    // Create sharded collection with 4 core shards
    let collection = ShardedCollection::<EuclideanMetric>::new(
        "test_sharded".to_string(),
        "node_1".to_string(),
        dir.path().to_path_buf(),
        hyperspace_core::QuantizationMode::None,
        tx,
        4,
        schema,
        Some(4),
    )
    .await
    .unwrap();

    assert_eq!(collection.num_shards, 4);

    // Insert vectors across different IDs
    let v0 = vec![1.0, 0.0, 0.0, 0.0];
    let v1 = vec![0.0, 1.0, 0.0, 0.0];
    let v2 = vec![0.0, 0.0, 1.0, 0.0];
    let v3 = vec![0.0, 0.0, 0.0, 1.0];

    collection
        .insert(&v0, 0, HashMap::new(), 1, Durability::Default)
        .await
        .unwrap();
    collection
        .insert(&v1, 1, HashMap::new(), 2, Durability::Default)
        .await
        .unwrap();
    collection
        .insert(&v2, 2, HashMap::new(), 3, Durability::Default)
        .await
        .unwrap();
    collection
        .insert(&v3, 3, HashMap::new(), 4, Durability::Default)
        .await
        .unwrap();

    assert_eq!(collection.count(), 4);

    // Search near v0
    let query = vec![0.9, 0.1, 0.0, 0.0];
    let params = SearchParams {
        top_k: 2,
        ef_search: 16,
        ..Default::default()
    };

    let results = collection
        .search(&query, &HashMap::new(), &[], &params)
        .await
        .unwrap();

    assert_eq!(results.len(), 2);
    // ID 0 must be closest to query [0.9, 0.1, 0, 0]
    assert_eq!(results[0].0, 0);

    // Test delete: soft delete marks the node as deleted in index
    collection.delete(1).await.unwrap();
    let results_after = collection
        .search(&[0.0, 1.0, 0.0, 0.0], &HashMap::new(), &[], &params)
        .await
        .unwrap();
    assert!(results_after.iter().all(|r| r.0 != 1));
}

/// Before 4.3.0 a sharded collection had one log for all shards.
#[tokio::test(flavor = "multi_thread")]
async fn collection_log_of_older_versions_moves_into_the_shards() {
    let dir = tempdir().unwrap();
    let log = dir.path().join("wal.log");
    let none = HashMap::new();
    let new = HashMap::from([("v".to_string(), "new".to_string())]);
    {
        let mut wal = Wal::new(&log, hyperspace_store::wal::WalSyncMode::Async).unwrap();
        for id in 0..40u32 {
            wal.append(id, &[f64::from(id), 1.0], &none, u64::from(id) + 1)
                .unwrap();
        }
        wal.append(7, &[70.0, 2.0], &none, 41).unwrap();
        wal.append_delete(9, 42).unwrap();
        wal.append_update_payload(10, &new, 43).unwrap();
        wal.sync().unwrap();
    }
    // The second start must find everything in the shards.
    for start in 1..=2 {
        let (tx, _) = broadcast::channel(256);
        let col = ShardedCollection::<EuclideanMetric>::new(
            "old".to_string(),
            "node".to_string(),
            dir.path().to_path_buf(),
            hyperspace_core::QuantizationMode::None,
            tx,
            2,
            CollectionSchema::default(),
            Some(4),
        )
        .await
        .unwrap();
        assert!(!log.exists(), "start {start}");
        assert_eq!(col.count(), 39, "start {start}");
        let points = col.get_points(&[7, 9, 10]);
        assert_eq!(points.len(), 2, "start {start}");
        assert_eq!(points[0].1, vec![70.0, 2.0]);
        assert_eq!(points[1].2.get("v").map(String::as_str), Some("new"));
        drop(col);
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    }
}

async fn open_old(dir: &std::path::Path) -> ShardedCollection<EuclideanMetric> {
    let (tx, _) = broadcast::channel(256);
    ShardedCollection::<EuclideanMetric>::new(
        "old".to_string(),
        "node".to_string(),
        dir.to_path_buf(),
        hyperspace_core::QuantizationMode::None,
        tx,
        2,
        CollectionSchema::default(),
        Some(2),
    )
    .await
    .unwrap()
}

/// Old servers logged deletes per shard, with clocks unrelated to those of the writes.
#[tokio::test(flavor = "multi_thread")]
async fn old_deletes_hold_but_never_take_a_rewritten_point() {
    let dir = tempdir().unwrap();
    let none = HashMap::new();
    let log = dir.path().join("wal.log");
    let sync = hyperspace_store::wal::WalSyncMode::Async;
    let mut wal = Wal::new(&log, sync).unwrap();
    for (id, clock) in [(2, 90), (4, 91), (6, 92)] {
        wal.append(id, &[f64::from(id), 1.0], &none, clock).unwrap();
    }
    wal.append(4, &[40.0, 1.0], &none, 93).unwrap();
    wal.sync().unwrap();
    std::fs::create_dir(dir.path().join("shard_0")).unwrap();
    let mut deletes = Wal::new(&dir.path().join("shard_0/wal.log"), sync).unwrap();
    // 2 before its write by the clock; 4 after its last write by the clock.
    deletes.append_delete(2, 1).unwrap();
    deletes.append_delete(4, 200).unwrap();
    deletes.sync().unwrap();
    drop((wal, deletes));
    let unified = std::fs::read(&log).unwrap();

    for interrupted in [false, true] {
        if interrupted {
            // A crash before the merged log was removed: nothing may change.
            std::fs::write(&log, &unified).unwrap();
        }
        let col = open_old(dir.path()).await;
        let points = col.get_points(&[2, 4, 6]);
        let ids: Vec<u32> = points.iter().map(|p| p.0).collect();
        assert_eq!(ids, [4, 6], "interrupted: {interrupted}");
        assert_eq!(points[0].1, vec![40.0, 1.0]);
        drop(col);
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    }
}
