//! Status, metrics and usage reports.

#[allow(clippy::wildcard_imports)] // one module, split over files
use super::*;

/// Startup arguments the dashboard shows.
#[derive(Clone, Copy)]
pub struct ServerInfo {
    pub grpc_port: u16,
    pub replication_allowed: bool,
}

pub static SERVER_INFO: std::sync::OnceLock<ServerInfo> = std::sync::OnceLock::new();

pub(super) async fn get_status(
    State((_, start_time, embedding)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
) -> Json<serde_json::Value> {
    let dim = std::env::var("HS_DIMENSION").unwrap_or("1024".to_string());
    let metric = std::env::var("HS_METRIC")
        .or_else(|_| std::env::var("HS_DISTANCE_METRIC"))
        .unwrap_or("poincare".to_string());
    let quantization = std::env::var("HS_QUANTIZATION_LEVEL").unwrap_or("medium".to_string());
    let uptime_secs = start_time.elapsed().as_secs();
    let uptime_str = if uptime_secs < 60 {
        format!("{uptime_secs}s")
    } else if uptime_secs < 3600 {
        format!("{}m {}s", uptime_secs / 60, uptime_secs % 60)
    } else {
        format!("{}h {}m", uptime_secs / 3600, (uptime_secs % 3600) / 60)
    };

    Json(serde_json::json!({
        "status": "ONLINE",
        "version": env!("CARGO_PKG_VERSION"),
        "uptime": uptime_str,
        "audit_level": crate::audit_log::level_name(),
        "grpc_port": SERVER_INFO.get().map(|i| i.grpc_port),
        "user": { "id": ctx.user_id, "role": ctx.role.as_str() },
        "config": {
            "dimension": dim,
            "metric": metric,
            "quantization": quantization,
            "mode": std::env::var("HS_MODE").unwrap_or("performance".to_string()),
            "max_ram_gb": std::env::var("HS_MAX_RAM_GB").unwrap_or("0".to_string()),
        },
        "engine": engine_tunables(),
        "quantization_modes": quantization_catalog(),
        "embedding": embedding.as_ref()
    }))
}

/// Process-level engine tunables (env-driven, read at startup) shown by the dashboard.
pub(super) fn engine_tunables() -> serde_json::Value {
    let env = |k: &str, default: &str| std::env::var(k).unwrap_or_else(|_| default.to_string());
    serde_json::json!({
        "hnsw_m": env("HS_HNSW_M", "16"),
        "hnsw_ef_construct": env("HS_HNSW_EF_CONSTRUCT", "100"),
        "hnsw_ef_search": env("HS_HNSW_EF_SEARCH", "100"),
        "hnsw_alpha": env("HS_HNSW_ALPHA", "1.0"),
        "filter_acorn": env("HS_FILTER_ACORN", "true"),
        "filter_bruteforce_threshold": env("HS_FILTER_BRUTEFORCE_THRESHOLD", "auto"),
        "search_patience": env("HS_SEARCH_PATIENCE", "0"),
        "repair_delete_threshold": env("HS_REPAIR_DELETE_THRESHOLD", "auto (max(256, 5%))"),
        "rerank_enabled": env("HS_RERANK_ENABLED", "true"),
        "rerank_oversample": env("HS_RERANK_OVERSAMPLE", "4"),
        "storage_float32": env("HS_STORAGE_FLOAT32", "true"),
        "chunk_cache_size": env("HS_CHUNK_CACHE_SIZE", "64"),
        "mmap_willneed": env("HS_MMAP_WILLNEED", "false"),
        "mmap_hugepages": env("HS_MMAP_HUGEPAGES", "false"),
        "wal_sync_mode": env("HYPERSPACE_WAL_SYNC_MODE", "async"),
        "wal_batch_interval_ms": env("HYPERSPACE_WAL_BATCH_INTERVAL", "100"),
        "simd_backend": hyperspace_core::simd::backend().name(),
    })
}

/// Supported quantization levels (value accepted by `quantization` on collection create).
pub(super) fn quantization_catalog() -> serde_json::Value {
    serde_json::json!([
        {"value": "none", "label": "None", "bits": 32, "bytes_per_dim": 4.0, "metrics": ["l2", "cosine", "poincare", "lorentz", "hybrid"], "calibration": false,
         "description": "Full precision (f32 storage, f64 legacy)"},
        {"value": "medium", "label": "Medium (ScalarI8)", "bits": 8, "bytes_per_dim": 1.0, "metrics": ["l2", "cosine", "poincare", "lorentz", "hybrid"], "calibration": false,
         "description": "8-bit scalar (AsymmetricHybrid801 for 801-D hybrid)"},
        {"value": "medium_plus", "label": "Medium Plus (ScalarI4)", "bits": 4, "bytes_per_dim": 0.75, "metrics": ["l2", "cosine", "poincare", "lorentz", "hybrid"], "calibration": false,
         "description": "4-bit block-wise scalar"},
        {"value": "turbo", "label": "Turbo", "bits": 4, "bytes_per_dim": 0.5, "metrics": ["l2", "cosine", "hybrid"], "calibration": false,
         "description": "4-bit Lloyd-Max spherical with FWHT rotation"},
        {"value": "ternary", "label": "Ternary (BitNet 1.58)", "bits": 2, "bytes_per_dim": 0.25, "metrics": ["l2", "cosine", "poincare", "lorentz", "hybrid"], "calibration": false,
         "description": "{-1, 0, +1} dual bitmask with SIMD popcount"},
        {"value": "pq4", "label": "PQ4 Fast-Scan", "bits": 1, "bytes_per_dim": 0.125, "metrics": ["l2", "cosine", "hybrid"], "calibration": true,
         "description": "4-bit PQ over 4-D sub-spaces, L1-resident u8 LUT"},
        {"value": "rabitq", "label": "RaBitQ", "bits": 1, "bytes_per_dim": 0.125, "metrics": ["l2", "cosine", "hybrid"], "calibration": true,
         "description": "1-bit code + unbiased estimator (popcount bit-planes)"},
        {"value": "rabitq4", "label": "RaBitQ 4-bit", "bits": 4, "bytes_per_dim": 0.5, "metrics": ["l2", "cosine", "hybrid"], "calibration": true,
         "description": "Extended RaBitQ: 4-bit grid code + unbiased estimator (int8 SDOT kernel)"},
        {"value": "rabitq2", "label": "RaBitQ 2-bit", "bits": 2, "bytes_per_dim": 0.25, "metrics": ["l2", "cosine", "hybrid"], "calibration": true,
         "description": "Extended RaBitQ: 2-bit grid code + unbiased estimator (int8 SDOT kernel)"},
        {"value": "extreme", "label": "Extreme (Binary)", "bits": 1, "bytes_per_dim": 0.125, "metrics": ["l2", "cosine", "poincare", "lorentz", "hybrid"], "calibration": false,
         "description": "1-bit sign code with ADC"},
        {"value": "opq", "label": "Optimized PQ", "bits": 0, "bytes_per_dim": 0.0625, "metrics": ["l2", "cosine"], "calibration": true,
         "description": "8-bit PQ (16-D sub-spaces) with FWHT rotation"},
        {"value": "pq", "label": "Product Quantization", "bits": 0, "bytes_per_dim": 0.0625, "metrics": ["l2", "cosine"], "calibration": true,
         "description": "8-bit PQ (16-D sub-spaces)"}
    ])
}

pub(super) async fn get_metrics(
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
) -> impl IntoResponse {
    if ctx.is_admin && ctx.user_id == "default_admin" {
        // --- Full Administrative Metrics ---
        let total_vecs = manager.total_vector_count();
        let disk_usage_bytes = data_dir_usage();
        let disk_usage_mb = (disk_usage_bytes as f64 / 1_048_576.0).round() as u64;

        let sys = manager.system.lock();
        let current_pid = Pid::from_u32(std::process::id());
        let (ram_usage_mb, cpu_usage_percent) = if let Some(process) = sys.process(current_pid) {
            let ram = (process.memory() as f64 / 1_048_576.0).round() as u64;
            let cpu = process.cpu_usage().round() as u64;
            (ram, cpu)
        } else {
            (0, 0)
        };

        let (active_count, idle_count) = manager.get_collection_counts();
        let (total_graph_edges, total_graph_nodes) = manager.total_graph_stats();
        let total_write_buffer = manager.total_write_buffer_size();
        let total_indexing_queue = manager.total_indexing_queue_size();

        return Json(serde_json::json!({
            "total_vectors": total_vecs,
            "total_graph_edges": total_graph_edges,
            "total_graph_nodes": total_graph_nodes,
            "total_write_buffer": total_write_buffer,
            "total_indexing_queue": total_indexing_queue,
            "active_collections": active_count,
            "idle_collections": idle_count,
            "total_collections": active_count + idle_count,
            "ram_usage_mb": ram_usage_mb,
            "cpu_usage_percent": cpu_usage_percent,
            "disk_usage_mb": disk_usage_mb,
            "is_admin": true
        }))
        .into_response();
    }

    // --- Isolated SaaS User Metrics ---
    let usage = manager.get_user_usage(&ctx.user_id);
    let disk_usage_mb = (usage.disk_usage_bytes as f64 / 1_048_576.0).round() as u64;

    Json(serde_json::json!({
        "total_vectors": usage.vector_count,
        "total_collections": usage.collection_count,
        "active_collections": usage.collection_count, // For SaaS we treat all as active/available
        "disk_usage_mb": disk_usage_mb,
        "ram_usage_mb": null, // Hidden for SaaS
        "cpu_usage_percent": null, // Hidden for SaaS
        "is_admin": false
    }))
    .into_response()
}

#[allow(dead_code)]
#[derive(Debug, serde::Deserialize)]
pub(super) struct EcoParams {
    pub(super) range: Option<String>,
}

pub(super) fn compute_collection_eco_badge(
    quantization: hyperspace_core::QuantizationMode,
) -> (Option<String>, Option<bool>) {
    use hyperspace_core::QuantizationMode;
    match quantization {
        QuantizationMode::Binary
        | QuantizationMode::RaBitQ
        | QuantizationMode::RaBitQ2
        | QuantizationMode::PQ4
        | QuantizationMode::Ternary
        | QuantizationMode::AsymmetricHybridExtreme
        | QuantizationMode::ProductQuantization
        | QuantizationMode::OPQ => (Some("Platinum".to_string()), Some(true)),
        QuantizationMode::ScalarI4
        | QuantizationMode::Turbo
        | QuantizationMode::RaBitQ4
        | QuantizationMode::AsymmetricHybridLowBit
        | QuantizationMode::ScalarI8
        | QuantizationMode::AsymmetricHybrid801 => (Some("Gold".to_string()), Some(true)),
        QuantizationMode::None => (Some("None".to_string()), Some(false)),
    }
}

pub(super) async fn get_eco_metrics(
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Query(params): Query<EcoParams>,
) -> impl IntoResponse {
    let range = params.range.as_deref().unwrap_or("all");
    let db_path = manager
        .base_path()
        .join("eco_telemetry.bin")
        .to_string_lossy()
        .to_string();
    match manager
        .call_extension(
            "default_admin",
            None,
            "eco",
            "metrics",
            serde_json::json!({ "range": range, "db_path": db_path }),
        )
        .await
    {
        Ok(metrics) => Json(serde_json::json!({
            "status": "success",
            "metrics": metrics
        }))
        .into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "status": "error", "message": e })),
        )
            .into_response(),
    }
}

