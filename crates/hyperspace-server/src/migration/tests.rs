use super::*;
use tempfile::tempdir;

#[tokio::test]
async fn test_auto_migration_v3_to_v4() {
    let base_dir = tempdir().unwrap();
    let data_dir = base_dir.path();

    // 1. Create a simulated legacy collection in data/legacy_v3/legacy_items
    let legacy_col = data_dir.join("legacy_v3").join("legacy_items");
    fs::create_dir_all(&legacy_col).unwrap();

    // Create meta.json
    let meta = CollectionMetadata {
        dimension: Some(4),
        metric: Some("euclidean".to_string()),
        quantization: "none".to_string(),
        sharded: false,
        encrypted: false,
        vector_count: 0,
        shards: None,
        schema: Some(CollectionSchema {
            components: vec![hyperspace_proto::hyperspace::VectorComponent {
                name: "default".to_string(),
                metric: "euclidean".to_string(),
                full_dimension: 4,
                weight: 1.0,
            }],
            cascade_pipeline: vec![],
            encrypted: Some(false),
        }),
    };
    meta.save(&legacy_col).unwrap();

    // Write some vectors into legacy VectorStore
    let element_size = 4 * 8; // 4 * f64 = 32 bytes
    let store = VectorStore::new(&legacy_col, element_size);
    for i in 0..5 {
        let vec: Vec<f64> = vec![i as f64, (i * 2) as f64, (i * 3) as f64, (i * 4) as f64];
        let mut bytes = Vec::new();
        for f in vec {
            bytes.extend_from_slice(&f.to_le_bytes());
        }
        store.append(&bytes).unwrap();
    }
    assert_eq!(store.count(), 5);

    // 2. Run startup migration!
    let reports = MigrationEngine::run_startup_migration(data_dir)
        .await
        .unwrap();
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].collection_name, "legacy_items");
    assert_eq!(reports[0].vector_count, 5);

    // 3. Verify that v4 directory now exists and legacy files are archived
    let v4_col_dir = data_dir.join("v4").join("legacy_items");
    assert!(v4_col_dir.exists());
    assert!(v4_col_dir.join("meta.json").exists());
    assert!(v4_col_dir.join(".migration_v4_complete.json").exists());

    // Verify archived to legacy_v3_migrated
    let archived = data_dir.join("legacy_v3_migrated").join("legacy_items");
    assert!(archived.exists());

    // 4. Running migration again should find 0 candidates (idempotent)
    let reports2 = MigrationEngine::run_startup_migration(data_dir)
        .await
        .unwrap();
    assert!(reports2.is_empty());
}

#[tokio::test]
async fn test_migration_from_data_to_data_v4() {
    let base_dir = tempdir().unwrap();
    let legacy_data_dir = base_dir.path().join("data");
    let v4_data_dir = base_dir.path().join("data_v4");

    // 1. Simulate v3 folder "data/documents"
    let legacy_col = legacy_data_dir.join("documents");
    fs::create_dir_all(&legacy_col).unwrap();

    let meta = CollectionMetadata {
        dimension: Some(4),
        metric: Some("euclidean".to_string()),
        quantization: "none".to_string(),
        sharded: false,
        encrypted: false,
        vector_count: 0,
        shards: None,
        schema: Some(CollectionSchema {
            components: vec![hyperspace_proto::hyperspace::VectorComponent {
                name: "default".to_string(),
                metric: "euclidean".to_string(),
                full_dimension: 4,
                weight: 1.0,
            }],
            cascade_pipeline: vec![],
            encrypted: Some(false),
        }),
    };
    meta.save(&legacy_col).unwrap();

    let element_size = 4 * 8;
    let store = VectorStore::new(&legacy_col, element_size);
    for i in 0..10 {
        let vec: Vec<f64> = vec![i as f64, 1.0, 2.0, 3.0];
        let mut bytes = Vec::new();
        for f in vec {
            bytes.extend_from_slice(&f.to_le_bytes());
        }
        store.append(&bytes).unwrap();
    }

    // 2. Run migration from `data` into `data_v4`
    let reports =
        MigrationEngine::run_startup_migration_with_legacy(&v4_data_dir, &legacy_data_dir)
            .await
            .unwrap();
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].collection_name, "documents");
    assert_eq!(reports[0].vector_count, 10);

    // 3. Verify destination in data_v4/documents
    let v4_col = v4_data_dir.join("documents");
    assert!(v4_col.exists());
    assert!(v4_col.join("meta.json").exists());
    assert!(v4_col.join(".migration_v4_complete.json").exists());

    // 4. Verify archive in data/legacy_v3_migrated/documents
    let archived = legacy_data_dir.join("legacy_v3_migrated").join("documents");
    assert!(archived.exists());

    // 5. Subsequent run should NOT re-migrate documents
    let reports2 =
        MigrationEngine::run_startup_migration_with_legacy(&v4_data_dir, &legacy_data_dir)
            .await
            .unwrap();
    assert!(reports2.is_empty());
}

