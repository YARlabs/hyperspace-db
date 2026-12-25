//! Conversions between protocol messages and engine types.

#[allow(clippy::wildcard_imports)] // one module, split over files
use super::*;

/// `HS_SERVER_WAVE_SEARCH_ENABLED`, read once (env access takes a process-wide lock).
pub(super) fn server_wave_search_enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| {
        std::env::var("HS_SERVER_WAVE_SEARCH_ENABLED")
            .is_ok_and(|v| matches!(v.to_lowercase().as_str(), "1" | "true" | "yes" | "on"))
    })
}

pub(super) fn search_batch_inner_concurrency() -> usize {
    static INNER_CONCURRENCY: OnceLock<usize> = OnceLock::new();
    *INNER_CONCURRENCY.get_or_init(|| {
        std::env::var("HS_SEARCH_BATCH_INNER_CONCURRENCY")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .filter(|v| *v > 0)
            .unwrap_or(1)
            .min(128)
    })
}

pub(super) fn range_bounds_f64(
    r: &hyperspace_proto::hyperspace::Range,
) -> (Option<f64>, Option<f64>) {
    let gte = r.gte_f64.or(r.gte.map(|v| v as f64));
    let lte = r.lte_f64.or(r.lte.map(|v| v as f64));
    (gte, lte)
}

pub(super) fn parse_bm25_options(
    opts: &hyperspace_proto::hyperspace::Bm25Options,
) -> hyperspace_core::bm25::Bm25Params {
    let mut params = hyperspace_core::bm25::Bm25Params::default();
    if let Some(m) = &opts.method {
        params.method = match m.to_lowercase().as_str() {
            "robertson" => hyperspace_core::bm25::Bm25Method::Robertson,
            "lucene" => hyperspace_core::bm25::Bm25Method::Lucene,
            "atire" => hyperspace_core::bm25::Bm25Method::Atire,
            "bm25l" => hyperspace_core::bm25::Bm25Method::Bm25l,
            _ => hyperspace_core::bm25::Bm25Method::Bm25Plus,
        };
    }
    if let Some(k1) = opts.k1 {
        params.k1 = k1;
    }
    if let Some(b) = opts.b {
        params.b = b;
    }
    if let Some(delta) = opts.delta {
        params.delta = delta;
    }
    if let Some(lang) = &opts.language {
        params.language.clone_from(lang);
    }
    if let Some(ngrams) = opts.ngrams {
        params.ngrams = ngrams as u8;
    }
    params
}

/// Convert a slice of proto `Filter` messages to `FilterExpr` values.
/// Handles basic conditions and recursive logical combinators (And/Or/Not).
pub(super) fn proto_filter_to_expr(f: Filter) -> Option<hyperspace_core::FilterExpr> {
    use hyperspace_proto::hyperspace::filter::Condition;
    match f.condition? {
        Condition::Match(m) => Some(hyperspace_core::FilterExpr::Match {
            key: m.key,
            value: m.value,
        }),
        Condition::Prefix(p) => Some(hyperspace_core::FilterExpr::Prefix {
            key: p.key,
            prefix: p.prefix,
        }),
        Condition::Range(r) => {
            let (gte, lte) = range_bounds_f64(&r);
            Some(hyperspace_core::FilterExpr::Range {
                key: r.key,
                gte,
                lte,
            })
        }
        Condition::InCone(c) => Some(hyperspace_core::FilterExpr::InCone {
            axes: c.axes,
            apertures: c.apertures,
            cen: c.cen,
        }),
        Condition::InBox(b) => Some(hyperspace_core::FilterExpr::InBox {
            min_bounds: b.min_bounds,
            max_bounds: b.max_bounds,
        }),
        Condition::InBall(b) => Some(hyperspace_core::FilterExpr::InBall {
            center: b.center,
            radius: b.radius,
        }),
        Condition::AndOp(and) => {
            let conds: Vec<_> = and
                .conditions
                .into_iter()
                .filter_map(proto_filter_to_expr)
                .collect();
            if conds.is_empty() {
                None
            } else {
                Some(hyperspace_core::FilterExpr::And(conds))
            }
        }
        Condition::OrOp(or) => {
            let conds: Vec<_> = or
                .conditions
                .into_iter()
                .filter_map(proto_filter_to_expr)
                .collect();
            if conds.is_empty() {
                None
            } else {
                Some(hyperspace_core::FilterExpr::Or(conds))
            }
        }
        Condition::NotOp(not) => {
            let inner = proto_filter_to_expr(*not.condition?)?;
            Some(hyperspace_core::FilterExpr::Not(Box::new(inner)))
        }
    }
}

