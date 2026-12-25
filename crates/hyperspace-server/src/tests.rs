use super::manager::CollectionManager;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::time::Duration;
use tokio::sync::broadcast;
use uuid::Uuid;

use hyperspace_core::Durability;

#[tokio::test]
async fn test_rebuild_and_queue() {
    // Setup temporary directory
    let uuid = Uuid::new_v4();
    let tmp_dir = env::temp_dir().join(format!("hyperspace_test_{uuid}"));
    fs::create_dir_all(&tmp_dir).unwrap();
    println!("Test dir: {tmp_dir:?}");

    let (tx, _rx) = broadcast::channel(100);
    let (etx, _) = broadcast::channel(100);
    let manager = CollectionManager::new(tmp_dir.clone(), tx, etx);

    // 1. Create Collection
    let col_name = "test_rebuild";
    let schema = hyperspace_proto::hyperspace::CollectionSchema {
        components: vec![hyperspace_proto::hyperspace::VectorComponent {
            name: "default".to_string(),
            metric: "l2".to_string(),
            full_dimension: 128,
            weight: 1.0,
        }],
        cascade_pipeline: vec![],
        encrypted: Some(false),
    };
    manager
        .create_collection_with_quantization(
            "default_admin",
            col_name,
            schema,
            Some("none".to_string()),
        )
        .await
        .expect("Create failed");

    if let Some(col) = manager.get("default_admin", col_name).await {
        assert_eq!(col.count(), 0);

        // 2. Insert Data & Check Queue
        println!("Inserting 100 vectors...");
        let vec = vec![0.1; 128];
        for i in 0..100 {
            col.insert(&vec, i as u32, HashMap::new(), 0, Durability::Default)
                .await
                .expect("Insert failed");
        }

        // Check queue size
        let q = col.queue_size();
        println!("Queue size after insert: {q}");

        // Wait for indexing to finish
        let start = std::time::Instant::now();
        loop {
            if col.queue_size() == 0 && col.write_buffer_size() == 0 {
                break;
            }
            assert!(
                start.elapsed() <= Duration::from_secs(10),
                "Indexing timeout. Queue: {}, Buffer: {}",
                col.queue_size(),
                col.write_buffer_size()
            );
            tokio::time::sleep(Duration::from_millis(50)).await;
        }

        println!("Indexing complete. Count: {}", col.count());
        assert_eq!(col.count(), 100);
    } else {
        panic!("Collection not found");
    }

    // 3. Rebuild Index
    println!("Triggering rebuild...");
    manager
        .rebuild_collection("default_admin", col_name)
        .await
        .expect("Rebuild failed");

    // After rebuild, verify data
    if let Some(col_new) = manager.get("default_admin", col_name).await {
        assert_eq!(col_new.count(), 100);
    } else {
        panic!("Collection not found after rebuild");
    }

    // Verify optimized file exists (either in collection root or shard directories)
    let folder_name = format!("default_admin_{col_name}");
    let col_path = tmp_dir.join(folder_name);
    let index_exists = [col_path.clone(), col_path.join("shard_0")]
        .iter()
        .flat_map(|d| std::fs::read_dir(d).unwrap().flatten())
        .any(|e| e.file_name() == "index.snap" || e.path().join("index.snap").exists());
    assert!(index_exists);

    println!("Rebuild successful. Cleaning up.");

    // 4. Cleanup
    let _ = fs::remove_dir_all(&tmp_dir);
}

#[tokio::test]
async fn test_vacuum() {
    let uuid = Uuid::new_v4();
    let tmp_dir = env::temp_dir().join(format!("hyperspace_test_vac_{uuid}"));
    fs::create_dir_all(&tmp_dir).unwrap();

    let (tx, _rx) = broadcast::channel(100);
    let (etx, _) = broadcast::channel(100);
    let manager = CollectionManager::new(tmp_dir.clone(), tx, etx);

    let schema = hyperspace_proto::hyperspace::CollectionSchema {
        components: vec![hyperspace_proto::hyperspace::VectorComponent {
            name: "default".to_string(),
            metric: "l2".to_string(),
            full_dimension: 64,
            weight: 1.0,
        }],
        cascade_pipeline: vec![],
        encrypted: Some(false),
    };
    manager
        .create_collection("default_admin", "vac_col", schema)
        .await
        .unwrap();

    let _ = fs::remove_dir_all(&tmp_dir);
}

/// Task 2.1: Delta Sync test — simulates Network Partition and recovery.
/// Two "nodes" (CollectionManager instances) insert different vectors,
/// then use the digest-based diff protocol to synchronize.
#[tokio::test]
async fn test_delta_sync() {
    // Setup two temporary directories (Node A, Node B)
    let uuid = Uuid::new_v4();
    let dir_a = env::temp_dir().join(format!("hyperspace_sync_a_{uuid}"));
    let dir_b = env::temp_dir().join(format!("hyperspace_sync_b_{uuid}"));
    fs::create_dir_all(&dir_a).unwrap();
    fs::create_dir_all(&dir_b).unwrap();

    // Use f64 storage (no quantization) to ensure lossless vector roundtrip.
    // With scalar quantization, f64→i8→f64 introduces precision loss that
    // causes hash mismatches between original insert and peek-reconstructed vectors.
    env::set_var("HS_QUANTIZATION_LEVEL", "none");
    env::set_var("HS_GOSSIP_ENABLED", "true");

    let (tx_a, _) = broadcast::channel(100);
    let (tx_b, _) = broadcast::channel(100);
    let (etx_a, _) = broadcast::channel(100);
    let (etx_b, _) = broadcast::channel(100);
    let manager_a = CollectionManager::new(dir_a.clone(), tx_a, etx_a);
    let manager_b = CollectionManager::new(dir_b.clone(), tx_b, etx_b);

    let col_name = "sync_col";
    let dim = 64;

    // Create the same collection on both nodes
    let schema_a = hyperspace_proto::hyperspace::CollectionSchema {
        components: vec![hyperspace_proto::hyperspace::VectorComponent {
            name: "default".to_string(),
            metric: "l2".to_string(),
            full_dimension: dim,
            weight: 1.0,
        }],
        cascade_pipeline: vec![],
        encrypted: Some(false),
    };
    let schema_b = schema_a.clone();
    manager_a
        .create_collection("default_admin", col_name, schema_a)
        .await
        .unwrap();
    manager_b
        .create_collection("default_admin", col_name, schema_b)
        .await
        .unwrap();

    let col_a = manager_a.get("default_admin", col_name).await.unwrap();
    let col_b = manager_b.get("default_admin", col_name).await.unwrap();

    // Phase 1: Both nodes insert shared vectors (ID 0..49)
    for i in 0u32..50 {
        let vec = vec![f64::from(i) * 0.01; dim as usize];
        col_a
            .insert(&vec, i, HashMap::new(), 0, Durability::Default)
            .await
            .unwrap();
        col_b
            .insert(&vec, i, HashMap::new(), 0, Durability::Default)
            .await
            .unwrap();
    }

    // Phase 2: NETWORK PARTITION — Node A gets IDs 50..74, Node B gets IDs 75..99
    for i in 50u32..75 {
        let vec = vec![f64::from(i) * 0.01; dim as usize];
        col_a
            .insert(&vec, i, HashMap::new(), 0, Durability::Default)
            .await
            .unwrap();
    }
    for i in 75u32..100 {
        let vec = vec![f64::from(i) * 0.01; dim as usize];
        col_b
            .insert(&vec, i, HashMap::new(), 0, Durability::Default)
            .await
            .unwrap();
    }

    // Wait for indexing to settle
    tokio::time::sleep(Duration::from_millis(200)).await;

    // Verify divergence
    assert_eq!(col_a.count(), 75, "Node A should have 75 vectors");
    assert_eq!(col_b.count(), 75, "Node B should have 75 vectors");
    assert_ne!(
        col_a.state_hash(),
        col_b.state_hash(),
        "State hashes should differ after partition"
    );

    // Phase 3: SYNC — Compare digests, find dirty buckets
    let buckets_a = col_a.buckets();
    let buckets_b = col_b.buckets();
    assert_eq!(buckets_a.len(), 256);
    assert_eq!(buckets_b.len(), 256);

    let mut dirty_a_to_b: Vec<u32> = Vec::new(); // Buckets A has but B doesn't
    let mut dirty_b_to_a: Vec<u32> = Vec::new(); // Buckets B has but A doesn't

    for i in 0..256 {
        if buckets_a[i] != buckets_b[i] {
            // Both directions differ — we need to pull from both
            dirty_a_to_b.push(i as u32);
            dirty_b_to_a.push(i as u32);
        }
    }

    println!("Dirty buckets: {} indices (out of 256)", dirty_a_to_b.len());
    assert!(!dirty_a_to_b.is_empty(), "There should be dirty buckets");
    // With 50 unique IDs spread across 256 buckets, we expect roughly 50 dirty buckets,
    // not all 256.
    assert!(
        dirty_a_to_b.len() < 256,
        "Not ALL buckets should be dirty (efficiency check)"
    );

    // Phase 4: Transfer vectors from dirty buckets
    // Build sets of IDs each node already has (to skip duplicates)
    let b_existing_ids: std::collections::HashSet<u32> = col_b
        .peek(col_b.count().max(1), 0)
        .into_iter()
        .map(|(id, _, _)| id)
        .collect();
    let a_existing_ids: std::collections::HashSet<u32> = col_a
        .peek(col_a.count().max(1), 0)
        .into_iter()
        .map(|(id, _, _)| id)
        .collect();

    // A → B: Pull vectors from A that B is missing
    let a_delta = col_a.peek_buckets(&dirty_a_to_b);
    let mut synced_to_b = 0u32;
    for (id, vec, meta) in &a_delta {
        if b_existing_ids.contains(id) {
            continue; // B already has this vector
        }
        if col_b
            .insert(vec, *id, meta.clone(), 0, Durability::Default)
            .await
            .is_ok()
        {
            synced_to_b += 1;
        }
    }

    // B → A: Pull vectors from B that A is missing
    let b_delta = col_b.peek_buckets(&dirty_b_to_a);
    let mut synced_to_a = 0u32;
    for (id, vec, meta) in &b_delta {
        if a_existing_ids.contains(id) {
            continue; // A already has this vector
        }
        if col_a
            .insert(vec, *id, meta.clone(), 0, Durability::Default)
            .await
            .is_ok()
        {
            synced_to_a += 1;
        }
    }

    println!("Synced A→B: {synced_to_b}, B→A: {synced_to_a}");

    // Phase 5: Verify convergence
    assert_eq!(
        col_a.count(),
        100,
        "Node A should have 100 vectors after sync"
    );
    assert_eq!(
        col_b.count(),
        100,
        "Node B should have 100 vectors after sync"
    );
    assert_eq!(
        col_a.state_hash(),
        col_b.state_hash(),
        "State hashes should match after sync"
    );
    assert_eq!(
        col_a.buckets(),
        col_b.buckets(),
        "All bucket hashes should match after sync"
    );

    println!("✅ Delta Sync test passed: both nodes converged.");

    // Cleanup
    let _ = fs::remove_dir_all(&dir_a);
    let _ = fs::remove_dir_all(&dir_b);
}

