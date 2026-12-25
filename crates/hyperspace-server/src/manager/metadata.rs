//! The `meta.json` file of a collection.

use crate::storage_util::write_atomic;
use std::fs;
use std::path::Path;

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct CollectionMetadata {
    pub schema: Option<hyperspace_proto::hyperspace::CollectionSchema>,
    pub dimension: Option<u32>,
    pub metric: Option<String>,
    pub quantization: String,
    /// If `true`, this collection was created with the v4 `ShardedCollection` engine.
    /// The shard directories (`shard_0/`, `shard_1/`, …) live inside the collection dir.
    /// Set to `false` (via `#[serde(default)]`) for all legacy v3 collections so that
    /// existing `meta.json` files without this field continue to load correctly.
    #[serde(default)]
    pub sharded: bool,
    #[serde(default)]
    pub encrypted: bool,
    #[serde(default)]
    pub vector_count: usize,
    /// Shard count chosen at creation (v4 engine). `None` in pre-4.2.5 `meta.json`; the
    /// shard directories on disk win either way.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shards: Option<usize>,
}

impl CollectionMetadata {
    pub fn save(&self, dir: &Path) -> std::io::Result<()> {
        let s = serde_json::to_string_pretty(self)?;
        write_atomic(&dir.join("meta.json"), s.as_bytes())
    }

    /// Whether `meta.json` has a vector count, which 4.2.3 introduced.
    pub(crate) fn counts_vectors(dir: &Path) -> bool {
        std::fs::read(dir.join("meta.json"))
            .ok()
            .and_then(|json| serde_json::from_slice::<serde_json::Value>(&json).ok())
            .is_some_and(|meta| meta.get("vector_count").is_some())
    }

    pub fn load(dir: &Path) -> std::io::Result<Self> {
        let s = fs::read_to_string(dir.join("meta.json"))?;
        let meta: Self = serde_json::from_str(&s)?;
        Ok(meta)
    }

    pub fn get_schema(&self) -> hyperspace_proto::hyperspace::CollectionSchema {
        if let Some(schema) = &self.schema {
            schema.clone()
        } else {
            hyperspace_proto::hyperspace::CollectionSchema {
                components: vec![hyperspace_proto::hyperspace::VectorComponent {
                    name: "default".to_string(),
                    metric: self.metric.clone().unwrap_or_else(|| "l2".to_string()),
                    full_dimension: self.dimension.unwrap_or(0),
                    weight: 1.0,
                }],
                cascade_pipeline: vec![],
                encrypted: Some(self.encrypted),
            }
        }
    }

    pub fn dimension(&self) -> usize {
        self.get_schema()
            .components
            .iter()
            .map(|c| c.full_dimension as usize)
            .sum()
    }

    pub fn metric_name(&self) -> String {
        let schema = self.get_schema();
        if schema.components.len() > 1 {
            let has_lorentz = schema.components.iter().any(|c| c.metric == "lorentz");
            let has_euc_or_cos = schema
                .components
                .iter()
                .any(|c| c.metric == "euclidean" || c.metric == "cosine" || c.metric == "l2");
            if has_lorentz && has_euc_or_cos {
                return "hybrid".to_string();
            }
        }
        schema
            .components
            .first()
            .map_or_else(|| "l2".to_string(), |c| c.metric.clone())
    }

    pub fn is_mrl(&self) -> bool {
        self.schema
            .as_ref()
            .map_or(false, |s| !s.cascade_pipeline.is_empty())
    }

    pub fn mrl_cutoff_dimension(&self) -> Option<u32> {
        self.schema
            .as_ref()
            .and_then(|s| s.cascade_pipeline.first())
            .map(|layer| layer.cutoff_dimension)
    }

    pub fn mrl_rerank_top_k(&self) -> Option<u32> {
        self.schema
            .as_ref()
            .and_then(|s| s.cascade_pipeline.first())
            .map(|layer| layer.rerank_top_k)
    }

    /// Hybrid code layout of a collection directory (4.2.5): new hybrid collections keep
    /// the 33-D Lorentz head exact and quantize only the Euclidean tail with a working code
    /// for every level (see [`Self::hybrid_tail_mode`]); collections that already hold data
    /// without the marker keep the pre-4.2.5 mapping, so their stored codes stay readable.
    pub fn quantization_mode_in(
        &self,
        col_dir: &std::path::Path,
    ) -> hyperspace_core::QuantizationMode {
        let Some(v2) = self.hybrid_tail_mode() else {
            return self.quantization_mode();
        };
        let marker = col_dir.join(HYBRID_CODES_MARKER);
        if marker.exists() {
            return v2;
        }
        if dir_has_data(col_dir) {
            return self.quantization_mode();
        }
        match std::fs::write(&marker, "2") {
            Ok(()) => v2,
            Err(_) => self.quantization_mode(),
        }
    }