pub(super) fn parse_complex_filters(filters: &[Filter]) -> Vec<hyperspace_core::FilterExpr> {
    filters
        .iter()
        .cloned()
        .filter_map(proto_filter_to_expr)
        .collect()
}

/// `x-quantization-level` and `x-expected-vectors` metadata of a `CreateCollection` call.
pub(crate) fn create_collection_hints(
    md: &tonic::metadata::MetadataMap,
) -> (Option<String>, Option<u64>) {
    let text = |k: &str| {
        md.get(k)
            .and_then(|v| v.to_str().ok())
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(str::to_string)
    };
    (
        text("x-quantization-level"),
        text("x-expected-vectors").and_then(|v| v.parse::<u64>().ok()),
    )
}

pub(crate) fn build_filters(
    mut req: SearchRequest,
) -> (
    String,
    Vec<f64>,
    std::collections::HashMap<String, String>,
    Vec<hyperspace_core::FilterExpr>,
    hyperspace_core::SearchParams,
) {
    req.normalize_vector();
    let col_name = if req.collection.is_empty() {
        "default".to_string()
    } else {
        req.collection
    };

    let exact_filter = req.filter.into_iter().collect();
    let complex_filters = parse_complex_filters(&req.filters);

    let params = hyperspace_core::SearchParams {
        top_k: req.top_k as usize,
        ef_search: hyperspace_core::request_ef_search(req.ef_search.map(|v| v as usize)),
        hybrid_query: req.hybrid_query,
        hybrid_alpha: req.hybrid_alpha,
        component_weights: (!req.component_weights.is_empty())
            .then(|| req.component_weights.clone()),
        use_wasserstein: req.use_wasserstein,
        bm25_options: req.bm25_options.as_ref().map(parse_bm25_options),
        fusion_method: req.bm25_options.and_then(|opts| opts.fusion_method),
        mrl_dimension: req.mrl_dimension.map(|d| d as usize),
        // Sidecar Payload Storage (v3.2): opt-in lazy disk I/O
        include_payload: req.include_payload,
        use_wave: req.use_wave,
        skip_metadata: false,
        defer_rerank: false,
        graph_depth: req.graph_depth.unwrap_or(0) as usize,
        graph_limit: req.graph_limit.unwrap_or(0) as usize,
    };

    (col_name, req.vector, exact_filter, complex_filters, params)
}

pub(super) const TYPED_META_PREFIX: &str = "__hs_typed__";

pub(super) fn metadata_value_to_shadow_json(v: &MetadataValue) -> Option<String> {
    match &v.kind {
        Some(metadata_value::Kind::StringValue(x)) => {
            Some(serde_json::json!({"t":"s","v":x}).to_string())
        }
        Some(metadata_value::Kind::IntValue(x)) => {
            Some(serde_json::json!({"t":"i","v":x}).to_string())
        }
        Some(metadata_value::Kind::DoubleValue(x)) => {
            Some(serde_json::json!({"t":"f","v":x}).to_string())
        }
        Some(metadata_value::Kind::BoolValue(x)) => {
            Some(serde_json::json!({"t":"b","v":x}).to_string())
        }
        None => None,
    }
}

pub(super) fn shadow_json_to_metadata_value(s: &str) -> Option<MetadataValue> {
    let json: serde_json::Value = serde_json::from_str(s).ok()?;
    let kind = json.get("t")?.as_str()?;
    let value = json.get("v")?;
    let out = match kind {
        "s" => MetadataValue {
            kind: Some(metadata_value::Kind::StringValue(
                value.as_str()?.to_string(),
            )),
        },
        "i" => MetadataValue {
            kind: Some(metadata_value::Kind::IntValue(value.as_i64()?)),
        },
        "f" => MetadataValue {
            kind: Some(metadata_value::Kind::DoubleValue(value.as_f64()?)),
        },
        "b" => MetadataValue {
            kind: Some(metadata_value::Kind::BoolValue(value.as_bool()?)),
        },
        _ => return None,
    };
    Some(out)
}

pub(super) fn merge_metadata(
    mut base: std::collections::HashMap<String, String>,
    typed: std::collections::HashMap<String, MetadataValue>,
) -> std::collections::HashMap<String, String> {
    for (key, value) in typed {
        if let Some(shadow) = metadata_value_to_shadow_json(&value) {
            base.insert(format!("{TYPED_META_PREFIX}{key}"), shadow);
        }
        match value.kind {
            Some(metadata_value::Kind::StringValue(v)) => {
                base.insert(key, v);
            }
            Some(metadata_value::Kind::IntValue(v)) => {
                base.insert(key, v.to_string());
            }
            Some(metadata_value::Kind::DoubleValue(v)) => {
                base.insert(key, v.to_string());
            }
            Some(metadata_value::Kind::BoolValue(v)) => {
                base.insert(key, v.to_string());
            }
            None => {}
        }
    }
    base
}