#[tokio::test]
async fn test_migration_with_wal_log_hybrid() {
    let base_dir = tempdir().unwrap();
    let legacy_data_dir = base_dir.path().join("data");
    let v4_data_dir = base_dir.path().join("data_v4");

    let legacy_col = legacy_data_dir.join("hybrid_col");
    fs::create_dir_all(&legacy_col).unwrap();

    let meta = CollectionMetadata {
        dimension: Some(801),
        metric: Some("hybrid".to_string()),
        quantization: "medium_plus".to_string(),
        sharded: false,
        encrypted: false,
        vector_count: 0,
        shards: None,
        schema: Some(CollectionSchema {
            components: vec![hyperspace_proto::hyperspace::VectorComponent {
                name: "default".to_string(),
                metric: "hybrid".to_string(),
                full_dimension: 801,
                weight: 1.0,
            }],
            cascade_pipeline: vec![],
            encrypted: Some(false),
        }),
    };
    meta.save(&legacy_col).unwrap();

    // Write into WAL log
    let wal_path = legacy_col.join("wal.log");
    let mut wal =
        hyperspace_store::wal::Wal::new(&wal_path, hyperspace_store::wal::WalSyncMode::Strict)
            .unwrap();
    let mut test_vec = vec![0.1f64; 801];
    // Ensure lorentz time coordinate is hyperbolic
    test_vec[0] = 5.0;
    let mut metadata = HashMap::new();
    metadata.insert("title".to_string(), "governance rule".to_string());

    wal.append(1001, &test_vec, &metadata, 1).unwrap();
    wal.sync().unwrap();

    let reports =
        MigrationEngine::run_startup_migration_with_legacy(&v4_data_dir, &legacy_data_dir)
            .await
            .unwrap();
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].collection_name, "hybrid_col");
    assert_eq!(reports[0].vector_count, 1);

    // Verify that v4 shards have snapshots
    let shard0_snap = v4_data_dir
        .join("hybrid_col")
        .join("shard_0")
        .join("index.snap");
    assert!(shard0_snap.exists());

    // Second run must be idempotent
    let reports2 =
        MigrationEngine::run_startup_migration_with_legacy(&v4_data_dir, &legacy_data_dir)
            .await
            .unwrap();
    assert!(reports2.is_empty());
}