#[tokio::test]
async fn test_opq_collection_lifecycle_and_search() {
    let uuid = Uuid::new_v4();
    let tmp_dir = env::temp_dir().join(format!("hyperspace_opq_test_{uuid}"));
    fs::create_dir_all(&tmp_dir).unwrap();

    let (tx, _rx) = broadcast::channel(100);
    let (etx, _) = broadcast::channel(100);
    let manager = CollectionManager::new(tmp_dir.clone(), tx, etx);

    let col_name = "test_opq_col";
    let dim = 128;
    let schema = hyperspace_proto::hyperspace::CollectionSchema {
        components: vec![hyperspace_proto::hyperspace::VectorComponent {
            name: "default".to_string(),
            metric: "l2".to_string(),
            full_dimension: dim,
            weight: 1.0,
        }],
        cascade_pipeline: vec![],
        encrypted: Some(false),
    };

    manager
        .create_collection_with_quantization(
            "default_admin",
            col_name,
            schema,
            Some("opq".to_string()),
        )
        .await
        .expect("Create OPQ collection failed");

    let col = manager
        .get("default_admin", col_name)
        .await
        .expect("Collection must be retrieved");

    assert_eq!(
        col.quantization_mode(),
        hyperspace_core::QuantizationMode::OPQ
    );

    // Insert 50 vectors
    for i in 0..50u32 {
        let mut v = vec![0.0f64; dim as usize];
        v[0] = f64::from(i) * 0.1;
        v[1] = 1.0;
        let mut meta = HashMap::new();
        meta.insert("idx".to_string(), i.to_string());
        col.insert(&v, i, meta, (i + 1) as u64, Durability::Default)
            .await
            .expect("Insert failed");
    }

    // Wait for indexing to complete
    let start = std::time::Instant::now();
    loop {
        if col.queue_size() == 0 && col.write_buffer_size() == 0 {
            break;
        }
        assert!(start.elapsed() <= Duration::from_secs(10));
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    assert_eq!(col.count(), 50);

    // Search
    let mut query = vec![0.0f64; dim as usize];
    query[0] = 1.0; // closest to i=10 (10 * 0.1 = 1.0)
    query[1] = 1.0;
    let params = hyperspace_core::SearchParams {
        top_k: 5,
        ef_search: 32,
        ..Default::default()
    };
    let res = col
        .search(&query, &HashMap::new(), &[], &params)
        .await
        .expect("Search must succeed");

    assert!(!res.is_empty());
    let found_ids: Vec<u32> = res.iter().map(|r| r.0).collect();
    assert!(
        found_ids.contains(&10),
        "Search should locate vector 10 as nearest neighbor, got: {found_ids:?}"
    );

    // Drop original manager and re-open from disk
    drop(col);
    drop(manager);

    let (tx2, _rx2) = broadcast::channel(100);
    let (etx2, _) = broadcast::channel(100);
    let manager2 = CollectionManager::new(tmp_dir.clone(), tx2, etx2);

    let reloaded_col = manager2
        .get("default_admin", col_name)
        .await
        .expect("Collection must reload from disk");

    assert_eq!(
        reloaded_col.quantization_mode(),
        hyperspace_core::QuantizationMode::OPQ
    );
    assert_eq!(reloaded_col.count(), 50);

    // Wait for indexing of replayed WAL entries to complete
    let start = std::time::Instant::now();
    loop {
        if reloaded_col.queue_size() == 0 && reloaded_col.write_buffer_size() == 0 {
            break;
        }
        assert!(start.elapsed() <= Duration::from_secs(10));
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    let res_reloaded = reloaded_col
        .search(&query, &HashMap::new(), &[], &params)
        .await
        .expect("Search on reloaded collection must succeed");

    assert!(!res_reloaded.is_empty());
    let reloaded_ids: Vec<u32> = res_reloaded.iter().map(|r| r.0).collect();
    assert!(
        reloaded_ids.contains(&10),
        "Reloaded search should locate vector 10, got: {reloaded_ids:?}"
    );

    // Cleanup
    let _ = fs::remove_dir_all(&tmp_dir);
}

#[tokio::test]
async fn test_pq_collection_lifecycle_and_search() {
    let uuid = Uuid::new_v4();
    let tmp_dir = env::temp_dir().join(format!("hyperspace_pq_test_{uuid}"));
    fs::create_dir_all(&tmp_dir).unwrap();

    let (tx, _rx) = broadcast::channel(100);
    let (etx, _) = broadcast::channel(100);
    let manager = CollectionManager::new(tmp_dir.clone(), tx, etx);

    let col_name = "test_pq_col";
    let dim = 128;
    let schema = hyperspace_proto::hyperspace::CollectionSchema {
        components: vec![hyperspace_proto::hyperspace::VectorComponent {
            name: "default".to_string(),
            metric: "l2".to_string(),
            full_dimension: dim,
            weight: 1.0,
        }],
        cascade_pipeline: vec![],
        encrypted: Some(false),
    };

    manager
        .create_collection_with_quantization(
            "default_admin",
            col_name,
            schema,
            Some("pq".to_string()),
        )
        .await
        .expect("Create PQ collection failed");

    let col = manager
        .get("default_admin", col_name)
        .await
        .expect("Collection must be retrieved");

    assert_eq!(
        col.quantization_mode(),
        hyperspace_core::QuantizationMode::ProductQuantization
    );

    // Insert 50 vectors
    for i in 0..50u32 {
        let mut v = vec![0.0f64; dim as usize];
        v[0] = f64::from(i) * 0.05;
        v[1] = 0.5;
        let mut meta = HashMap::new();
        meta.insert("idx".to_string(), i.to_string());
        col.insert(&v, i, meta, (i + 1) as u64, Durability::Default)
            .await
            .expect("Insert failed");
    }

    // Wait for indexing to complete
    let start = std::time::Instant::now();
    loop {
        if col.queue_size() == 0 && col.write_buffer_size() == 0 {
            break;
        }
        assert!(start.elapsed() <= Duration::from_secs(10));
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    assert_eq!(col.count(), 50);

    // Search
    let mut query = vec![0.0f64; dim as usize];
    query[0] = 0.05 * 5.0; // closest to i=5
    query[1] = 0.5;
    let params = hyperspace_core::SearchParams {
        top_k: 5,
        ef_search: 32,
        ..Default::default()
    };
    let res = col
        .search(&query, &HashMap::new(), &[], &params)
        .await
        .expect("Search must succeed");

    assert!(!res.is_empty());
    let found_ids: Vec<u32> = res.iter().map(|r| r.0).collect();
    assert!(
        found_ids.contains(&5),
        "Search should locate vector 5 as nearest neighbor, got: {found_ids:?}"
    );

    // Drop original manager and re-open from disk to test persistence
    drop(col);
    drop(manager);

    let (tx2, _rx2) = broadcast::channel(100);
    let (etx2, _) = broadcast::channel(100);
    let manager2 = CollectionManager::new(tmp_dir.clone(), tx2, etx2);

    let reloaded_col = manager2
        .get("default_admin", col_name)
        .await
        .expect("PQ collection must reload from disk");

    assert_eq!(
        reloaded_col.quantization_mode(),
        hyperspace_core::QuantizationMode::ProductQuantization
    );
    assert_eq!(reloaded_col.count(), 50);

    // Wait for indexing of replayed WAL entries to complete
    let start = std::time::Instant::now();
    loop {
        if reloaded_col.queue_size() == 0 && reloaded_col.write_buffer_size() == 0 {
            break;
        }
        assert!(start.elapsed() <= Duration::from_secs(10));
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    let res_reloaded = reloaded_col
        .search(&query, &HashMap::new(), &[], &params)
        .await
        .expect("Search on reloaded PQ collection must succeed");

    assert!(!res_reloaded.is_empty());
    let reloaded_ids: Vec<u32> = res_reloaded.iter().map(|r| r.0).collect();
    assert!(
        reloaded_ids.contains(&5),
        "Reloaded PQ search should locate vector 5, got: {reloaded_ids:?}"
    );

    // Cleanup
    let _ = fs::remove_dir_all(&tmp_dir);
}

#[tokio::test]
async fn test_tenant_isolation_list_and_access() {
    let uuid = Uuid::new_v4();
    let tmp_dir = env::temp_dir().join(format!("hyperspace_test_tenant_{uuid}"));
    fs::create_dir_all(&tmp_dir).unwrap();

    let (tx, _rx) = broadcast::channel(100);
    let (etx, _) = broadcast::channel(100);
    let manager = CollectionManager::new(tmp_dir.clone(), tx, etx);

    let make_schema = || hyperspace_proto::hyperspace::CollectionSchema {
        components: vec![hyperspace_proto::hyperspace::VectorComponent {
            name: "default".to_string(),
            metric: "cosine".to_string(),
            full_dimension: 32,
            weight: 1.0,
        }],
        cascade_pipeline: vec![],
        encrypted: Some(false),
    };

    // 1. default_admin creates playbooks
    manager
        .create_collection("default_admin", "soc_playbooks", make_schema())
        .await
        .expect("Admin collection failed");
    manager
        .create_collection("default_admin", "fintech_playbook", make_schema())
        .await
        .expect("Admin collection failed");

    // 2. Tenant A creates private collections
    let tenant_a = "0x4E41e9f528aCfcDAD396B89438E2083Cefc0E3a4";
    manager
        .create_collection(tenant_a, "my_portfolio", make_schema())
        .await
        .expect("Tenant A collection failed");

    // 3. Tenant B creates private collections
    let tenant_b = "0x9876543210fedcba";
    manager
        .create_collection(tenant_b, "confidential_data", make_schema())
        .await
        .expect("Tenant B collection failed");

    // 4. Verify list isolation
    let list_a = manager.list(tenant_a);
    assert_eq!(list_a, vec!["my_portfolio".to_string()]);

    let list_b = manager.list(tenant_b);
    assert_eq!(list_b, vec!["confidential_data".to_string()]);

    let list_admin = manager.list("default_admin");
    assert_eq!(
        list_admin,
        vec!["fintech_playbook".to_string(), "soc_playbooks".to_string()]
    );

    // 5. Verify direct cross-tenant get returns None
    assert!(manager.get(tenant_a, "soc_playbooks").await.is_none());
    assert!(manager.get(tenant_a, "confidential_data").await.is_none());
    assert!(manager.get(tenant_b, "my_portfolio").await.is_none());

    // Cleanup
    let _ = fs::remove_dir_all(&tmp_dir);
}

#[tokio::test]
async fn test_large_uint32_vector_ids_no_oom() {
    let uuid = Uuid::new_v4();
    let tmp_dir = env::temp_dir().join(format!("hyperspace_test_{uuid}"));
    fs::create_dir_all(&tmp_dir).unwrap();

    let (tx, _rx) = broadcast::channel(100);
    let (etx, _) = broadcast::channel(100);
    let manager = CollectionManager::new(tmp_dir.clone(), tx, etx);

    let col_name = "test_large_ids";
    let schema = hyperspace_proto::hyperspace::CollectionSchema {
        components: vec![hyperspace_proto::hyperspace::VectorComponent {
            name: "default".to_string(),
            metric: "cosine".to_string(),
            full_dimension: 16,
            weight: 1.0,
        }],
        cascade_pipeline: vec![],
        encrypted: Some(false),
    };
    manager
        .create_collection("default_admin", col_name, schema)
        .await
        .expect("Create collection failed");

    let col = manager
        .get("default_admin", col_name)
        .await
        .expect("Collection not found");

    // Insert large IDs near u32 boundaries and the specific reproducer ID 3_904_440_873
    let test_ids: Vec<u32> = vec![
        3_904_440_873,
        u32::MAX - 1,
        2_147_483_648, // 2^31, would be negative in signed i32
        4_000_000_000,
        42,
    ];

    let vec = vec![0.25; 16];
    for &id in &test_ids {
        col.insert(&vec, id, HashMap::new(), 0, Durability::Default)
            .await
            .expect("Insert with large uint32 id must succeed without OOM");
    }

    assert_eq!(col.count(), test_ids.len());

    // Search query
    let search_params = hyperspace_core::SearchParams {
        top_k: 5,
        ef_search: 32,
        ..Default::default()
    };
    let results = col
        .search(&vec, &HashMap::new(), &[], &search_params)
        .await
        .expect("Search must succeed");

    assert!(!results.is_empty());
    let returned_ids: Vec<u32> = results.iter().map(|(id, _, _, _)| *id).collect();
    assert!(
        returned_ids.contains(&3_904_440_873),
        "Must find vector with ID 3_904_440_873"
    );

    // Verify deletion works cleanly
    for &id in &test_ids {
        col.delete(id).await.expect("Delete must succeed");
    }

    // Cleanup
    let _ = fs::remove_dir_all(&tmp_dir);
}

#[tokio::test]
async fn test_superkmeans_hierarchical_memory_clustering_efficiency() {
    let uuid = Uuid::new_v4();
    let tmp_dir = env::temp_dir().join(format!("hyperspace_cluster_test_{uuid}"));
    fs::create_dir_all(&tmp_dir).unwrap();

    let (tx, _rx) = broadcast::channel(100);
    let (etx, _) = broadcast::channel(100);
    let manager = CollectionManager::new(tmp_dir.clone(), tx, etx);

    let col_name = "agent_memory_clustering";
    let dim = 128;
    let schema = hyperspace_proto::hyperspace::CollectionSchema {
        components: vec![hyperspace_proto::hyperspace::VectorComponent {
            name: "default".to_string(),
            metric: "l2".to_string(),
            full_dimension: dim as u32,
            weight: 1.0,
        }],
        cascade_pipeline: vec![],
        encrypted: Some(false),
    };
    manager
        .create_collection_with_quantization(
            "default_admin",
            col_name,
            schema,
            Some("none".to_string()),
        )
        .await
        .expect("Create failed");

    let col = manager
        .get("default_admin", col_name)
        .await
        .expect("Collection exists");

    // Generate 200 vectors in 4 distinct clusters: 50 each
    let centers = [-2.0f64, -1.0f64, 1.0f64, 2.0f64];
    let mut id_counter = 1u32;
    for &center in &centers {
        for _ in 0..50 {
            let mut v = vec![center; dim];
            v[0] += (id_counter as f64 % 5.0) * 0.01;
            col.insert(&v, id_counter, HashMap::new(), 0, Durability::Default)
                .await
                .expect("Insert failed");
            id_counter += 1;
        }
    }

    // Wait for indexing queue to clear
    let start_wait = std::time::Instant::now();
    while col.queue_size() > 0 || col.write_buffer_size() > 0 {
        if start_wait.elapsed() > Duration::from_secs(5) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    // Measure SuperKMeans hierarchical clustering efficiency
    let cluster_start = std::time::Instant::now();
    let clusters = col
        .graph_clusters(0, 5, 8, 500)
        .expect("Clustering must succeed");
    let cluster_elapsed = cluster_start.elapsed();
    println!(
        "⏱️ SuperKMeans Hierarchical Clustering Time: {:?} (found {} clusters)",
        cluster_elapsed,
        clusters.len()
    );

    assert!(!clusters.is_empty(), "Must discover semantic clusters");
    for cluster in &clusters {
        assert!(
            cluster.len() >= 5,
            "Every cluster must meet min_cluster_size"
        );
    }
    assert!(
        cluster_elapsed.as_millis() < 3000,
        "Hierarchical clustering must be faster than 3000ms"
    );

    let _ = fs::remove_dir_all(&tmp_dir);
}

#[tokio::test]
async fn test_superkmeans_semantic_compactor_and_meta_router() {
    let uuid = Uuid::new_v4();
    let tmp_dir = env::temp_dir().join(format!("hyperspace_compact_test_{uuid}"));
    fs::create_dir_all(&tmp_dir).unwrap();

    let (tx, _rx) = broadcast::channel(100);
    let (etx, _) = broadcast::channel(100);
    let manager = CollectionManager::new(tmp_dir.clone(), tx, etx);

    let col_name = "compaction_collection";
    let dim = 128;
    let schema = hyperspace_proto::hyperspace::CollectionSchema {
        components: vec![hyperspace_proto::hyperspace::VectorComponent {
            name: "default".to_string(),
            metric: "l2".to_string(),
            full_dimension: dim as u32,
            weight: 1.0,
        }],
        cascade_pipeline: vec![],
        encrypted: Some(false),
    };
    manager
        .create_collection_with_quantization(
            "default_admin",
            col_name,
            schema,
            Some("none".to_string()),
        )
        .await
        .expect("Create failed");

    let col = manager
        .get("default_admin", col_name)
        .await
        .expect("Collection exists");

    // Insert 200 vectors so that each of the 8 shards receives >= 16 vectors
    for i in 1..=200 {
        let center = if i <= 70 {
            1.0
        } else if i <= 140 {
            5.0
        } else {
            10.0
        };
        let mut v = vec![center; dim];
        v[1] += (i as f64) * 0.001;
        col.insert(&v, i as u32, HashMap::new(), 0, Durability::Default)
            .await
            .expect("Insert failed");
    }

    // Wait for indexing
    let start_wait = std::time::Instant::now();
    while col.queue_size() > 0 || col.write_buffer_size() > 0 {
        if start_wait.elapsed() > Duration::from_secs(5) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    // Trigger semantic compaction into 3 Voronoi chunks
    let comp_start = std::time::Instant::now();
    let comp_res = col
        .compact_semantic_chunks(3)
        .await
        .expect("Semantic compaction must succeed");
    let comp_elapsed = comp_start.elapsed();
    println!(
        "⏱️ Semantic Compaction Result: {} in {:?}",
        comp_res, comp_elapsed
    );

    assert!(
        comp_res.contains("Semantic compaction completed"),
        "Report must confirm completion"
    );
    assert!(
        comp_res.contains("Voronoi chunks"),
        "Report must confirm Voronoi partitions"
    );

    let _ = fs::remove_dir_all(&tmp_dir);
}

/// Serializes tests that set or depend on `HS_SHARDS` (process-wide environment).
static SHARD_ENV_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[tokio::test]
async fn test_billion_scale_64bit_id_addressing_and_routing() {
    let _env = SHARD_ENV_LOCK.lock().await;
    std::env::set_var("HS_SHARDS", "8");
    let uuid = Uuid::new_v4();
    let tmp_dir = env::temp_dir().join(format!("hyperspace_64bit_test_{uuid}"));
    fs::create_dir_all(&tmp_dir).unwrap();

    let (tx, _rx) = broadcast::channel(100);
    let (etx, _) = broadcast::channel(100);
    let manager = CollectionManager::new(tmp_dir.clone(), tx, etx);

    let col_name = "billion_scale_collection";
    let dim = 32;
    let schema = hyperspace_proto::hyperspace::CollectionSchema {
        components: vec![hyperspace_proto::hyperspace::VectorComponent {
            name: "default".to_string(),
            metric: "l2".to_string(),
            full_dimension: dim as u32,
            weight: 1.0,
        }],
        cascade_pipeline: vec![],
        encrypted: Some(false),
    };
    manager
        .create_collection_with_quantization(
            "default_admin",
            col_name,
            schema,
            Some("none".to_string()),
        )
        .await
        .expect("Create failed");

    let col = manager
        .get("default_admin", col_name)
        .await
        .expect("Collection exists");

    // IDs exceeding 32-bit limit (4,294,967,295):
    let id_5b = 5_000_000_000u64;
    let id_12b = 12_345_678_901u64;
    let id_21b = 21_200_000_000u64;

    let mut meta_5b = HashMap::new();
    meta_5b.insert("scale".to_string(), "5B".to_string());
    let mut meta_12b = HashMap::new();
    meta_12b.insert("scale".to_string(), "12.3B".to_string());
    let mut meta_21b = HashMap::new();
    meta_21b.insert("scale".to_string(), "21.2B".to_string());

    let vec_5b = vec![1.0; dim];
    let vec_12b = vec![5.0; dim];
    let vec_21b = vec![10.0; dim];

    // 1. Insert 64-bit points
    col.insert_u64(&vec_5b, id_5b, meta_5b.clone(), 0, Durability::Default)
        .await
        .expect("Insert 5B must succeed");
    col.insert_u64(&vec_12b, id_12b, meta_12b.clone(), 0, Durability::Default)
        .await
        .expect("Insert 12.3B must succeed");
    col.insert_u64(&vec_21b, id_21b, meta_21b.clone(), 0, Durability::Default)
        .await
        .expect("Insert 21.2B must succeed");

    // 2. Test get_points_u64 retrieval
    let start = std::time::Instant::now();
    loop {
        if col.queue_size() == 0 && col.write_buffer_size() == 0 {
            break;
        }
        if start.elapsed() > Duration::from_secs(10) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    let points = col.get_points_u64(&[id_5b, id_12b, id_21b]);
    assert_eq!(
        points.len(),
        3,
        "All 3 billion-scale points must be retrievable"
    );

    let p_5b = points.iter().find(|p| p.0 == id_5b).expect("5B found");
    assert_eq!(p_5b.2.get("scale").map(|s| s.as_str()), Some("5B"));
    assert_eq!(p_5b.1, vec_5b);

    let p_21b = points.iter().find(|p| p.0 == id_21b).expect("21.2B found");
    assert_eq!(p_21b.2.get("scale").map(|s| s.as_str()), Some("21.2B"));
    assert_eq!(p_21b.1, vec_21b);

    // 3. Test search_u64 with 64-bit top-K results
    let search_params = hyperspace_core::SearchParams {
        top_k: 2,
        ef_search: 32,
        ..Default::default()
    };
    let query_near_21b = vec![9.99; dim];
    let search_results = col
        .search_u64(&query_near_21b, &HashMap::new(), &[], &search_params)
        .await
        .expect("Search must succeed");

    assert!(
        !search_results.is_empty(),
        "Search results must not be empty"
    );
    assert_eq!(
        search_results[0].0, id_21b,
        "Top search candidate must correctly return 64-bit ID 21,200,000,000"
    );

    // 4. Test delete_u64
    col.delete_u64(id_12b)
        .await
        .expect("Delete 12.3B point must succeed");
    let after_delete = col.get_points_u64(&[id_12b]);
    assert!(
        after_delete.is_empty(),
        "Deleted 64-bit point must not be returned"
    );

    // Other points remain intact
    let remaining = col.get_points_u64(&[id_5b, id_21b]);
    assert_eq!(remaining.len(), 2, "Remaining 64-bit points must persist");

    // 5. Test batch insert with 64-bit IDs
    let batch = vec![
        (vec![2.0; dim], 21_200_000_001u64, HashMap::new()),
        (vec![2.1; dim], 21_200_000_002u64, HashMap::new()),
    ];
    col.insert_batch_u64(batch, 0, Durability::Default)
        .await
        .expect("Batch insert 64-bit must succeed");

    let start = std::time::Instant::now();
    loop {
        if col.queue_size() == 0 && col.write_buffer_size() == 0 {
            break;
        }
        if start.elapsed() > Duration::from_secs(10) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    let batch_retrieved = col.get_points_u64(&[21_200_000_001u64, 21_200_000_002u64]);
    assert_eq!(
        batch_retrieved.len(),
        2,
        "Batch 64-bit points must be retrieved"
    );

    std::env::remove_var("HS_SHARDS");
    let _ = fs::remove_dir_all(&tmp_dir);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_v4_2_0_plugins_and_multi_metric_engine() {
    let tmp_dir = std::env::temp_dir().join(format!(
        "hs_test_v4_2_0_pdk_{}_{}",
        std::process::id(),
        rand::random::<u64>()
    ));
    let _ = fs::remove_dir_all(&tmp_dir);
    fs::create_dir_all(&tmp_dir).unwrap();

    let (rep_tx, _) = broadcast::channel(64);
    let (evt_tx, _) = broadcast::channel(64);
    let manager = CollectionManager::new(tmp_dir.clone(), rep_tx, evt_tx);

    // 1. Verify standard built-in (embed, shield) plugins are registered.
    let manifests = manager.plugins.list_manifests();
    assert!(
        manifests.len() >= 2,
        "Expected at least 2 plugins, got {}",
        manifests.len()
    );
    assert!(manifests.iter().any(|m| m.name == "embed"));
    assert!(manifests.iter().any(|m| m.name == "shield"));

    let simple_schema = |dim: u32, metric: &str| hyperspace_proto::hyperspace::CollectionSchema {
        components: vec![hyperspace_proto::hyperspace::VectorComponent {
            name: "default".to_string(),
            metric: metric.to_string(),
            full_dimension: dim,
            weight: 1.0,
        }],
        cascade_pipeline: vec![],
        encrypted: Some(false),
    };

    // 2. Test hs-embed end-to-end on a collection
    manager
        .create_collection("test_user", "docs", simple_schema(64, "cosine"))
        .await
        .expect("create docs collection");

    let embed_res = manager
        .call_extension(
            "test_user",
            Some("docs"),
            "embed",
            "ingest_text",
            serde_json::json!({
                "text": "# HyperspaceDB v4.2.0\nZero-Python in-engine embedding.\n\n## Architecture\nDeterministic manifold projection and KAG linking.",
                "start_id": 100,
                "max_chars": 80,
                "link_sequential": true
            }),
        )
        .await
        .expect("hs-embed ingest_text must succeed");
    let chunks_inserted = embed_res["chunks_inserted"].as_u64().unwrap_or(0);
    assert!(chunks_inserted >= 2, "Expected at least 2 markdown chunks");

    let docs_col = manager.get("test_user", "docs").await.unwrap();
    assert_eq!(docs_col.count() as u64, chunks_inserted);

    // 3. Prepare collection for hs-shield test
    manager
        .create_collection("test_user", "code_kag", simple_schema(64, "l2"))
        .await
        .expect("create code_kag collection");

    // 4. Test hs-shield configure + isometric vector rotation
    let _ = manager
        .call_extension(
            "test_user",
            Some("code_kag"),
            "shield",
            "configure",
            serde_json::json!({
                "collection": "code_kag",
                "secret_key": "enterprise-ciso-key-2026"
            }),
        )
        .await
        .expect("hs-shield configure must succeed");

    // 5. Verify multi-metric collections instantiate and search cleanly across new metrics
    for metric in ["dot", "l1", "linf", "angular", "jaccard", "hamming"] {
        let cname = format!("col_{metric}");
        manager
            .create_collection("test_user", &cname, simple_schema(16, metric))
            .await
            .unwrap_or_else(|e| panic!("Failed to create collection for metric {metric}: {e}"));
        let c = manager.get("test_user", &cname).await.unwrap();
        c.insert(&[0.5; 16], 1, HashMap::new(), 1, Durability::Default)
            .await
            .unwrap();
        c.insert(&[0.25; 16], 2, HashMap::new(), 2, Durability::Default)
            .await
            .unwrap();
        let hits = c
            .search(
                &[0.5; 16],
                &HashMap::new(),
                &[],
                &hyperspace_core::SearchParams {
                    top_k: 2,
                    ef_search: 16,
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert!(
            !hits.is_empty(),
            "Metric {metric} search must return results"
        );
    }

    // 6. Test HspPackage packing and unpacking (Air-Gap .hsp upload flow)
    let hsp_out = tmp_dir.join("test_airgap_package.hsp");
    let test_plugin_toml = tmp_dir.join("plugin.toml");
    fs::write(
        &test_plugin_toml,
        r#"
[plugin]
name = "airgap_demo"
version = "0.1.0"
abi_version = 40300
author = "Hyperspace Authors"
description = "Hermetic air-gap test plugin"
category = "utility"
"#,
    )
    .unwrap();
    let ext = match std::env::consts::OS {
        "macos" => "dylib",
        "windows" => "dll",
        _ => "so",
    };
    let test_lib_file = tmp_dir.join(format!("libairgap_demo.{ext}"));
    fs::write(&test_lib_file, b"\x7fELFfakebinarypayloadforunittesting").unwrap();

    let packed_res = hyperspace_pdk::package::HspPackage::pack(
        &test_plugin_toml,
        &test_lib_file,
        None,
        None,
        None,
        &hsp_out,
    );
    assert!(packed_res.is_ok(), "HspPackage::pack must succeed");
    assert!(hsp_out.exists(), "Created .hsp archive must exist");

    let hsp_bytes = fs::read(&hsp_out).unwrap();
    let target_dir = tmp_dir.join("airgap_installed");
    let unpack_res = hyperspace_pdk::package::HspPackage::unpack(&hsp_bytes, &target_dir, &[]);
    assert!(unpack_res.is_ok(), "Air-Gap .hsp unpacking must succeed");
    let res = unpack_res.unwrap();
    assert_eq!(res.name, "airgap_demo");
    assert!(res.library_path.exists());

    let _ = fs::remove_dir_all(&tmp_dir);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_issue_20_update_payload_persistence_across_restarts() {
    let tmp_dir = std::env::temp_dir().join(format!(
        "hs_test_issue_20_{}_{}",
        std::process::id(),
        rand::random::<u64>()
    ));
    let _ = fs::remove_dir_all(&tmp_dir);
    fs::create_dir_all(&tmp_dir).unwrap();

    let (rep_tx, _) = broadcast::channel(64);
    let (evt_tx, _) = broadcast::channel(64);

    let user = "issue20_user";
    let col_name = "test_col";

    let schema_fn = |dim: u32, metric: &str| hyperspace_proto::hyperspace::CollectionSchema {
        components: vec![hyperspace_proto::hyperspace::VectorComponent {
            name: "default".to_string(),
            metric: metric.to_string(),
            full_dimension: dim,
            weight: 1.0,
        }],
        cascade_pipeline: vec![],
        encrypted: Some(false),
    };

    // --- Phase 1: Create collection, insert initial points, update payload, snapshot, update again ---
    {
        let manager = CollectionManager::new(tmp_dir.clone(), rep_tx.clone(), evt_tx.clone());
        manager
            .create_collection(user, col_name, schema_fn(8, "euclidean"))
            .await
            .expect("Create collection should succeed");

        let col = manager
            .get(user, col_name)
            .await
            .expect("Collection must exist");

        // 1. Insert point 1 with initial metadata
        let mut meta1 = HashMap::new();
        meta1.insert("status".to_string(), "initial".to_string());
        meta1.insert("tag".to_string(), "v1".to_string());
        col.insert(&[0.1; 8], 1, meta1, 1, Durability::Strict)
            .await
            .expect("Insert 1 must succeed");

        // 2. Update payload before snapshot
        let mut patch1 = HashMap::new();
        patch1.insert("status".to_string(), "updated".to_string());
        patch1.insert("color".to_string(), "blue".to_string());
        col.update_payload(1, patch1)
            .await
            .expect("update_payload 1 must succeed");

        let m = col.metadata_by_id(1);
        assert_eq!(m.get("status"), Some(&"updated".to_string()));
        assert_eq!(m.get("tag"), Some(&"v1".to_string()));
        assert_eq!(m.get("color"), Some(&"blue".to_string()));

        // 3. Wait for async indexing to finish and trigger snapshot
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
        col.create_snapshot().await.expect("Snapshot must succeed");

        // 4. Update payload AFTER snapshot (only in WAL now)
        let mut patch2 = HashMap::new();
        patch2.insert("status".to_string(), "post_snapshot".to_string());
        patch2.insert("version".to_string(), "2".to_string());
        col.update_payload(1, patch2)
            .await
            .expect("update_payload 2 must succeed");

        let m_after = col.metadata_by_id(1);
        assert_eq!(m_after.get("status"), Some(&"post_snapshot".to_string()));
        assert_eq!(m_after.get("version"), Some(&"2".to_string()));
    }

    // --- Phase 2: Restart (simulate restart by creating new CollectionManager pointing to same disk) ---
    {
        let manager2 = CollectionManager::new(tmp_dir.clone(), rep_tx, evt_tx);
        let col2 = manager2
            .get(user, col_name)
            .await
            .expect("Collection must reload on restart");

        let reloaded_meta = col2.metadata_by_id(1);
        assert_eq!(
            reloaded_meta.get("status"),
            Some(&"post_snapshot".to_string()),
            "Metadata updated with update_payload must survive restart!"
        );
        assert_eq!(
            reloaded_meta.get("tag"),
            Some(&"v1".to_string()),
            "Original unchanged fields must be preserved"
        );
        assert_eq!(
            reloaded_meta.get("color"),
            Some(&"blue".to_string()),
            "Pre-snapshot patched fields must be preserved"
        );
        assert_eq!(
            reloaded_meta.get("version"),
            Some(&"2".to_string()),
            "Post-snapshot WAL-replayed patched fields must be preserved"
        );

        // Verify filter search uses updated inverted index
        let mut filter_new = HashMap::new();
        filter_new.insert("status".to_string(), "post_snapshot".to_string());
        let hits = col2
            .search(
                &[0.1; 8],
                &filter_new,
                &[],
                &hyperspace_core::SearchParams {
                    top_k: 5,
                    ..Default::default()
                },
            )
            .await
            .expect("Search with updated filter must succeed");
        assert_eq!(
            hits.len(),
            1,
            "Should find point by updated metadata filter"
        );
        assert_eq!(hits[0].0, 1);

        let mut filter_old = HashMap::new();
        filter_old.insert("status".to_string(), "initial".to_string());
        let old_hits = col2
            .search(
                &[0.1; 8],
                &filter_old,
                &[],
                &hyperspace_core::SearchParams {
                    top_k: 5,
                    ..Default::default()
                },
            )
            .await
            .expect("Search with old filter must succeed");
        assert_eq!(
            old_hits.len(),
            0,
            "Old overwritten metadata tag must not match in inverted index"
        );
    }

    let _ = fs::remove_dir_all(&tmp_dir);
}

/// Trained quantizers calibrate themselves online once a shard holds
/// `HS_AUTO_CALIBRATE_MIN` vectors, without `RebuildIndex`, and keep serving searches.
#[tokio::test]
async fn test_pq4_auto_calibrates_online() {
    let tmp_dir = env::temp_dir().join(format!("hyperspace_test_{}", Uuid::new_v4()));
    fs::create_dir_all(&tmp_dir).unwrap();
    std::env::set_var("HS_AUTO_CALIBRATE_MIN", "64");
    let (tx, _rx) = broadcast::channel(100);
    let (etx, _) = broadcast::channel(100);
    let manager = CollectionManager::new(tmp_dir.clone(), tx, etx);
    let dim = 32;
    let schema = hyperspace_proto::hyperspace::CollectionSchema {
        components: vec![hyperspace_proto::hyperspace::VectorComponent {
            name: "default".to_string(),
            metric: "l2".to_string(),
            full_dimension: dim as u32,
            weight: 1.0,
        }],
        cascade_pipeline: vec![],
        encrypted: Some(false),
    };
    manager
        .create_collection_with_quantization(
            "default_admin",
            "auto_cal",
            schema,
            Some("pq4".into()),
        )
        .await
        .expect("create");
    let col = manager
        .get("default_admin", "auto_cal")
        .await
        .expect("collection");
    assert!(
        col.needs_calibration(),
        "fresh PQ4 collection starts uncalibrated"
    );

    // Deterministic pseudo-random points (no duplicates).
    let point = |i: u32| -> Vec<f64> {
        (0..dim)
            .map(|d| {
                let mut x = (u64::from(i) << 20 | d as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                x ^= x >> 29;
                x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
                x ^= x >> 32;
                (x % 10_000) as f64 / 10_000.0 + f64::from(i % 5)
            })
            .collect()
    };
    let n = 4000u32;
    for i in 0..n {
        col.insert(&point(i), i, HashMap::new(), 0, Durability::Default)
            .await
            .unwrap();
    }
    for _ in 0..400 {
        if col.queue_size() == 0 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    // A drained queue implies finished calibration: callers that wait for the indexing
    // queue (benchmarks, readiness checks) never search while codes are re-encoded.
    assert!(
        !col.needs_calibration(),
        "every shard calibrated by the time the indexing queue drains"
    );

    let res = col
        .search(
            &point(42),
            &HashMap::new(),
            &[],
            &hyperspace_core::SearchParams {
                top_k: 20,
                ef_search: 128,
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert!(!res.is_empty());
    assert!(
        res.iter().any(|r| r.0 == 42),
        "exact vector within the 20 nearest codes after calibration: {:?}",
        res.iter().map(|r| (r.0, r.1)).collect::<Vec<_>>()
    );
    std::env::remove_var("HS_AUTO_CALIBRATE_MIN");
    let _ = fs::remove_dir_all(&tmp_dir);
}

#[test]
fn grpc_search_request_ef_search_reaches_search_params() {
    use hyperspace_proto::hyperspace::SearchRequest;
    let req = |ef: Option<u32>| SearchRequest {
        collection: "c".into(),
        vector: vec![0.0; 4],
        top_k: 10,
        ef_search: ef,
        ..Default::default()
    };
    let (_, _, _, _, p) = crate::grpc::build_filters(req(Some(300)));
    assert_eq!(p.ef_search, 300);
    // Unset: 0 lets the collection apply its configured ef_search (ConfigUpdate works).
    let (_, _, _, _, p) = crate::grpc::build_filters(req(None));
    assert_eq!(p.ef_search, 0);
    let (_, _, _, _, p) = crate::grpc::build_filters(req(Some(u32::MAX)));
    assert_eq!(p.ef_search, hyperspace_core::max_request_ef_search());
}

/// Rerank is skipped for full-precision collections (it would recompute identical exact
/// distances) but still re-scores quantized ones.
#[tokio::test]
async fn test_rerank_redundant_for_full_precision_only() {
    let tmp_dir = env::temp_dir().join(format!("hyperspace_test_{}", Uuid::new_v4()));
    fs::create_dir_all(&tmp_dir).unwrap();
    let (tx, _rx) = broadcast::channel(100);
    let (etx, _) = broadcast::channel(100);
    let manager = CollectionManager::new(tmp_dir.clone(), tx, etx);
    let dim = 16usize;
    let point = |i: u32| -> Vec<f64> {
        (0..dim)
            .map(|d| f64::from((i * 37 + d as u32 * 11) % 101) / 101.0 - 0.5)
            .collect()
    };
    let l2 = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum::<f64>();
    for (name, quant) in [("rr_none", "none"), ("rr_medium", "medium")] {
        let schema = hyperspace_proto::hyperspace::CollectionSchema {
            components: vec![hyperspace_proto::hyperspace::VectorComponent {
                name: "default".to_string(),
                metric: "l2".to_string(),
                full_dimension: dim as u32,
                weight: 1.0,
            }],
            cascade_pipeline: vec![],
            encrypted: Some(false),
        };
        manager
            .create_collection_with_quantization("default_admin", name, schema, Some(quant.into()))
            .await
            .unwrap();
        let col = manager.get("default_admin", name).await.unwrap();
        for i in 0..300u32 {
            col.insert(&point(i), i, HashMap::new(), 0, Durability::Default)
                .await
                .unwrap();
        }
        for _ in 0..200 {
            if col.queue_size() == 0 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        let q = point(1234);
        let p = hyperspace_core::SearchParams {
            top_k: 5,
            ef_search: 64,
            ..Default::default()
        };
        let mut with = HashMap::new();
        with.insert("rerank".to_string(), "true".to_string());
        let mut without = HashMap::new();
        without.insert("rerank".to_string(), "false".to_string());
        let a = col.search(&q, &with, &[], &p).await.unwrap();
        let b = col.search(&q, &without, &[], &p).await.unwrap();
        assert_eq!(a.len(), 5, "{quant}");
        if quant == "none" {
            let ids_a: Vec<u32> = a.iter().map(|r| r.0).collect();
            let ids_b: Vec<u32> = b.iter().map(|r| r.0).collect();
            assert_eq!(
                ids_a, ids_b,
                "rerank must not change full-precision results"
            );
        }
        // With rerank the reported distances are exact for both modes.
        for r in &a {
            let exact = l2(&point(r.0), &q);
            assert!(
                (r.1 - exact).abs() < 1e-3,
                "{quant}: id {} distance {} vs exact {exact}",
                r.0,
                r.1
            );
        }
    }
    let _ = fs::remove_dir_all(&tmp_dir);
}

/// Shards skip metadata during scatter-gather; the merged top-k must still carry each
/// result's own metadata.
#[tokio::test]
async fn test_sharded_search_fetches_metadata_for_top_k_only() {
    let tmp_dir = env::temp_dir().join(format!("hyperspace_test_{}", Uuid::new_v4()));
    fs::create_dir_all(&tmp_dir).unwrap();
    let (tx, _rx) = broadcast::channel(100);
    let (etx, _) = broadcast::channel(100);
    let manager = CollectionManager::new(tmp_dir.clone(), tx, etx);
    let dim = 8usize;
    let schema = hyperspace_proto::hyperspace::CollectionSchema {
        components: vec![hyperspace_proto::hyperspace::VectorComponent {
            name: "default".to_string(),
            metric: "l2".to_string(),
            full_dimension: dim as u32,
            weight: 1.0,
        }],
        cascade_pipeline: vec![],
        encrypted: Some(false),
    };
    manager
        .create_collection_with_quantization(
            "default_admin",
            "meta_topk",
            schema,
            Some("none".into()),
        )
        .await
        .unwrap();
    let col = manager.get("default_admin", "meta_topk").await.unwrap();
    let point = |i: u32| -> Vec<f64> { (0..dim).map(|d| f64::from(i) + d as f64 * 0.01).collect() };
    for i in 0..200u32 {
        let mut meta = HashMap::new();
        meta.insert("owner".to_string(), format!("user_{i}"));
        meta.insert("parity".to_string(), (i % 2).to_string());
        col.insert(&point(i), i, meta, 0, Durability::Default)
            .await
            .unwrap();
    }
    for _ in 0..200 {
        if col.queue_size() == 0 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let res = col
        .search(
            &point(50),
            &HashMap::new(),
            &[],
            &hyperspace_core::SearchParams {
                top_k: 7,
                ef_search: 64,
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(res.len(), 7);
    assert_eq!(res[0].0, 50);
    for r in &res {
        assert_eq!(
            r.2.get("owner"),
            Some(&format!("user_{}", r.0)),
            "id {}",
            r.0
        );
        assert_eq!(r.2.get("parity"), Some(&(r.0 % 2).to_string()));
    }
    let _ = fs::remove_dir_all(&tmp_dir);
}

/// `RebuildIndex` re-inserts surviving vectors into a fresh graph, which assigns new
/// internal ids. User ids, vectors, metadata and payloads must still line up afterwards,
/// including when deletions leave holes and user ids are sparse (sharded collections).
#[tokio::test]
async fn rebuild_keeps_user_ids_vectors_and_payloads_aligned() {
    let tmp_dir = env::temp_dir().join(format!("hyperspace_test_{}", Uuid::new_v4()));
    fs::create_dir_all(&tmp_dir).unwrap();
    let (tx, _rx) = broadcast::channel(100);
    let (etx, _) = broadcast::channel(100);
    let manager = CollectionManager::new(tmp_dir.clone(), tx, etx);
    let dim = 16usize;
    let schema = hyperspace_proto::hyperspace::CollectionSchema {
        components: vec![hyperspace_proto::hyperspace::VectorComponent {
            name: "default".to_string(),
            metric: "l2".to_string(),
            full_dimension: dim as u32,
            weight: 1.0,
        }],
        cascade_pipeline: vec![],
        encrypted: Some(false),
    };
    manager
        .create_collection("default_admin", "rebuild_ids", schema)
        .await
        .expect("create");
    let col = manager
        .get("default_admin", "rebuild_ids")
        .await
        .expect("collection");
    let point = |i: u32| -> Vec<f64> {
        (0..dim)
            .map(|d| {
                let mut x = (u64::from(i) << 20 | d as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                x ^= x >> 29;
                (x % 20_001) as f64 / 10_000.0 - 1.0
            })
            .collect()
    };
    let user_id = |i: u32| 10_000 + i * 7;
    let n = 400u32;
    for i in 0..n {
        let mut meta = HashMap::new();
        meta.insert("i".to_string(), i.to_string());
        col.insert(&point(i), user_id(i), meta, 0, Durability::Default)
            .await
            .unwrap();
        col.insert_payload(user_id(i), format!("payload-{i}").into_bytes())
            .await
            .unwrap();
    }
    for _ in 0..400 {
        if col.queue_size() == 0 && col.write_buffer_size() == 0 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    // Holes early in every shard shift all later internal ids on rebuild.
    let deleted: Vec<u32> = (0..n).filter(|i| i % 5 == 1).collect();
    for &i in &deleted {
        col.delete(user_id(i)).await.unwrap();
    }
    manager
        .rebuild_collection("default_admin", "rebuild_ids")
        .await
        .expect("rebuild");

    let survivors: Vec<u32> = (0..n).filter(|i| i % 5 != 1).collect();
    let ids: Vec<u32> = survivors.iter().map(|&i| user_id(i)).collect();
    let got = col.get_points(&ids);
    assert_eq!(got.len(), survivors.len(), "every survivor is retrievable");
    for (uid, v, meta) in &got {
        let i = (uid - 10_000) / 7;
        assert_eq!(
            meta.get("i"),
            Some(&i.to_string()),
            "metadata of user id {uid}"
        );
        let err = v
            .iter()
            .zip(point(i))
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f64::max);
        assert!(
            err < 0.05 * f64::from(i).max(1.0),
            "vector of user id {uid}: err {err}"
        );
    }
    let payloads = col.fetch_payloads(&ids).await;
    for (i, p) in survivors.iter().zip(&payloads) {
        assert_eq!(
            p.as_deref(),
            Some(format!("payload-{i}").as_bytes()),
            "payload of survivor {i}"
        );
    }
    for &i in &[3u32, 150, 333, 398] {
        let res = col
            .search(
                &point(i),
                &HashMap::new(),
                &[],
                &hyperspace_core::SearchParams {
                    top_k: 1,
                    ef_search: 64,
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert_eq!(
            res.first().map(|r| r.0),
            Some(user_id(i)),
            "nearest of point {i}"
        );
    }
    assert!(
        col.get_points(&[user_id(1)]).is_empty(),
        "deleted ids stay deleted"
    );

    // The renumbered ids are persisted: a restart sees the same mapping.
    drop(col);
    drop(manager);
    let (tx, _rx) = broadcast::channel(100);
    let (etx, _) = broadcast::channel(100);
    let manager = CollectionManager::new(tmp_dir.clone(), tx, etx);
    let col = manager
        .get("default_admin", "rebuild_ids")
        .await
        .expect("collection after restart");
    let got = col.get_points(&ids);
    assert_eq!(got.len(), survivors.len(), "survivors after restart");
    for (uid, v, meta) in &got {
        let i = (uid - 10_000) / 7;
        assert_eq!(
            meta.get("i"),
            Some(&i.to_string()),
            "metadata after restart"
        );
        let err = v
            .iter()
            .zip(point(i))
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f64::max);
        assert!(
            err < 1e-5,
            "vector of user id {uid} after restart: err {err}"
        );
    }
    let _ = fs::remove_dir_all(&tmp_dir);
}

#[test]
fn create_collection_hints_read_grpc_metadata() {
    let mut md = tonic::metadata::MetadataMap::new();
    assert_eq!(crate::grpc::create_collection_hints(&md), (None, None));
    md.insert("x-quantization-level", "pq4".parse().unwrap());
    md.insert("x-expected-vectors", " 5000000 ".parse().unwrap());
    assert_eq!(
        crate::grpc::create_collection_hints(&md),
        (Some("pq4".to_string()), Some(5_000_000))
    );
    md.insert("x-expected-vectors", "lots".parse().unwrap());
    assert_eq!(
        crate::grpc::create_collection_hints(&md).1,
        None,
        "garbage is ignored"
    );
}

/// v4 collections get one shard unless the expected size asks for more; the count is
/// stored in meta.json and the shard directories survive restarts unchanged.
#[tokio::test]
async fn shard_count_follows_the_expected_collection_size() {
    let _env = SHARD_ENV_LOCK.lock().await;
    if std::env::var("HS_SHARDS").is_ok() {
        return; // forced from outside the test run
    }
    let tmp_dir = env::temp_dir().join(format!("hyperspace_test_{}", Uuid::new_v4()));
    fs::create_dir_all(&tmp_dir).unwrap();
    let (tx, _rx) = broadcast::channel(100);
    let (etx, _) = broadcast::channel(100);
    let manager = CollectionManager::new(tmp_dir.clone(), tx, etx);
    let schema = || hyperspace_proto::hyperspace::CollectionSchema {
        components: vec![hyperspace_proto::hyperspace::VectorComponent {
            name: "default".to_string(),
            metric: "l2".to_string(),
            full_dimension: 8,
            weight: 1.0,
        }],
        cascade_pipeline: vec![],
        encrypted: Some(false),
    };
    manager
        .create_collection_with_options("default_admin", "small", schema(), None, None)
        .await
        .unwrap();
    let cores = std::thread::available_parallelism().map_or(8, std::num::NonZero::get);
    let want_big = 3.min(cores);
    manager
        .create_collection_with_options(
            "default_admin",
            "big",
            schema(),
            Some("pq4".to_string()),
            Some(5_000_000),
        )
        .await
        .unwrap();
    let shard_dirs = |name: &str| -> usize {
        let dir = std::fs::read_dir(&tmp_dir)
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .find(|p| p.file_name().unwrap().to_string_lossy().ends_with(name))
            .unwrap();
        (0..64)
            .take_while(|i| dir.join(format!("shard_{i}")).is_dir())
            .count()
    };
    assert_eq!(shard_dirs("small"), 1);
    assert_eq!(shard_dirs("big"), want_big);
    let big = manager.get("default_admin", "big").await.unwrap();
    assert_eq!(
        big.quantization_mode(),
        hyperspace_core::QuantizationMode::PQ4,
        "quantization override applied"
    );
    drop(big);
    drop(manager);
    let (tx, _rx) = broadcast::channel(100);
    let (etx, _) = broadcast::channel(100);
    let manager = CollectionManager::new(tmp_dir.clone(), tx, etx);
    let big = manager.get("default_admin", "big").await.unwrap();
    big.insert(&[0.5; 8], 7, HashMap::new(), 1, Durability::Default)
        .await
        .unwrap();
    assert_eq!(
        shard_dirs("big"),
        want_big,
        "restart keeps the shard layout"
    );
    let _ = fs::remove_dir_all(&tmp_dir);
}

/// Extended RaBitQ levels (`rabitq4`, `rabitq2`) create, calibrate online and serve exact
/// results through the default rerank; hyperbolic metrics fall back to `medium`.
#[tokio::test]
async fn extended_rabitq_levels_end_to_end() {
    let tmp_dir = env::temp_dir().join(format!("hyperspace_test_{}", Uuid::new_v4()));
    fs::create_dir_all(&tmp_dir).unwrap();
    let (tx, _rx) = broadcast::channel(100);
    let (etx, _) = broadcast::channel(100);
    let manager = CollectionManager::new(tmp_dir.clone(), tx, etx);
    let dim = 64usize;
    let schema = |metric: &str| hyperspace_proto::hyperspace::CollectionSchema {
        components: vec![hyperspace_proto::hyperspace::VectorComponent {
            name: "default".to_string(),
            metric: metric.to_string(),
            full_dimension: dim as u32,
            weight: 1.0,
        }],
        cascade_pipeline: vec![],
        encrypted: Some(false),
    };
    let point = |i: u32| -> Vec<f64> {
        (0..dim)
            .map(|d| {
                let mut x = (u64::from(i) << 20 | d as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                x ^= x >> 29;
                (x % 20_001) as f64 / 10_000.0 - 1.0 + f64::from(i % 9) * 0.4
            })
            .collect()
    };
    for (level, mode) in [
        ("rabitq4", hyperspace_core::QuantizationMode::RaBitQ4),
        ("rabitq2", hyperspace_core::QuantizationMode::RaBitQ2),
    ] {
        manager
            .create_collection_with_options(
                "default_admin",
                level,
                schema("l2"),
                Some(level.into()),
                None,
            )
            .await
            .unwrap();
        let col = manager.get("default_admin", level).await.unwrap();
        assert_eq!(col.quantization_mode(), mode);
        let batch: Vec<(Vec<f64>, u32, HashMap<String, String>)> = (0..2500u32)
            .map(|i| (point(i), i, HashMap::new()))
            .collect();
        col.insert_batch(batch, 1, Durability::Default)
            .await
            .unwrap();
        for _ in 0..800 {
            if col.queue_size() == 0 && col.write_buffer_size() == 0 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        assert!(!col.needs_calibration(), "{level} calibrated online");
        for i in [7u32, 1234, 2499] {
            let res = col
                .search(
                    &point(i),
                    &HashMap::new(),
                    &[],
                    &hyperspace_core::SearchParams {
                        top_k: 5,
                        ..Default::default()
                    },
                )
                .await
                .unwrap();
            assert_eq!(res[0].0, i, "{level}: self match for {i}");
            assert!(
                res[0].1 < 1e-4,
                "{level}: exact distance after rerank {}",
                res[0].1
            );
        }
    }
    manager
        .create_collection_with_options(
            "default_admin",
            "hyp",
            schema("poincare"),
            Some("rabitq4".into()),
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        manager
            .get("default_admin", "hyp")
            .await
            .unwrap()
            .quantization_mode(),
        hyperspace_core::QuantizationMode::ScalarI8,
        "hyperbolic metrics fall back to medium"
    );
    let _ = fs::remove_dir_all(&tmp_dir);
}

/// MRL collections (`cascade_pipeline[0].cutoff_dimension`) index the vector prefix and
/// rerank on the full vector: the cutoff used to be stored and reported but never used.
#[tokio::test]
async fn mrl_prefix_index_end_to_end() {
    let _env = SHARD_ENV_LOCK.lock().await;
    let tmp_dir = env::temp_dir().join(format!("hyperspace_test_{}", Uuid::new_v4()));
    fs::create_dir_all(&tmp_dir).unwrap();
    let (tx, _rx) = broadcast::channel(100);
    let (etx, _) = broadcast::channel(100);
    let manager = CollectionManager::new(tmp_dir.clone(), tx.clone(), etx.clone());
    let (dim, cut) = (128usize, 32u32);
    let schema = |cutoff: u32| hyperspace_proto::hyperspace::CollectionSchema {
        components: vec![hyperspace_proto::hyperspace::VectorComponent {
            name: "default".to_string(),
            metric: "cosine".to_string(),
            full_dimension: dim as u32,
            weight: 1.0,
        }],
        cascade_pipeline: if cutoff == 0 {
            vec![]
        } else {
            vec![hyperspace_proto::hyperspace::MrlLayer {
                component_name: "default".to_string(),
                cutoff_dimension: cutoff,
                store_in_ram: true,
                rerank_top_k: 0,
            }]
        },
        encrypted: Some(false),
    };
    // MRL-shaped: energy decays along the dimensions, 20 clusters.
    let point = |i: u32| -> Vec<f64> {
        let mut v: Vec<f64> = (0..dim)
            .map(|d| {
                let h = |s: u64| {
                    let mut x = s.wrapping_mul(0x9E37_79B9_7F4A_7C15);
                    x ^= x >> 29;
                    (x % 20_001) as f64 / 10_000.0 - 1.0
                };
                let w = 1.0 / ((d + 1) as f64).sqrt();
                w * (h(u64::from(i % 20) << 20 | d as u64)
                    + 0.7 * h(u64::from(i) << 24 | d as u64 | 1 << 40))
            })
            .collect();
        let n = v.iter().map(|x| x * x).sum::<f64>().sqrt();
        for x in &mut v {
            *x /= n;
        }
        v
    };
    let n = 3000u32;
    let exact_top = |q: &[f64], k: usize| -> Vec<u32> {
        let mut d: Vec<(f64, u32)> = (0..n)
            .map(|i| {
                (
                    point(i).iter().zip(q).map(|(a, b)| (a - b) * (a - b)).sum(),
                    i,
                )
            })
            .collect();
        d.sort_by(|a, b| a.0.total_cmp(&b.0));
        d.into_iter().take(k).map(|x| x.1).collect()
    };
    std::env::set_var("HS_SHARDS", "1");
    for (name, cutoff, quant) in [
        ("mrl_none", cut, "none"),
        ("mrl_medium", cut, "medium"),
        ("full", 0, "none"),
    ] {
        manager
            .create_collection_with_options(
                "default_admin",
                name,
                schema(cutoff),
                Some(quant.into()),
                None,
            )
            .await
            .unwrap();
        let col = manager.get("default_admin", name).await.unwrap();
        let want_index = if cutoff == 0 { dim } else { cut as usize };
        assert_eq!(col.dimension(), dim, "{name}");
        assert_eq!(col.index_dimension(), want_index, "{name}: index width");
        let batch: Vec<(Vec<f64>, u32, HashMap<String, String>)> =
            (0..n).map(|i| (point(i), i, HashMap::new())).collect();
        col.insert_batch(batch, 1, Durability::Default)
            .await
            .unwrap();
        for _ in 0..800 {
            if col.queue_size() == 0 && col.write_buffer_size() == 0 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        let mut hits = 0usize;
        for qi in 0..40u32 {
            let q = point(1_000_000 + qi);
            let truth = exact_top(&q, 10);
            let res = col
                .search(
                    &q,
                    &HashMap::new(),
                    &[],
                    &hyperspace_core::SearchParams {
                        top_k: 10,
                        ..Default::default()
                    },
                )
                .await
                .unwrap();
            hits += res.iter().filter(|r| truth.contains(&r.0)).count();
            // Distances are full-vector distances, not prefix distances.
            let top = &res[0];
            let exact: f64 = point(top.0)
                .iter()
                .zip(&q)
                .map(|(a, b)| (a - b) * (a - b))
                .sum();
            let cos_dist = exact / 2.0;
            assert!(
                (top.1 - cos_dist).abs() < 0.02 || (top.1 - exact).abs() < 0.02,
                "{name}: distance {} is not the full-vector distance {cos_dist}",
                top.1
            );
        }
        let recall = hits as f64 / 400.0;
        assert!(recall >= 0.95, "{name}: recall {recall}");
        // Get returns the full vector.
        let pts = col.get_points(&[17]);
        assert_eq!(pts[0].1.len(), dim, "{name}: full vector returned");
        let err = pts[0]
            .1
            .iter()
            .zip(point(17))
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f64::max);
        assert!(err < 1e-3, "{name}: stored vector error {err}");
        if cutoff > 0 {
            // RebuildIndex keeps the prefix layout and the full-vector rerank.
            col.optimize().await.unwrap();
            assert_eq!(col.index_dimension(), cut as usize, "{name}: after rebuild");
            let q = point(1_000_123);
            let truth = exact_top(&q, 10);
            let res = col
                .search(
                    &q,
                    &HashMap::new(),
                    &[],
                    &hyperspace_core::SearchParams {
                        top_k: 10,
                        ..Default::default()
                    },
                )
                .await
                .unwrap();
            let overlap = res.iter().filter(|r| truth.contains(&r.0)).count();
            assert!(overlap >= 9, "{name}: post-rebuild overlap {overlap}/10");
        }
    }
    std::env::remove_var("HS_SHARDS");
    // Reopen: the marker keeps the prefix layout.
    drop(manager);
    let manager = CollectionManager::new(tmp_dir.clone(), tx, etx);
    let col = manager.get("default_admin", "mrl_none").await.unwrap();
    assert_eq!(
        col.index_dimension(),
        cut as usize,
        "prefix layout survives a restart"
    );
    let q = point(1_000_007);
    let truth = exact_top(&q, 10);
    let res = col
        .search(
            &q,
            &HashMap::new(),
            &[],
            &hyperspace_core::SearchParams {
                top_k: 10,
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert!(
        res.iter().filter(|r| truth.contains(&r.0)).count() >= 9,
        "search after reopen"
    );
    let _ = fs::remove_dir_all(&tmp_dir);
}

/// Hybrid collections (33-D Lorentz head + Euclidean tail): every level keeps the head exact
/// and codes the tail, at any width; pre-4.2.5 directories keep their old mapping.
#[tokio::test]
#[allow(clippy::many_single_char_names)]
async fn hybrid_tail_codes_end_to_end() {
    use hyperspace_core::{HybridMetric, Metric, QuantizationMode as Q};
    let _env = SHARD_ENV_LOCK.lock().await;
    std::env::set_var("HS_SHARDS", "1");
    let tmp_dir = env::temp_dir().join(format!("hyperspace_test_{}", Uuid::new_v4()));
    fs::create_dir_all(&tmp_dir).unwrap();
    let (tx, _rx) = broadcast::channel(100);
    let (etx, _) = broadcast::channel(100);
    let manager = CollectionManager::new(tmp_dir.clone(), tx.clone(), etx.clone());
    let tail = 96usize;
    let dim = 33 + tail;
    let schema = hyperspace_proto::hyperspace::CollectionSchema {
        components: vec![hyperspace_proto::hyperspace::VectorComponent {
            name: "default".to_string(),
            metric: "hybrid".to_string(),
            full_dimension: dim as u32,
            weight: 1.0,
        }],
        cascade_pipeline: vec![],
        encrypted: Some(false),
    };
    let h = |s: u64| {
        let mut x = s.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        x ^= x >> 29;
        (x % 20_001) as f64 / 10_000.0 - 1.0
    };
    let point = |i: u32| -> Vec<f64> {
        let c = u64::from(i % 25);
        let sp: Vec<f64> = (0..32u64)
            .map(|d| 0.8 * h(c << 20 | d) + 0.25 * h(u64::from(i) << 24 | d | 1 << 50))
            .collect();
        let x0 = (1.0 + sp.iter().map(|x| x * x).sum::<f64>()).sqrt();
        let mut t: Vec<f64> = (0..tail as u64)
            .map(|d| h(c << 30 | d | 1 << 45) + 0.6 * h(u64::from(i) << 28 | d | 1 << 55))
            .collect();
        let n = t.iter().map(|x| x * x).sum::<f64>().sqrt();
        for x in &mut t {
            *x /= n;
        }
        let mut v = vec![x0];
        v.extend(sp);
        v.extend(t);
        v
    };
    let n = 2000u32;
    let exact_top = |q: &[f64]| -> Vec<u32> {
        let mut d: Vec<(f64, u32)> = (0..n)
            .map(|i| (HybridMetric::distance(&point(i), q), i))
            .collect();
        d.sort_by(|a, b| a.0.total_cmp(&b.0));
        d.into_iter().take(10).map(|x| x.1).collect()
    };
    for (quant, mode) in [
        ("medium", Q::AsymmetricHybrid801),
        ("rabitq4", Q::RaBitQ4),
        ("turbo", Q::RaBitQ4),
        ("ternary", Q::RaBitQ2),
        ("extreme", Q::RaBitQ),
        ("pq", Q::PQ4),
        ("none", Q::None),
    ] {
        let name = format!("hyb_{quant}");
        manager
            .create_collection_with_options(
                "default_admin",
                &name,
                schema.clone(),
                Some(quant.into()),
                None,
            )
            .await
            .unwrap();
        let col = manager.get("default_admin", &name).await.unwrap();
        assert_eq!(col.quantization_mode(), mode, "{quant}");
        let batch: Vec<(Vec<f64>, u32, HashMap<String, String>)> =
            (0..n).map(|i| (point(i), i, HashMap::new())).collect();
        col.insert_batch(batch, 1, Durability::Default)
            .await
            .unwrap();
        for _ in 0..800 {
            if col.queue_size() == 0 && col.write_buffer_size() == 0 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        let mut hits = 0usize;
        for qi in 0..20u32 {
            let q = point(5_000_000 + qi);
            let truth = exact_top(&q);
            let res = col
                .search(
                    &q,
                    &HashMap::new(),
                    &[],
                    &hyperspace_core::SearchParams {
                        top_k: 10,
                        ..Default::default()
                    },
                )
                .await
                .unwrap();
            hits += res.iter().filter(|r| truth.contains(&r.0)).count();
            let exact = HybridMetric::distance(&point(res[0].0), &q);
            assert!(
                (res[0].1 - exact).abs() < 1e-3,
                "{quant}: distance {} vs exact {exact}",
                res[0].1
            );
        }
        let recall = hits as f64 / 200.0;
        assert!(recall >= 0.97, "{quant}: recall {recall}");
    }
    // A directory with data but no layout marker (pre-4.2.5) keeps the old mapping.
    let marker = walkdir_find(&tmp_dir, "hybrid_codes.v2", "hyb_turbo").expect("marker written");
    fs::remove_file(&marker).unwrap();
    drop(manager);
    let manager = CollectionManager::new(tmp_dir.clone(), tx, etx);
    let col = manager.get("default_admin", "hyb_turbo").await.unwrap();
    assert_eq!(
        col.quantization_mode(),
        Q::Turbo,
        "legacy directory keeps its codes"
    );
    std::env::remove_var("HS_SHARDS");
    let _ = fs::remove_dir_all(&tmp_dir);
}

fn walkdir_find(dir: &std::path::Path, file: &str, under: &str) -> Option<std::path::PathBuf> {
    for e in fs::read_dir(dir).ok()?.flatten() {
        let p = e.path();
        if p.is_dir() {
            if let Some(f) = walkdir_find(&p, file, under) {
                return Some(f);
            }
        } else if p.file_name().is_some_and(|n| n == file) && p.to_string_lossy().contains(under) {
            return Some(p);
        }
    }
    None
}

/// `scroll`/`peek` must export the stored vector, not the 1-bit index code of an `extreme`
/// (binary-quantized) collection: exports and re-index jobs read vectors through scroll.
#[tokio::test]
async fn scroll_returns_exact_vectors_for_extreme_quantization() {
    let tmp_dir = env::temp_dir().join(format!("hyperspace_test_{}", Uuid::new_v4()));
    fs::create_dir_all(&tmp_dir).unwrap();
    let (tx, _rx) = broadcast::channel(100);
    let (etx, _) = broadcast::channel(100);
    let manager = CollectionManager::new(tmp_dir.clone(), tx, etx);
    let dim = 64usize;
    let schema = hyperspace_proto::hyperspace::CollectionSchema {
        components: vec![hyperspace_proto::hyperspace::VectorComponent {
            name: "default".to_string(),
            metric: "l2".to_string(),
            full_dimension: dim as u32,
            weight: 1.0,
        }],
        cascade_pipeline: vec![],
        encrypted: Some(false),
    };
    manager
        .create_collection_with_options("default_admin", "xq", schema, Some("extreme".into()), None)
        .await
        .unwrap();
    let col = manager.get("default_admin", "xq").await.unwrap();
    let point = |i: u32| -> Vec<f64> {
        (0..dim)
            .map(|d| {
                let mut x = (u64::from(i) << 20 | d as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                x ^= x >> 29;
                (x % 20_001) as f64 / 10_000.0 - 1.0
            })
            .collect()
    };
    let n = 300u32;
    let batch: Vec<(Vec<f64>, u32, HashMap<String, String>)> = (0..n)
        .map(|i| (point(i), 1000 + i, HashMap::new()))
        .collect();
    col.insert_batch(batch, 1, Durability::Default)
        .await
        .unwrap();
    for _ in 0..800 {
        if col.queue_size() == 0 && col.write_buffer_size() == 0 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    let pts = col.scroll(n as usize, 0, &[]);
    assert_eq!(pts.len(), n as usize, "scroll sees every point");
    for (uid, v, _) in &pts {
        let want = point(uid - 1000);
        let err = v
            .iter()
            .zip(&want)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f64::max);
        assert!(err < 1e-5, "scroll vector of {uid} is not exact: err {err}");
    }

    // Pages of a filtered read cover every match once.
    let batch: Vec<(Vec<f64>, u32, HashMap<String, String>)> = (0..50)
        .map(|i| {
            let tag = if i % 2 == 0 { "even" } else { "odd" };
            (
                point(i),
                5000 + i,
                HashMap::from([("tag".into(), tag.into())]),
            )
        })
        .collect();
    col.insert_batch(batch, 2, Durability::Default)
        .await
        .unwrap();
    let even = [hyperspace_core::FilterExpr::Match {
        key: "tag".into(),
        value: "even".into(),
    }];
    let mut ids: Vec<u32> = (0..4)
        .flat_map(|page| col.scroll(8, page * 8, &even))
        .map(|(id, _, _)| id)
        .collect();
    ids.sort_unstable();
    assert_eq!(ids, (0..25).map(|i| 5000 + 2 * i).collect::<Vec<u32>>());
    let _ = fs::remove_dir_all(&tmp_dir);
}

/// Collections made without a key stay in view after a key is set.
#[tokio::test(flavor = "multi_thread")]
async fn collections_of_anonymous_go_to_the_administrator() {
    let dir = tempfile::tempdir().unwrap();
    let open = || {
        let (tx, _) = broadcast::channel(100);
        let (etx, _) = broadcast::channel(100);
        CollectionManager::new(dir.path().to_path_buf(), tx, etx)
    };
    let schema = || hyperspace_proto::hyperspace::CollectionSchema {
        components: vec![hyperspace_proto::hyperspace::VectorComponent {
            name: "default".to_string(),
            metric: "l2".to_string(),
            full_dimension: 2,
            weight: 1.0,
        }],
        cascade_pipeline: vec![],
        encrypted: Some(false),
    };
    let before = open();
    for (user, name, points) in [
        ("anonymous", "docs", 1),
        ("anonymous", "default", 2),
        ("default_admin", "default", 0),
        ("anonymous", "both", 3),
        ("default_admin", "both", 4),
    ] {
        before
            .create_collection(user, name, schema())
            .await
            .unwrap();
        let col = before.get(user, name).await.unwrap();
        for id in 0..points {
            col.insert(
                &[0.5, f64::from(id)],
                id,
                std::collections::HashMap::new(),
                0,
                hyperspace_core::Durability::Strict,
            )
            .await
            .unwrap();
        }
        before.freeze_collection(user, name).await.unwrap();
    }
    drop(before);

    let after = open();
    after.adopt_anonymous().await;
    after.load_existing().await.unwrap();
    assert_eq!(after.list("default_admin"), ["both", "default", "docs"]);
    assert_eq!(after.list("anonymous"), ["both"]);
    for (user, name, points) in [
        ("default_admin", "docs", 1),
        ("default_admin", "default", 2),
        ("default_admin", "both", 4),
        ("anonymous", "both", 3),
    ] {
        let col = after.get(user, name).await.unwrap();
        assert_eq!(col.count(), points, "{user} {name}");
    }
}