#[allow(dead_code)]
#[derive(Debug, serde::Deserialize)]
pub(super) struct EsgParams {
    pub(super) range: Option<String>,
    pub(super) format: Option<String>,
}

pub(super) async fn get_esg_report(
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Query(params): Query<EsgParams>,
) -> impl IntoResponse {
    let range = params.range.as_deref().unwrap_or("all");
    let format = params.format.as_deref().unwrap_or("json");
    let db_path = manager
        .base_path()
        .join("eco_telemetry.bin")
        .to_string_lossy()
        .to_string();
    match manager
        .call_extension(
            "default_admin",
            None,
            "eco",
            "esg_report",
            serde_json::json!({ "range": range, "format": format, "db_path": db_path }),
        )
        .await
    {
        Ok(res) => {
            if format.eq_ignore_ascii_case("csv") {
                let csv_str = res
                    .get("report")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string();
                ([(axum::http::header::CONTENT_TYPE, "text/csv")], csv_str).into_response()
            } else {
                let raw = res
                    .get("raw")
                    .and_then(|v| v.as_str())
                    .map(str::to_string)
                    .unwrap_or_else(|| {
                        serde_json::to_string_pretty(&res["report"]).unwrap_or_default()
                    });
                (
                    [(axum::http::header::CONTENT_TYPE, "application/json")],
                    raw,
                )
                    .into_response()
            }
        }
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "status": "error", "message": e })),
        )
            .into_response(),
    }
}