pub(super) fn strip_internal_metadata(
    metadata: &std::collections::HashMap<String, String>,
) -> std::collections::HashMap<String, String> {
    metadata
        .iter()
        .filter(|(k, _)| !k.starts_with(TYPED_META_PREFIX))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

pub(super) fn extract_typed_metadata(
    metadata: &std::collections::HashMap<String, String>,
) -> std::collections::HashMap<String, MetadataValue> {
    let mut typed = std::collections::HashMap::new();
    for (k, v) in metadata {
        if let Some(raw_key) = k.strip_prefix(TYPED_META_PREFIX) {
            if let Some(parsed) = shadow_json_to_metadata_value(v) {
                typed.insert(raw_key.to_string(), parsed);
            }
        }
    }
    typed
}

/// A stored point as clients see it: without the internal keys that hold typed values.
pub(super) fn point_data(
    id: u32,
    vector: Vec<f64>,
    metadata: &HashMap<String, String>,
) -> VectorData {
    VectorData {
        vector_f32: Vec::new(),
        id,
        vector,
        typed_metadata: extract_typed_metadata(metadata),
        metadata: strip_internal_metadata(metadata),
    }
}

pub(super) fn build_graph_node(
    col: &Arc<dyn hyperspace_core::Collection>,
    id: u32,
    layer: usize,
) -> GraphNode {
    let metadata = col.metadata_by_id(id);
    let typed_metadata = extract_typed_metadata(&metadata);
    let plain_metadata = strip_internal_metadata(&metadata);
    let neighbors = col
        .graph_neighbors(id, layer, usize::MAX)
        .unwrap_or_default();

    let metric_name = col.metric_name();
    let edge_type = if metric_name.contains("lorentz") {
        2i32 // HIERARCHY
    } else {
        i32::from(metric_name.contains("l2") || metric_name.contains("cosine")) // 1=SIMILARITY, 0=UNKNOWN
    };
    let edge_types = vec![edge_type; neighbors.len()];

    GraphNode {
        id,
        layer: layer as u32,
        neighbors,
        metadata: plain_metadata,
        typed_metadata,
        edge_types,
    }
}

pub(super) fn matches_filter_exprs(
    metadata: &std::collections::HashMap<String, String>,
    exact_filter: &std::collections::HashMap<String, String>,
    complex_filters: &[hyperspace_core::FilterExpr],
) -> bool {
    let meta_numeric = |key: &str| -> Option<f64> {
        if let Some(raw) = metadata.get(key) {
            return raw.parse::<f64>().ok();
        }
        let typed_key = format!("{TYPED_META_PREFIX}{key}");
        let raw_typed = metadata.get(&typed_key)?;
        let parsed = serde_json::from_str::<serde_json::Value>(raw_typed).ok()?;
        parsed.get("v")?.as_f64()
    };

    for (k, v) in exact_filter {
        match metadata.get(k) {
            Some(actual) if actual == v => {}
            _ => return false,
        }
    }

    for expr in complex_filters {
        match expr {
            hyperspace_core::FilterExpr::Match { key, value } => match metadata.get(key) {
                Some(actual) if actual == value => {}
                _ => return false,
            },
            hyperspace_core::FilterExpr::Prefix { key, prefix } => match metadata.get(key) {
                Some(actual) if actual.starts_with(prefix) => {}
                _ => return false,
            },
            hyperspace_core::FilterExpr::Range { key, gte, lte } => {
                let Some(num) = meta_numeric(key) else {
                    return false;
                };
                if let Some(min) = gte {
                    if num < *min {
                        return false;
                    }
                }
                if let Some(max) = lte {
                    if num > *max {
                        return false;
                    }
                }
            }
            hyperspace_core::FilterExpr::InCone { .. }
            | hyperspace_core::FilterExpr::InBox { .. }
            | hyperspace_core::FilterExpr::InBall { .. } => {
                // Vector-based filters are evaluated during search index traversal,
                // so we can't evaluate them purely on metadata. We assume match here.
            }
            hyperspace_core::FilterExpr::And(conds) => {
                let empty_exact = std::collections::HashMap::new();
                if !conds
                    .iter()
                    .all(|c| matches_filter_exprs(metadata, &empty_exact, std::slice::from_ref(c)))
                {
                    return false;
                }
            }
            hyperspace_core::FilterExpr::Or(conds) => {
                let empty_exact = std::collections::HashMap::new();
                if !conds
                    .iter()
                    .any(|c| matches_filter_exprs(metadata, &empty_exact, std::slice::from_ref(c)))
                {
                    return false;
                }
            }
            hyperspace_core::FilterExpr::Not(cond) => {
                let empty_exact = std::collections::HashMap::new();
                if matches_filter_exprs(metadata, &empty_exact, std::slice::from_ref(cond)) {
                    return false;
                }
            }
        }
    }
    true
}

pub(super) fn parse_graph_filters(
    exact_filter: std::collections::HashMap<String, String>,
    filters: Vec<Filter>,
) -> (
    std::collections::HashMap<String, String>,
    Vec<hyperspace_core::FilterExpr>,
) {
    let mut complex_filters = Vec::new();
    for f in filters {
        if let Some(cond) = f.condition {
            match cond {
                hyperspace_proto::hyperspace::filter::Condition::Match(m) => {
                    complex_filters.push(hyperspace_core::FilterExpr::Match {
                        key: m.key,
                        value: m.value,
                    });
                }
                hyperspace_proto::hyperspace::filter::Condition::Prefix(p) => {
                    complex_filters.push(hyperspace_core::FilterExpr::Prefix {
                        key: p.key,
                        prefix: p.prefix,
                    });
                }
                hyperspace_proto::hyperspace::filter::Condition::Range(r) => {
                    let (gte, lte) = range_bounds_f64(&r);
                    complex_filters.push(hyperspace_core::FilterExpr::Range {
                        key: r.key,
                        gte,
                        lte,
                    });
                }
                hyperspace_proto::hyperspace::filter::Condition::InCone(c) => {
                    complex_filters.push(hyperspace_core::FilterExpr::InCone {
                        axes: c.axes,
                        apertures: c.apertures,
                        cen: c.cen,
                    });
                }
                hyperspace_proto::hyperspace::filter::Condition::InBox(b) => {
                    complex_filters.push(hyperspace_core::FilterExpr::InBox {
                        min_bounds: b.min_bounds,
                        max_bounds: b.max_bounds,
                    });
                }
                hyperspace_proto::hyperspace::filter::Condition::InBall(b) => {
                    complex_filters.push(hyperspace_core::FilterExpr::InBall {
                        center: b.center,
                        radius: b.radius,
                    });
                }
                // Delegate logical combinators to the shared parser
                cond => {
                    let f = Filter {
                        condition: Some(cond),
                    };
                    if let Some(expr) = proto_filter_to_expr(f) {
                        complex_filters.push(expr);
                    }
                }
            }
        }
    }
    (exact_filter, complex_filters)
}

#[allow(clippy::result_large_err)]
pub(super) fn parse_vacuum_filter(
    filter: Option<hyperspace_proto::hyperspace::VacuumFilterQuery>,
) -> Result<Option<hyperspace_core::VacuumFilterQuery>, Status> {
    let Some(filter) = filter else {
        return Ok(None);
    };
    let op = if filter.op.eq_ignore_ascii_case("lt") {
        hyperspace_core::VacuumFilterOp::Lt
    } else if filter.op.eq_ignore_ascii_case("lte") {
        hyperspace_core::VacuumFilterOp::Lte
    } else if filter.op.eq_ignore_ascii_case("gt") {
        hyperspace_core::VacuumFilterOp::Gt
    } else if filter.op.eq_ignore_ascii_case("gte") {
        hyperspace_core::VacuumFilterOp::Gte
    } else if filter.op.eq_ignore_ascii_case("eq") {
        hyperspace_core::VacuumFilterOp::Eq
    } else if filter.op.eq_ignore_ascii_case("ne") {
        hyperspace_core::VacuumFilterOp::Ne
    } else {
        return Err(Status::invalid_argument(format!(
            "Unsupported vacuum filter op '{}', use lt/lte/gt/gte/eq/ne",
            filter.op
        )));
    };
    Ok(Some(hyperspace_core::VacuumFilterQuery {
        key: filter.key,
        op,
        value: filter.value,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn points_show_typed_values_and_no_internal_keys() {
        let stored = HashMap::from([
            ("p".to_string(), "7".to_string()),
            (
                "__hs_typed__p".to_string(),
                r#"{"t":"i","v":7}"#.to_string(),
            ),
        ]);
        let point = point_data(1, vec![0.0], &stored);
        assert_eq!(point.metadata, HashMap::from([("p".into(), "7".into())]));
        assert_eq!(
            point.typed_metadata["p"].kind,
            Some(hyperspace_proto::hyperspace::metadata_value::Kind::IntValue(7))
        );
    }
}
