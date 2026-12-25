use hyperspace_core::vector::HyperVector;
use hyperspace_core::{EuclideanMetric, GlobalConfig, QuantizationMode};
use hyperspace_index::HnswIndex;
use hyperspace_store::VectorStore;
use proptest::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;
use tempfile::tempdir;

const D: usize = 4;

fn arb_vector() -> impl Strategy<Value = Vec<f64>> {
    proptest::collection::vec(-100.0..100.0, D)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(20))]

    #[test]
    #[allow(clippy::float_cmp)]
    fn test_hnsw_insert_search_prop(
        vectors in proptest::collection::vec(arb_vector(), 20..50)
    ) {
        let dir = tempdir().unwrap();
        let store_path = dir.path().join("store.bin");
        let store = Arc::new(VectorStore::new(&store_path, D * 8 + 8));

        let config = Arc::new(GlobalConfig {
            ef_construction: 200.into(),
            ef_search: 200.into(),
            ..Default::default()
        });

        let index = HnswIndex::<EuclideanMetric>::new(
            store.clone(),
            QuantizationMode::None,
            config,
            D
        );

        // Insert
        for (i, vec_data) in vectors.iter().enumerate() {
            // Convert to fixed size array
            let coords: [f64; D] = vec_data.clone().try_into().expect("Vec len must be D");

            let id = index.insert_to_storage(&coords).unwrap();
            let expected_id = u32::try_from(i).unwrap();
            assert_eq!(id, expected_id, "ID mismatch at index {i}");

            // Verify storage
            let stored_bytes = store.get(id);
            let stored_hv = HyperVector::from_bytes(stored_bytes);
            assert_eq!(stored_hv.coords, coords, "Vector storage mismatch at index {i}");

            let meta = HashMap::new();
            index.index_node(id, meta).unwrap();
        }

        // Search for inserted vectors (Exact Recall Check)
        for (i, vec) in vectors.iter().enumerate() {
            let empty_filter = HashMap::new();
            // Use ef=200 to ensure we find it if it's there
            let search_params = hyperspace_core::SearchParams {
                top_k: 1,
                ef_search: 200,
                hybrid_query: None,
                hybrid_alpha: None,
                component_weights: None,
                use_wasserstein: false,
                bm25_options: None,
                fusion_method: None,
                mrl_dimension: None,
                include_payload: false,
                use_wave: false,
                skip_metadata: false,
                defer_rerank: false,
                ..Default::default()
            };
            let results = index.search(vec, &empty_filter, &[], &search_params);

            if let Some((_id, dist)) = results.first() {
                assert!(*dist < 1e-4, "Search for inserted vector {i} failed. Dist: {dist}");
            } else {
                 panic!("Inserted vector {i} not found");
            }
        }
    }
}