#[tokio::test]
async fn test_in_place_migration_same_volume() {
    let base_dir = tempdir().unwrap();
    // In container mounts (Docker/K8s), legacy data and v4 target are both in /app/data
    let shared_data_dir = base_dir.path().join("data");

    let col_dir = shared_data_dir.join("inplace_col");
    fs::create_dir_all(&col_dir).unwrap();

    let meta = CollectionMetadata {
        dimension: Some(128),
        metric: Some("cosine".to_string()),
        quantization: "none".to_string(),
        sharded: false,
        encrypted: false,
        vector_count: 0,
        shards: None,
        schema: None,
    };
    meta.save(&col_dir).unwrap();

    let wal_path = col_dir.join("wal.log");
    let mut wal =
        hyperspace_store::wal::Wal::new(&wal_path, hyperspace_store::wal::WalSyncMode::Strict)
            .unwrap();
    let test_vec = vec![0.5f64; 128];
    let mut metadata = HashMap::new();
    metadata.insert("tag".to_string(), "in_place_test".to_string());
    wal.append(1, &test_vec, &metadata, 1).unwrap();
    wal.sync().unwrap();

    // Run migration where v4_data_dir == legacy_v3_dir
    let reports =
        MigrationEngine::run_startup_migration_with_legacy(&shared_data_dir, &shared_data_dir)
            .await
            .unwrap();
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].collection_name, "inplace_col");
    assert_eq!(reports[0].vector_count, 1);

    // Verify v4 structure exists in inplace_col
    assert!(col_dir.join("shard_0").is_dir());
    assert!(col_dir.join(".migration_v4_complete.json").exists());

    // Verify archive directory exists in shared_data_dir/legacy_v3_migrated/inplace_col
    let archived = shared_data_dir
        .join("legacy_v3_migrated")
        .join("inplace_col");
    assert!(archived.exists());

    // Subsequent run should detect v4 shard_0 and .migration_v4_complete.json and do nothing
    let reports2 =
        MigrationEngine::run_startup_migration_with_legacy(&shared_data_dir, &shared_data_dir)
            .await
            .unwrap();
    assert!(reports2.is_empty());
}

#[tokio::test]
async fn test_issue_19_v3_to_v4_migration_does_not_resurrect_deleted_points_wal() {
    let base_dir = tempdir().unwrap();
    let legacy_data_dir = base_dir.path().join("data_v3");
    let v4_data_dir = base_dir.path().join("data_v4");

    let col_dir = legacy_data_dir.join("repro");
    fs::create_dir_all(&col_dir).unwrap();

    // 1. Setup metadata for 8-dim euclidean
    let meta = CollectionMetadata {
        dimension: Some(8),
        metric: Some("euclidean".to_string()),
        quantization: "none".to_string(),
        sharded: false,
        encrypted: false,
        vector_count: 0,
        shards: None,
        schema: None,
    };
    meta.save(&col_dir).unwrap();

    // 2. Setup WAL log with inserts for IDs 1, 2, 3 (simulating v3 insertion before delete)
    let wal_path = col_dir.join("wal.log");
    let mut wal =
        hyperspace_store::wal::Wal::new(&wal_path, hyperspace_store::wal::WalSyncMode::Strict)
            .unwrap();
    for i in 1..=3 {
        let vec = vec![i as f64; 8];
        let mut metadata = HashMap::new();
        metadata.insert("text".to_string(), format!("point {i}"));
        wal.append(i, &vec, &metadata, i as u64).unwrap();
    }
    wal.sync().unwrap();

    // 3. Setup state.json where point 2 was deleted and snapshot was saved
    // id_map only contains 1 and 3; reverse_id_map only contains 0->1, 2->3
    let state = serde_json::json!({
        "id_map": {
            "1": 0,
            "3": 2
        },
        "reverse_id_map": {
            "0": 1,
            "2": 3
        },
        "buckets": vec![0u64; 1024],
        "last_persisted_clock": 3
    });
    fs::write(
        col_dir.join("state.json"),
        serde_json::to_string(&state).unwrap(),
    )
    .unwrap();

    // 4. Run migration to v4
    let reports =
        MigrationEngine::run_startup_migration_with_legacy(&v4_data_dir, &legacy_data_dir)
            .await
            .unwrap();
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].collection_name, "repro");
    // MUST ONLY MIGRATE LIVE POINTS (1 and 3) -> vector_count must be 2, NOT 3!
    assert_eq!(
        reports[0].vector_count, 2,
        "Resurrection detected! Expected 2 live vectors, but got {}",
        reports[0].vector_count
    );

    // 5. Open migrated v4 collection and verify scroll and count
    let target_col_dir = v4_data_dir.join("repro");
    let (rep_tx, _) = tokio::sync::broadcast::channel(128);
    let col = crate::sharded_engine::ShardedCollection::<hyperspace_core::EuclideanMetric>::new(
        "repro".to_string(),
        "test_node".to_string(),
        target_col_dir,
        hyperspace_core::QuantizationMode::None,
        rep_tx,
        8,
        meta.get_schema(),
        None,
    )
    .await
    .unwrap();

    assert_eq!(
        col.count(),
        2,
        "Collection count must reflect 2 live points"
    );
    let points = col.scroll(100, 0, &[]);
    let returned_ids: Vec<u32> = points.into_iter().map(|(id, _, _)| id).collect();
    assert_eq!(returned_ids.len(), 2);
    assert!(returned_ids.contains(&1));
    assert!(returned_ids.contains(&3));
    assert!(
        !returned_ids.contains(&2),
        "Point 2 MUST NOT be present in scroll!"
    );

    let fetched = col.get_points(&[1, 2, 3]);
    let fetched_ids: Vec<u32> = fetched.into_iter().map(|(id, _, _)| id).collect();
    assert_eq!(fetched_ids.len(), 2);
    assert!(
        !fetched_ids.contains(&2),
        "Point 2 MUST NOT be returned by get_points!"
    );
}

