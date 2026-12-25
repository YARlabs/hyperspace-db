#[test]
fn create_collection_metadata_carries_quantization_and_size() {
    use super::create_collection_metadata as md;
    assert!(md(None, None).is_empty());
    assert!(md(Some("  "), Some(0)).is_empty());
    assert_eq!(
        md(Some("rabitq4"), Some(5_000_000)),
        vec![
            ("x-quantization-level", "rabitq4".to_string()),
            ("x-expected-vectors", "5000000".to_string())
        ]
    );
    assert_eq!(
        md(None, Some(7)),
        vec![("x-expected-vectors", "7".to_string())]
    );
}

use super::*;

#[test]
fn test_collection_schema_builder_simple() {
    let schema = CollectionSchemaBuilder::simple(801, "cosine");
    assert_eq!(schema.components.len(), 1);
    assert_eq!(schema.components[0].full_dimension, 801);
    assert_eq!(schema.components[0].metric, "cosine");
    assert!(schema.cascade_pipeline.is_empty());
}

#[test]
fn test_collection_schema_builder_mrl() {
    let schema = CollectionSchemaBuilder::mrl(801, "cosine", &[(129, 100), (256, 50)]);
    assert_eq!(schema.components.len(), 1);
    assert_eq!(schema.components[0].full_dimension, 801);
    assert_eq!(schema.cascade_pipeline.len(), 2);
    assert_eq!(schema.cascade_pipeline[0].cutoff_dimension, 129);
    assert_eq!(schema.cascade_pipeline[0].rerank_top_k, 100);
    assert!(schema.cascade_pipeline[0].store_in_ram);
    assert_eq!(schema.cascade_pipeline[1].cutoff_dimension, 256);
    assert_eq!(schema.cascade_pipeline[1].rerank_top_k, 50);
}

#[test]
fn test_collection_schema_builder_custom() {
    let schema = CollectionSchemaBuilder::new()
        .add_component("text", "cosine", 768, 0.7)
        .add_component("code", "l2", 384, 0.3)
        .add_mrl_layer("text", 128, true, 50)
        .build();

    assert_eq!(schema.components.len(), 2);
    assert_eq!(schema.components[0].name, "text");
    assert_eq!(schema.components[0].full_dimension, 768);
    assert_eq!(schema.components[1].name, "code");
    assert_eq!(schema.cascade_pipeline.len(), 1);
    assert_eq!(schema.cascade_pipeline[0].component_name, "text");
    assert_eq!(schema.cascade_pipeline[0].cutoff_dimension, 128);
}

#[test]
fn test_search_options_builder() {
    let opts = SearchOptions::new()
        .collection("my_col")
        .mrl_dimension(129)
        .use_wave(true)
        .restart_factor(0.75)
        .hybrid("search text", 0.5)
        .include_payload(true);

    assert_eq!(opts.collection.as_deref(), Some("my_col"));
    assert_eq!(opts.mrl_dimension, Some(129));
    assert!(opts.use_wave);
    assert_eq!(opts.restart_factor, Some(0.75));
    assert_eq!(opts.hybrid_query.as_deref(), Some("search text"));
    assert_eq!(opts.hybrid_alpha, Some(0.5));
    assert_eq!(opts.include_payload, Some(true));
}

#[test]
fn test_quantization_header_parsing() {
    let levels = [
        "none",
        "medium",
        "medium_plus",
        "turbo",
        "extreme",
        "ternary",
        "rabitq",
        "rabitq4",
        "rabitq2",
        "pq4",
        "pq",
        "opq",
    ];
    for level in levels {
        let parsed: Result<tonic::metadata::MetadataValue<tonic::metadata::Ascii>, _> =
            level.parse();
        assert!(
            parsed.is_ok(),
            "Failed to parse quantization level: {}",
            level
        );
    }
}

#[test]
fn test_verification_result_structure() {
    let res = VerificationResult {
        trust_score: 0.95,
        is_hallucination: false,
        is_valid: true,
        min_distance: 0.12,
        avg_distance: 0.25,
        geodesic_distance: 0.35,
        geodesic_hops: 1,
        cone_satisfied: true,
        details: "Inside causal cone and topological boundary".to_string(),
        resolved_context_ids: vec![42, 101],
    };

    assert!(res.trust_score >= 0.0 && res.trust_score <= 1.0);
    assert!(!res.is_hallucination);
    assert!(res.is_valid);
    assert_eq!(res.resolved_context_ids, vec![42, 101]);
}

#[test]
fn search_options_carry_ef_search() {
    assert_eq!(SearchOptions::new().ef_search, None);
    let o = SearchOptions::new().collection("c").ef_search(256);
    assert_eq!(o.ef_search, Some(256));
    assert_eq!(o.collection.as_deref(), Some("c"));
}
