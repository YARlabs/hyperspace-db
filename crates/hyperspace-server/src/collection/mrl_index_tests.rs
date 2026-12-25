use super::{mrl_index_dimension, mrl_prefix, resolve_index_dim, MRL_INDEX_MARKER};
use hyperspace_core::{CosineMetric, EuclideanMetric, PoincareMetric};
use hyperspace_proto::hyperspace::{CollectionSchema, MrlLayer, VectorComponent};

fn schema(components: usize, cutoff: u32) -> CollectionSchema {
    CollectionSchema {
        components: (0..components)
            .map(|i| VectorComponent {
                name: format!("c{i}"),
                metric: "cosine".into(),
                full_dimension: 256,
                weight: 1.0,
            })
            .collect(),
        cascade_pipeline: vec![MrlLayer {
            component_name: "c0".into(),
            cutoff_dimension: cutoff,
            store_in_ram: true,
            rerank_top_k: 0,
        }],
        encrypted: None,
    }
}

#[test]
fn eligibility() {
    assert_eq!(
        mrl_index_dimension::<CosineMetric>(&schema(1, 64), 256),
        Some(64)
    );
    assert_eq!(
        mrl_index_dimension::<EuclideanMetric>(&schema(1, 64), 256),
        Some(64)
    );
    assert_eq!(
        mrl_index_dimension::<PoincareMetric>(&schema(1, 64), 256),
        None,
        "l2 / cosine only"
    );
    assert_eq!(
        mrl_index_dimension::<CosineMetric>(&schema(2, 64), 256),
        None,
        "single component"
    );
    assert_eq!(
        mrl_index_dimension::<CosineMetric>(&schema(1, 256), 256),
        None,
        "cutoff < dim"
    );
    assert_eq!(
        mrl_index_dimension::<CosineMetric>(&schema(1, 4), 256),
        None,
        "tiny cutoff"
    );
    let mut no_cascade = schema(1, 64);
    no_cascade.cascade_pipeline.clear();
    assert_eq!(mrl_index_dimension::<CosineMetric>(&no_cascade, 256), None);
}

#[test]
fn marker_decides_the_layout() {
    let fresh = tempfile::tempdir().unwrap();
    assert_eq!(resolve_index_dim(fresh.path(), 256, Some(64)), 64);
    assert!(fresh.path().join(MRL_INDEX_MARKER).exists());
    // The marker wins on reopen, whatever the schema says now.
    assert_eq!(resolve_index_dim(fresh.path(), 256, None), 64);

    // Pre-existing full-dimension data without a marker stays full.
    let legacy = tempfile::tempdir().unwrap();
    std::fs::write(legacy.path().join("chunk_0.hyp"), b"x").unwrap();
    assert_eq!(resolve_index_dim(legacy.path(), 256, Some(64)), 256);
    assert!(!legacy.path().join(MRL_INDEX_MARKER).exists());

    let plain = tempfile::tempdir().unwrap();
    assert_eq!(resolve_index_dim(plain.path(), 256, None), 256);
    assert!(!plain.path().join(MRL_INDEX_MARKER).exists());
}

#[test]
fn prefix_view() {
    let v = vec![3.0, 4.0, 12.0];
    assert_eq!(&*mrl_prefix::<CosineMetric>(&v, 2), &[0.6, 0.8]);
    assert_eq!(&*mrl_prefix::<EuclideanMetric>(&v, 2), &[3.0, 4.0]);
    assert!(matches!(
        mrl_prefix::<CosineMetric>(&v, 3),
        std::borrow::Cow::Borrowed(_)
    ));
}

#[tokio::test]
async fn reconsolidate_moves_poincare_vectors_closer_to_target() {
    use super::CollectionImpl;
    use hyperspace_core::{Collection, SearchParams};
    use std::collections::HashMap;

    let dir = tempfile::tempdir().unwrap();
    let (tx, _) = tokio::sync::broadcast::channel(16);
    let dim = 8;
    let schema = hyperspace_proto::hyperspace::CollectionSchema {
        components: vec![hyperspace_proto::hyperspace::VectorComponent {
            name: "default".to_string(),
            metric: "poincare".to_string(),
            full_dimension: dim as u32,
            weight: 1.0,
        }],
        cascade_pipeline: vec![],
        encrypted: Some(false),
    };
    let col = CollectionImpl::<hyperspace_core::PoincareMetric>::new_shard(
        "recon_test".to_string(),
        "node_0".to_string(),
        dir.path().to_path_buf(),
        dir.path().join("wal.log"),
        hyperspace_core::QuantizationMode::None,
        tx,
        dim,
        schema,
        1,
    )
    .await
    .unwrap();
    for i in 0..20u32 {
        let mut v = vec![0.01 * f64::from(i); dim];
        v[0] = 0.1;
        let mut meta = HashMap::new();
        meta.insert("tag".to_string(), format!("t{i}"));
        col.insert(
            &v,
            i,
            meta,
            u64::from(i + 1),
            hyperspace_core::Durability::Default,
        )
        .await
        .unwrap();
    }
    // Wait briefly for async indexing
    for _ in 0..40 {
        if col.mem.load().index.count_nodes() >= 20 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }

    let target = vec![0.25f64; dim];
    let before = col
        .search(
            &target,
            &HashMap::new(),
            &[],
            &SearchParams {
                top_k: 5,
                ef_search: 32,
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert!(!before.is_empty());
    let before_dist = before[0].1;

    let updated = col.reconsolidate(&target, 0.25).await.unwrap();
    assert!(updated > 0);

    let after = col
        .search(
            &target,
            &HashMap::new(),
            &[],
            &SearchParams {
                top_k: 5,
                ef_search: 32,
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert!(!after.is_empty());
    assert!(
        after[0].1 < before_dist,
        "Expected closest vector to move closer to target: {} vs {}",
        after[0].1,
        before_dist
    );
    // Metadata must be preserved after relink
    let meta = col.metadata_by_id(after[0].0);
    assert!(meta.contains_key("tag"));
}