#[tokio::test]
async fn test_issue_19_v3_to_v4_migration_does_not_resurrect_deleted_points_chunks() {
    let base_dir = tempdir().unwrap();
    let legacy_data_dir = base_dir.path().join("data_v3");
    let v4_data_dir = base_dir.path().join("data_v4");

    let col_dir = legacy_data_dir.join("repro_chunk");
    fs::create_dir_all(&col_dir).unwrap();

    let meta = CollectionMetadata {
        dimension: Some(8),
        metric: Some("euclidean".to_string()),
        quantization: "none".to_string(),
        sharded: false,
        encrypted: false,
        vector_count: 0,
        shards: None,
        schema: None,
    };
    meta.save(&col_dir).unwrap();

    // Write 3 raw 8-dim f64 vectors into chunk_0.hyp (each is 8 * 8 = 64 bytes)
    let chunk_file = col_dir.join("chunk_0.hyp");
    let mut chunk_bytes = Vec::new();
    for i in 1..=3 {
        for _ in 0..8 {
            chunk_bytes.extend_from_slice(&(i as f64).to_le_bytes());
        }
    }
    fs::write(&chunk_file, &chunk_bytes).unwrap();

    // state.json indicates point 2 (internal_id 1) was deleted
    let state = serde_json::json!({
        "id_map": {
            "1": 0,
            "3": 2
        },
        "reverse_id_map": {
            "0": 1,
            "2": 3
        },
        "buckets": vec![0u64; 1024],
        "last_persisted_clock": 3
    });
    fs::write(
        col_dir.join("state.json"),
        serde_json::to_string(&state).unwrap(),
    )
    .unwrap();

    // Run migration (no wal.log, Priority 2 Chunk path)
    let reports =
        MigrationEngine::run_startup_migration_with_legacy(&v4_data_dir, &legacy_data_dir)
            .await
            .unwrap();
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].collection_name, "repro_chunk");
    assert_eq!(
        reports[0].vector_count, 2,
        "Chunk migration resurrected deleted slot! Expected 2, got {}",
        reports[0].vector_count
    );

    let target_col_dir = v4_data_dir.join("repro_chunk");
    let (rep_tx, _) = tokio::sync::broadcast::channel(128);
    let col = crate::sharded_engine::ShardedCollection::<hyperspace_core::EuclideanMetric>::new(
        "repro_chunk".to_string(),
        "test_node".to_string(),
        target_col_dir,
        hyperspace_core::QuantizationMode::None,
        rep_tx,
        8,
        meta.get_schema(),
        None,
    )
    .await
    .unwrap();

    assert_eq!(col.count(), 2);
    let points = col.scroll(100, 0, &[]);
    let returned_ids: Vec<u32> = points.into_iter().map(|(id, _, _)| id).collect();
    assert_eq!(returned_ids.len(), 2);
    assert!(returned_ids.contains(&1));
    assert!(returned_ids.contains(&3));
    assert!(
        !returned_ids.contains(&2),
        "Point 2 MUST NOT be present in scroll!"
    );
}
