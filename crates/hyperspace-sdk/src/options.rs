//! Options of requests and of new collections.

use hyperspace_proto::hyperspace::CollectionSchema;

/// Options for configuring vector search requests across single and batch searches.
#[derive(Debug, Clone, Default)]
pub struct SearchOptions {
    /// Name of the target collection.
    pub collection: Option<String>,
    /// MRL cutoff dimension for early cascade truncation (e.g. 64, 128, 256).
    pub mrl_dimension: Option<u32>,
    /// Whether to use Wasserstein distance metric.
    pub use_wasserstein: bool,
    /// Weights for multi-component vectors.
    pub component_weights: std::collections::HashMap<String, f32>,
    /// Whether to activate diffusive wave graph search traversal.
    pub use_wave: bool,
    /// Restart factor for wave exploration.
    pub restart_factor: Option<f32>,
    /// Exact key-value metadata equality filters.
    pub filter: std::collections::HashMap<String, String>,
    /// Advanced structured filters (Range, InCone, InBox, InBall, And, Or, Not, Prefix).
    pub filters: Vec<hyperspace_proto::hyperspace::Filter>,
    /// Optional hybrid text query for BM25 fusion.
    pub hybrid_query: Option<String>,
    /// With the fusion method `weighted`: share of the vector score (1.0 = vector only, 0.0 = BM25
    /// only, default 0.5). With `rrf` (the default method): the rank constant k (default 60).
    pub hybrid_alpha: Option<f32>,
    /// Options for BM25 lexical ranking.
    pub bm25_options: Option<hyperspace_proto::hyperspace::Bm25Options>,
    /// Whether to include sidecar stored payloads in search results.
    pub include_payload: Option<bool>,
    /// Per-request HNSW beam width (server >= 4.2.5); `None` = collection default.
    pub ef_search: Option<u32>,
    /// Also return the points that your edges connect to the hits within this many steps.
    pub graph_depth: Option<u32>,
    /// At most this many connected points (server default: 50).
    pub graph_limit: Option<u32>,
}

impl SearchOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn collection(mut self, c: impl Into<String>) -> Self {
        self.collection = Some(c.into());
        self
    }

    pub fn mrl_dimension(mut self, dim: u32) -> Self {
        self.mrl_dimension = Some(dim);
        self
    }

    pub fn use_wasserstein(mut self, val: bool) -> Self {
        self.use_wasserstein = val;
        self
    }

    pub fn component_weights(mut self, weights: std::collections::HashMap<String, f32>) -> Self {
        self.component_weights = weights;
        self
    }

    pub fn use_wave(mut self, val: bool) -> Self {
        self.use_wave = val;
        self
    }

    pub fn restart_factor(mut self, rf: f32) -> Self {
        self.restart_factor = Some(rf);
        self
    }

    pub fn filter(mut self, filter: std::collections::HashMap<String, String>) -> Self {
        self.filter = filter;
        self
    }

    pub fn filters(mut self, filters: Vec<hyperspace_proto::hyperspace::Filter>) -> Self {
        self.filters = filters;
        self
    }

    pub fn hybrid(mut self, query: impl Into<String>, alpha: f32) -> Self {
        self.hybrid_query = Some(query.into());
        self.hybrid_alpha = Some(alpha);
        self
    }

    pub fn bm25_options(mut self, opts: hyperspace_proto::hyperspace::Bm25Options) -> Self {
        self.bm25_options = Some(opts);
        self
    }

    /// Per-request HNSW beam width (server >= 4.2.5). Larger = higher recall, slower.
    #[must_use]
    pub fn ef_search(mut self, ef: u32) -> Self {
        self.ef_search = Some(ef);
        self
    }

    /// Also return the points that your edges connect to the hits within `depth` steps (at most
    /// 5), after the `top_k` hits, and at most `limit` of them.
    #[must_use]
    pub fn graph(mut self, depth: u32, limit: u32) -> Self {
        self.graph_depth = Some(depth);
        self.graph_limit = Some(limit);
        self
    }

    pub fn include_payload(mut self, inc: bool) -> Self {
        self.include_payload = Some(inc);
        self
    }
}

/// Helper builder to construct [`CollectionSchema`] instances including MRL cascade pipelines.
#[derive(Debug, Clone, Default)]
pub struct CollectionSchemaBuilder {
    pub(crate) components: Vec<hyperspace_proto::hyperspace::VectorComponent>,
    pub(crate) cascade_pipeline: Vec<hyperspace_proto::hyperspace::MrlLayer>,
}

impl CollectionSchemaBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Single component collection without MRL cascade (e.g. 768D Cosine).
    pub fn simple(full_dimension: u32, metric: impl Into<String>) -> CollectionSchema {
        CollectionSchema {
            components: vec![hyperspace_proto::hyperspace::VectorComponent {
                name: "default".to_string(),
                metric: metric.into(),
                full_dimension,
                weight: 1.0,
            }],
            cascade_pipeline: vec![],
            encrypted: Some(false),
        }
    }

    /// Single component with MRL cascade layers (e.g. 801D with 129D cutoff, top-k 100 reranking).
    pub fn mrl(
        full_dimension: u32,
        metric: impl Into<String>,
        mrl_cutoffs: &[(u32, u32)], // (cutoff_dimension, rerank_top_k)
    ) -> CollectionSchema {
        let cascade_pipeline = mrl_cutoffs
            .iter()
            .map(|&(cutoff, rerank)| hyperspace_proto::hyperspace::MrlLayer {
                component_name: "default".to_string(),
                cutoff_dimension: cutoff,
                store_in_ram: true,
                rerank_top_k: rerank,
            })
            .collect();

        CollectionSchema {
            components: vec![hyperspace_proto::hyperspace::VectorComponent {
                name: "default".to_string(),
                metric: metric.into(),
                full_dimension,
                weight: 1.0,
            }],
            cascade_pipeline,
            encrypted: Some(false),
        }
    }

    pub fn add_component(
        mut self,
        name: impl Into<String>,
        metric: impl Into<String>,
        full_dimension: u32,
        weight: f32,
    ) -> Self {
        self.components
            .push(hyperspace_proto::hyperspace::VectorComponent {
                name: name.into(),
                metric: metric.into(),
                full_dimension,
                weight,
            });
        self
    }

    pub fn add_mrl_layer(
        mut self,
        component_name: impl Into<String>,
        cutoff_dimension: u32,
        store_in_ram: bool,
        rerank_top_k: u32,
    ) -> Self {
        self.cascade_pipeline
            .push(hyperspace_proto::hyperspace::MrlLayer {
                component_name: component_name.into(),
                cutoff_dimension,
                store_in_ram,
                rerank_top_k,
            });
        self
    }

    pub fn build(self) -> CollectionSchema {
        CollectionSchema {
            components: self.components,
            cascade_pipeline: self.cascade_pipeline,
            encrypted: Some(false),
        }
    }
}

/// gRPC metadata of a `CreateCollection` call: `x-quantization-level` and
/// `x-expected-vectors` (empty / zero values are omitted).
#[must_use]
pub fn create_collection_metadata(
    quantization: Option<&str>,
    expected_vectors: Option<u64>,
) -> Vec<(&'static str, String)> {
    let mut md = Vec::new();
    if let Some(q) = quantization.map(str::trim).filter(|q| !q.is_empty()) {
        md.push(("x-quantization-level", q.to_string()));
    }
    if let Some(n) = expected_vectors.filter(|&n| n > 0) {
        md.push(("x-expected-vectors", n.to_string()));
    }
    md
}