    /// Mode of a new hybrid collection (`dimension > 33`): the 33-D Lorentz head stays exact
    /// `f32` and the Euclidean tail gets a code of the requested size class. The pre-4.2.5
    /// levels quantized the head too, or only worked at 801-D (recall@10 on 33 + 768-D:
    /// `turbo` 62.6%, `ternary` 70.5%, `pq` 63.4%, `extreme` at other widths 0.1%,
    /// `medium` at other widths 4.2%); the tail codes reach 84–99.8% single pass and 100%
    /// with the default rerank, with 3–6× faster distances.
    pub fn hybrid_tail_mode(&self) -> Option<hyperspace_core::QuantizationMode> {
        use hyperspace_core::QuantizationMode as Q;
        if self.metric_name() != "hybrid" || self.dimension() <= 33 {
            return None;
        }
        Some(match self.quantization.as_str() {
            "none" => Q::None,
            // 4-bit class: 524 B per 33 + 768-D vector.
            "rabitq4" | "turbo" | "turboquant" | "medium_plus" => Q::RaBitQ4,
            // ~2-bit class: 332 B.
            "rabitq2" | "ternary" | "bitnet" => Q::RaBitQ2,
            // 1-bit class: 236 B.
            "rabitq" | "extreme" | "binary" => Q::RaBitQ,
            // Product quantization: PQ4 fast-scan of the tail, 228 B.
            "pq4"
            | "pq_fastscan"
            | "pq"
            | "product_quantization"
            | "opq"
            | "optimized_product_quantization" => Q::PQ4,
            // medium / scalar: exact head + int8 tail with a per-vector scale (904 B).
            _ => Q::AsymmetricHybrid801,
        })
    }

    pub fn quantization_mode(&self) -> hyperspace_core::QuantizationMode {
        let metric = self.metric_name();
        let dim = self.dimension();
        match self.quantization.as_str() {
            "none" => hyperspace_core::QuantizationMode::None,
            "extreme" | "binary" => {
                if metric == "hybrid" && dim == 801 {
                    hyperspace_core::QuantizationMode::AsymmetricHybridExtreme
                } else {
                    hyperspace_core::QuantizationMode::Binary
                }
            }
            "turbo" | "turboquant" => hyperspace_core::QuantizationMode::Turbo,
            "ternary" | "bitnet" => hyperspace_core::QuantizationMode::Ternary,
            "pq" | "product_quantization" => hyperspace_core::QuantizationMode::ProductQuantization,
            // RaBitQ / PQ4 estimate Euclidean geometry; other metrics fall back to ScalarI8.
            "rabitq" if matches!(metric.as_str(), "l2" | "cosine") => {
                hyperspace_core::QuantizationMode::RaBitQ
            }
            "rabitq4" if matches!(metric.as_str(), "l2" | "cosine") => {
                hyperspace_core::QuantizationMode::RaBitQ4
            }
            "rabitq2" if matches!(metric.as_str(), "l2" | "cosine") => {
                hyperspace_core::QuantizationMode::RaBitQ2
            }
            "pq4" | "pq_fastscan" if matches!(metric.as_str(), "l2" | "cosine") => {
                hyperspace_core::QuantizationMode::PQ4
            }
            "opq" | "optimized_product_quantization" => hyperspace_core::QuantizationMode::OPQ,
            "medium_plus" => {
                if metric == "hybrid" && dim == 801 {
                    hyperspace_core::QuantizationMode::AsymmetricHybridLowBit
                } else {
                    hyperspace_core::QuantizationMode::ScalarI4
                }
            }
            // "medium" (and legacy "scalar", "asymmetric_hybrid_801"):
            // Auto-select AsymmetricHybrid801 when the collection is Hybrid+dim=801,
            // otherwise use ScalarI8. This prevents:
            //   - ScalarI8 corrupting Lorentz time coordinates in hybrid vecs (quality loss)
            //   - AsymmetricHybrid801 panicking on non-801-dim collections
            _ => {
                if metric == "hybrid" && dim == 801 {
                    hyperspace_core::QuantizationMode::AsymmetricHybrid801
                } else {
                    hyperspace_core::QuantizationMode::ScalarI8
                }
            }
        }
    }
}

/// Marker of a hybrid collection created with the 4.2.5 head / tail code layout.
pub(super) const HYBRID_CODES_MARKER: &str = "hybrid_codes.v2";

/// Whether a collection directory already holds vectors (any non-empty file other than
/// its metadata, up to two levels deep: shard directories included).
pub(super) fn dir_has_data(dir: &std::path::Path) -> bool {
    fn walk(dir: &std::path::Path, depth: usize) -> bool {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return false;
        };
        entries.flatten().any(|e| {
            let path = e.path();
            if path.is_dir() {
                depth > 0 && walk(&path, depth - 1)
            } else {
                path.file_name().is_some_and(|n| n != "meta.json")
                    && e.metadata().is_ok_and(|m| m.len() > 0)
            }
        })
    }
    walk(dir, 2)
}
