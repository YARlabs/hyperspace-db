use hyperspace_core::{EuclideanMetric, GlobalConfig, QuantizationMode, SearchParams};
use hyperspace_index::HnswIndex;
use hyperspace_store::VectorStore;
use std::collections::HashMap;
use std::sync::Arc;

fn make_test_index(dim: usize, dir: &std::path::Path) -> HnswIndex<EuclideanMetric> {
    let config = Arc::new(GlobalConfig::default());
    let storage = Arc::new(VectorStore::new(dir, dim * 8 + 8));
    HnswIndex::new(storage, QuantizationMode::None, config, dim)
}

fn estimate_hashmap_forward_bytes(docs: &[HashMap<String, String>]) -> usize {
    let mut bytes = 0usize;
    for m in docs {
        bytes += std::mem::size_of::<u32>() + std::mem::size_of::<HashMap<String, String>>() + 128;
        for (k, v) in m {
            // String headers (48B) + heap alloc overhead (~32B) + key & value string capacities
            bytes += 48 + 32 + k.len() + v.len();
        }
    }
    bytes
}

#[test]
fn key_interning_crud_update_delete_and_snapshot_roundtrip() {
    let tmp = std::env::temp_dir().join(format!("hs_ki_crud_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();

    let dim = 8;
    let index = make_test_index(dim, &tmp);

    let mut m0 = HashMap::new();
    m0.insert("tenant_id".to_string(), "t1".to_string());
    m0.insert("category".to_string(), "tech".to_string());
    m0.insert("score".to_string(), "10".to_string());

    let mut m1 = HashMap::new();
    m1.insert("tenant_id".to_string(), "t2".to_string());
    m1.insert("category".to_string(), "finance".to_string());
    m1.insert("score".to_string(), "25".to_string());

    let id0 = index.insert(&vec![1.0; dim], m0).unwrap();
    let id1 = index.insert(&vec![2.0; dim], m1).unwrap();
    assert_eq!(id0, 0);
    assert_eq!(id1, 1);

    assert_eq!(index.metadata.key_interner.len(), 3);
    assert_eq!(
        index.metadata_by_id(0).get("category").map(String::as_str),
        Some("tech")
    );

    // Update existing key + add new key
    let mut patch = HashMap::new();
    patch.insert("category".to_string(), "ai".to_string());
    patch.insert("region".to_string(), "eu".to_string());
    index.update_payload_metadata(0, &patch).unwrap();

    assert_eq!(index.metadata.key_interner.len(), 4);
    let updated = index.metadata_by_id(0);
    assert_eq!(updated.get("category").map(String::as_str), Some("ai"));
    assert_eq!(updated.get("region").map(String::as_str), Some("eu"));
    assert_eq!(updated.get("tenant_id").map(String::as_str), Some("t1"));

    // Filtered search works with updated interned metadata
    let mut filter = HashMap::new();
    filter.insert("category".to_string(), "ai".to_string());
    let hits = index.search(
        &[1.0; 8],
        &filter,
        &[],
        &SearchParams {
            top_k: 5,
            ..Default::default()
        },
    );
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].0, 0);

    // Snapshot serialization & reload preserves interned metadata
    let snap_bytes = index.save_to_bytes().unwrap();
    let reload_dir = tmp.join("reload");
    std::fs::create_dir_all(&reload_dir).unwrap();
    let reload_storage = Arc::new(VectorStore::new(&reload_dir, dim * 8 + 8));
    let reloaded = HnswIndex::<EuclideanMetric>::load_from_bytes(
        &snap_bytes,
        reload_storage,
        QuantizationMode::None,
        Arc::new(GlobalConfig::default()),
        dim,
    )
    .unwrap();

    assert_eq!(reloaded.metadata.key_interner.len(), 4);
    assert_eq!(
        reloaded
            .metadata_by_id(0)
            .get("category")
            .map(String::as_str),
        Some("ai")
    );
    assert_eq!(
        reloaded
            .metadata_by_id(1)
            .get("tenant_id")
            .map(String::as_str),
        Some("t2")
    );

    // Delete cleans up forward entry
    reloaded.delete(1);
    assert!(reloaded.metadata_by_id(1).is_empty());

    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn key_interning_applicability_rag_metadata_savings() {
    let tmp = std::env::temp_dir().join(format!("hs_ki_rag_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();

    let dim = 8;
    let index = make_test_index(dim, &tmp);

    let categories = ["tech", "finance", "science", "health", "legal"];
    let sources = ["arxiv", "wiki", "docs", "blog"];
    let mut raw_docs = Vec::with_capacity(2_000);

    for i in 0..2_000u32 {
        let mut m = HashMap::with_capacity(6);
        m.insert("tenant_id".to_string(), format!("tenant_{}", i % 16));
        m.insert(
            "source".to_string(),
            sources[i as usize % sources.len()].to_string(),
        );
        m.insert(
            "category".to_string(),
            categories[i as usize % categories.len()].to_string(),
        );
        m.insert("doc_id".to_string(), format!("doc_{i:06}"));
        m.insert("lang".to_string(), "en".to_string());
        m.insert("region".to_string(), "us-east-1".to_string());
        raw_docs.push(m.clone());
        index.insert(&vec![(i % 10) as f64; dim], m).unwrap();
    }

    assert_eq!(index.metadata.key_interner.len(), 6);
    let interned_bytes = index.metadata.forward_memory_bytes();
    let baseline_bytes = estimate_hashmap_forward_bytes(&raw_docs);
    let ratio = baseline_bytes as f64 / interned_bytes as f64;

    println!(
        "[RAG Metadata 2k docs x 6 fields] HashMap baseline: {:.2} KB -> Key Interning: {:.2} KB ({:.2}x savings)",
        baseline_bytes as f64 / 1024.0,
        interned_bytes as f64 / 1024.0,
        ratio
    );
    assert!(
        ratio >= 1.5,
        "expected >= 1.5x RAM reduction on multi-field metadata, got {ratio:.2}x"
    );

    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn key_interning_low_applicability_single_large_blob() {
    let tmp = std::env::temp_dir().join(format!("hs_ki_blob_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();

    let dim = 8;
    let index = make_test_index(dim, &tmp);
    let mut raw_docs = Vec::with_capacity(500);
    let payload_body = "x".repeat(2048);

    for i in 0..500u32 {
        let mut m = HashMap::with_capacity(1);
        m.insert("raw_text".to_string(), format!("{i}:{payload_body}"));
        raw_docs.push(m.clone());
        index.insert(&vec![(i % 10) as f64; dim], m).unwrap();
    }

    let interned_bytes = index.metadata.forward_memory_bytes();
    let baseline_bytes = estimate_hashmap_forward_bytes(&raw_docs);
    let ratio = baseline_bytes as f64 / interned_bytes as f64;

    println!(
        "[Single 2KB Blob 500 docs] HashMap baseline: {:.2} KB -> Key Interning: {:.2} KB ({:.2}x savings)",
        baseline_bytes as f64 / 1024.0,
        interned_bytes as f64 / 1024.0,
        ratio
    );
    assert!(
        ratio < 1.25,
        "when 1 giant text field dominates RAM, key interning alone saves <25%, got {ratio:.2}x"
    );

    let _ = std::fs::remove_dir_all(&tmp);
}