pub(super) async fn get_prometheus_metrics(
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
) -> impl IntoResponse {
    use prometheus::Encoder;
    if !ctx.is_admin {
        return (StatusCode::FORBIDDEN, "Admin access required").into_response();
    }

    let (active, idle) = manager.get_collection_counts();
    let total_vecs = manager.total_vector_count();

    // System stats from persistent manager
    let sys = manager.system.lock();
    let pid = Pid::from_u32(std::process::id());
    let (ram_mb, cpu_percent) = if let Some(proc) = sys.process(pid) {
        (
            (proc.memory() as f64 / 1_048_576.0).round() as u64,
            proc.cpu_usage().round() as u64,
        )
    } else {
        (0, 0)
    };

    let disk_mb = data_dir_usage() / 1_048_576;

    let mut body = format!(
        "# HELP hyperspace_active_collections Number of collections in memory\n\
         # TYPE hyperspace_active_collections gauge\n\
         hyperspace_active_collections {active}\n\
         # HELP hyperspace_idle_collections Number of collections unloaded to disk\n\
         # TYPE hyperspace_idle_collections gauge\n\
         hyperspace_idle_collections {idle}\n\
         # HELP hyperspace_total_vectors Total number of vectors in active collections\n\
         # TYPE hyperspace_total_vectors gauge\n\
         hyperspace_total_vectors {total_vecs}\n\
         # HELP hyperspace_ram_usage_mb Memory usage in MB\n\
         # TYPE hyperspace_ram_usage_mb gauge\n\
         hyperspace_ram_usage_mb {ram_mb}\n\
         # HELP hyperspace_disk_usage_mb Disk usage in MB\n\
         # TYPE hyperspace_disk_usage_mb gauge\n\
         hyperspace_disk_usage_mb {disk_mb}\n\
         # HELP hyperspace_cpu_usage_percent CPU usage percent\n\
         # TYPE hyperspace_cpu_usage_percent gauge\n\
         hyperspace_cpu_usage_percent {cpu_percent}\n"
    );

    if let Some(own) = manager.replication.own() {
        use std::fmt::Write;
        // Before the first full copy the lag is unknown, not zero.
        let seconds = own
            .seconds_behind
            .map_or_else(|| "+Inf".to_string(), |s| s.to_string());
        let _ = write!(
            body,
            "# HELP hyperspace_replication_lag_changes Changes of the leader not applied here\n\
             # TYPE hyperspace_replication_lag_changes gauge\n\
             hyperspace_replication_lag_changes {}\n\
             # HELP hyperspace_replication_lag_seconds Time since this follower was up to date\n\
             # TYPE hyperspace_replication_lag_seconds gauge\n\
             hyperspace_replication_lag_seconds {seconds}\n",
            own.changes_behind
        );
    }

    let encoder = prometheus::TextEncoder::new();
    let metric_families = prometheus::gather();
    let mut buffer = Vec::new();
    if encoder.encode(&metric_families, &mut buffer).is_ok() {
        if let Ok(registry_metrics) = String::from_utf8(buffer) {
            body.push_str(&registry_metrics);
        }
    }

    (
        [(
            axum::http::header::CONTENT_TYPE,
            "text/plain; version=0.0.4",
        )],
        body,
    )
        .into_response()
}

/// Disk space the data directory takes.
fn data_dir_usage() -> u64 {
    crate::storage_util::disk_usage(&crate::storage_util::data_dir())
}
