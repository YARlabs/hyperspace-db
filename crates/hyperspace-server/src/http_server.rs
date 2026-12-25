#![allow(clippy::type_complexity)]

use crate::auth::{authenticate_headers, http_access, Access, Identity};
use crate::gossip::PeerRegistry;
use crate::manager::CollectionManager;
use axum::{
    extract::{Extension, Path, Query, Request, State},
    http::{StatusCode, Uri},
    middleware::{self, Next},
    response::{sse::Event, sse::Sse, Html, IntoResponse, Response},
    routing::{delete, get, patch, post},
    Json, Router,
};
use base64::prelude::*;
use hyperspace_core::SearchParams;
use hyperspace_proto::hyperspace::EventMessage;
use rust_embed::RustEmbed;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::OnceLock;
use std::time::Instant;
use sysinfo::Pid;
use tikv_jemalloc_ctl::epoch;
use tokio::sync::broadcast;
use tower_http::cors::CorsLayer;

mod access;
mod admin;
mod collections;
mod extensions;
mod graph;
mod metrics;
mod points;
mod runs;
mod sync;

#[allow(clippy::wildcard_imports)]
use access::*;
#[allow(clippy::wildcard_imports)]
use admin::*;
#[allow(clippy::wildcard_imports)]
use collections::*;
#[allow(clippy::wildcard_imports)]
use extensions::*;
#[allow(clippy::wildcard_imports)]
use graph::*;
#[allow(clippy::wildcard_imports)]
use metrics::*;
pub use metrics::{ServerInfo, SERVER_INFO};
#[allow(clippy::wildcard_imports)]
use points::*;
#[allow(clippy::wildcard_imports)]
use runs::*;
#[allow(clippy::wildcard_imports)]
use sync::*;

const TYPED_META_PREFIX: &str = "__hs_typed__";

#[derive(RustEmbed)]
#[folder = "../../dashboard/dist"]
struct FrontendAssets;

#[derive(Clone)]
pub struct RequestContext {
    pub user_id: String,
    pub is_admin: bool,
    pub client_ip: String,
    pub role: crate::security::UserRole,
}

/// Authenticates every request and checks the role its route needs.
async fn authorize(
    State(read_only_node): State<bool>,
    mut request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let client_ip = request
        .extensions()
        .get::<axum::extract::ConnectInfo<std::net::SocketAddr>>()
        .map(|axum::extract::ConnectInfo(addr)| addr.ip().to_string())
        .unwrap_or_else(|| "unknown".to_string());
    let access = http_access(request.method(), request.uri().path());
    let identity = match authenticate_headers(request.headers()) {
        Ok(identity) => identity,
        Err(_) if access == Access::Public => Identity {
            user_id: "anonymous".to_string(),
            role: crate::security::UserRole::ReadOnly,
        },
        Err(_) => return Err(StatusCode::UNAUTHORIZED),
    };
    if !access.allows(identity.role) || (read_only_node && access == Access::Write) {
        return Err(StatusCode::FORBIDDEN);
    }
    let audit = audited_change(access, request.method(), request.uri().path())
        .map(|(level, action, collection)| (level, action, collection.map(str::to_string)));
    let audit = audit.map(|a| (a, identity.user_id.clone(), client_ip.clone()));
    request.extensions_mut().insert(RequestContext {
        is_admin: identity.is_admin(),
        user_id: identity.user_id,
        client_ip,
        role: identity.role,
    });
    let response = next.run(request).await;
    if let Some(((level, action, collection), user, ip)) = audit {
        let status = response.status();
        let result = if status.is_success() {
            Ok(())
        } else {
            Err(status.canonical_reason().unwrap_or("failed"))
        };
        crate::audit_log::log_action(level, &user, &action, collection.as_deref(), result, &ip);
    }
    Ok(response)
}

/// What the audit log says about a request that changes something: level, action and
/// collection. `None` for reads and for routes whose handlers log themselves.
fn audited_change<'a>(
    access: Access,
    method: &axum::http::Method,
    path: &'a str,
) -> Option<(crate::audit_log::AuditLogLevel, String, Option<&'a str>)> {
    use crate::audit_log::AuditLogLevel::{Low, Medium};
    let changes = matches!(access, Access::Write | Access::Admin)
        && method != axum::http::Method::GET
        && method != axum::http::Method::HEAD
        && method != axum::http::Method::OPTIONS;
    if !changes {
        return None;
    }
    let rest = path
        .strip_prefix("/api/")
        .or_else(|| path.strip_prefix("/v1/"))
        .unwrap_or(path)
        .trim_end_matches('/');
    let level = if access == Access::Admin { Low } else { Medium };
    if rest == "collections" {
        return None;
    }
    let Some((collection, route)) = rest
        .strip_prefix("collections/")
        .map(|r| r.split_once('/').unwrap_or((r, "")))
    else {
        return Some((level, format!("{method} {rest}"), None));
    };
    if matches!(
        route,
        "" | "insert" | "insert/batch" | "freeze" | "unfreeze"
    ) {
        return None;
    }
    let level = if matches!(route, "grant" | "revoke") {
        Low
    } else {
        level
    };
    Some((level, format!("{method} {route}"), Some(collection)))
}

/// Largest request body: `HS_HTTP_MAX_BODY_MB`, 64 by default (as for gRPC messages).
fn max_body_bytes() -> usize {
    std::env::var("HS_HTTP_MAX_BODY_MB")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|&mb| mb > 0)
        .unwrap_or(64)
        .saturating_mul(1 << 20)
}

/// Browsers may call the API from the dashboard's own origin; other origins have to be
/// listed in `HS_CORS_ORIGINS` (comma separated, `*` for any).
fn cors_layer() -> CorsLayer {
    let origins = std::env::var("HS_CORS_ORIGINS").unwrap_or_default();
    if origins.trim() == "*" {
        return CorsLayer::permissive();
    }
    let list: Vec<axum::http::HeaderValue> = origins
        .split(',')
        .filter_map(|o| o.trim().parse().ok())
        .filter(|o: &axum::http::HeaderValue| !o.is_empty())
        .collect();
    if list.is_empty() {
        return CorsLayer::new();
    }
    CorsLayer::new()
        .allow_origin(list)
        .allow_methods(tower_http::cors::Any)
        .allow_headers(tower_http::cors::Any)
}

#[derive(Clone, serde::Serialize)]
pub struct ModelStatus {
    pub enabled: bool,
    pub provider: String,
    pub model: String,
    pub dimension: usize,
}

#[derive(Clone, serde::Serialize)]
pub struct EmbeddingInfo {
    pub enabled: bool,
    pub models: HashMap<String, ModelStatus>,
}

/// TLS settings; with `ca` clients have to present a certificate signed by it.
fn tls_config(
    cert: &str,
    key: &str,
    ca: Option<&str>,
) -> Result<tokio_rustls::rustls::ServerConfig, Box<dyn std::error::Error + Send + Sync>> {
    use rustls_pki_types::{pem::PemObject, CertificateDer, PrivateKeyDer};
    use tokio_rustls::rustls::{server::WebPkiClientVerifier, RootCertStore, ServerConfig};

    let read_certs = |path: &str| {
        CertificateDer::pem_file_iter(path)
            .and_then(Iterator::collect::<Result<Vec<_>, _>>)
            .map_err(|e| format!("Cannot read certificates from {path}: {e}"))
    };
    let certs = read_certs(cert)?;
    let key = PrivateKeyDer::from_pem_file(key)
        .map_err(|e| format!("Cannot read a private key from {key}: {e}"))?;
    // Named explicitly: dependencies enable several providers, and then there is no default.
    let provider = Arc::new(tokio_rustls::rustls::crypto::aws_lc_rs::default_provider());
    let builder = ServerConfig::builder_with_provider(Arc::clone(&provider))
        .with_safe_default_protocol_versions()?;
    let builder = match ca {
        Some(path) => {
            let mut roots = RootCertStore::empty();
            for ca in read_certs(path)? {
                roots.add(ca)?;
            }
            builder.with_client_cert_verifier(
                WebPkiClientVerifier::builder_with_provider(roots.into(), provider).build()?,
            )
        }
        None => builder.with_no_client_auth(),
    };
    Ok(builder.with_single_cert(certs, key)?)
}

#[allow(clippy::too_many_arguments)]
pub async fn start_http_server(
    manager: Arc<CollectionManager>,
    port: u16,
    embedding_info: Option<EmbeddingInfo>,
    peer_registry: Option<PeerRegistry>,
    replication_tx: broadcast::Sender<EventMessage>,
    tls_cert: Option<String>,
    tls_key: Option<String>,
    tls_ca: Option<String>,
    ip: std::net::IpAddr,
    read_only_node: bool,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let start_time = Arc::new(Instant::now());
    let embedding_state = Arc::new(embedding_info);

    let app = Router::new()
        .route(
            "/api/collections",
            get(list_collections).post(create_collection),
        )
        .route(
            "/api/collections/{name}",
            get(get_collection_digest).delete(delete_collection),
        )
        .route("/api/collections/{name}/insert", post(insert_vector))
        .route(
            "/api/collections/{name}/insert/batch",
            post(batch_insert_http),
        )
        .route("/api/collections/{name}/stats", get(get_stats))
        .route(
            "/api/collections/{name}/config",
            patch(update_collection_config),
        )
        .route(
            "/api/collections/{name}/exists",
            get(collection_exists_http),
        )
        .route(
            "/api/collections/{name}/freeze",
            post(freeze_collection_http),
        )
        .route(
            "/api/collections/{name}/unfreeze",
            post(unfreeze_collection_http),
        )
        .route(
            "/api/collections/{name}/grant",
            post(grant_collection_access),
        )
        .route(
            "/api/collections/{name}/revoke",
            post(revoke_collection_access),
        )
        .route(
            "/api/collections/{name}/grants",
            get(list_collection_grants),
        )
        .route("/api/collections/{name}/digest", get(get_collection_digest))
        .route(
            "/api/collections/{name}/peek",
            post(peek_collection_post).get(peek_collection),
        )
        .route("/api/collections/{name}/search", post(search_collection))
        .route(
            "/api/collections/{name}/search/batch",
            post(search_batch_http),
        )
        .route("/api/analyze/geometry", post(analyze_raw_geometry))
        .route(
            "/api/collections/{name}/analyze/geometry",
            get(analyze_collection_geometry),
        )
        .route("/api/collections/{name}/graph/node", get(graph_get_node))
        .route(
            "/api/collections/{name}/graph/neighbors",
            get(graph_get_neighbors),
        )
        .route(
            "/api/collections/{name}/graph/parents",
            get(graph_get_parents),
        )
        .route(
            "/api/collections/{name}/graph/traverse",
            post(graph_traverse),
        )
        .route(
            "/api/collections/{name}/graph/clusters",
            post(graph_clusters),
        )
        .route(
            "/api/collections/{name}/graph/subsumption",
            get(graph_get_subsumption_tree),
        )
        .route(
            "/api/collections/{name}/graph/explore",
            get(graph_explore_http),
        )
        .route(
            "/api/collections/{name}/graph/link",
            post(graph_link_http).delete(graph_unlink_http),
        )
        .route(
            "/api/collections/{name}/graph/links",
            get(graph_links_http).post(graph_link_batch_http),
        )
        .route(
            "/api/collections/{name}/graph/induce",
            post(graph_induce_http),
        )
        // Tribunal Router (Geometric Hallucination Prevention)
        .route(
            "/api/collections/{name}/verify-generation",
            post(verify_generation_http),
        )
        .route("/api/tribunal/verify", post(verify_generation_global_http))
        .route("/api/status", get(get_status))
        .route("/api/cluster/status", get(get_cluster_status))
        .route("/api/metrics", get(get_metrics))
        .route("/api/eco/metrics", get(get_eco_metrics))
        .route("/api/eco/esg-report", get(get_esg_report))
        .route("/metrics", get(get_prometheus_metrics))
        .route("/api/logs", get(get_logs))
        .route(
            "/api/collections/{name}/rebuild",
            post(rebuild_collection_http),
        )
        .route("/api/admin/vacuum", post(trigger_vacuum_http))
        .route("/api/admin/snapshot", post(trigger_snapshot_http))
        .route("/api/admin/usage", get(get_usage_report_http))
        .route("/api/admin/storage", get(get_storage_http))
        .route(
            "/api/admin/backups",
            get(list_backups_http).post(create_backup_http),
        )
        .route("/api/admin/backups/{name}", delete(delete_backup_http))
        .route(
            "/api/admin/backups/{name}/restore",
            post(restore_backup_http),
        )
        // Delta Sync HTTP API (Task 2.1 — for WASM and REST clients)
        .route(
            "/api/collections/{name}/sync/handshake",
            post(sync_handshake_http),
        )
        .route("/api/collections/{name}/sync/pull", post(sync_pull_http))
        .route("/api/collections/{name}/points", get(get_points_http))
        .route(
            "/api/collections/{name}/points/{id}",
            delete(delete_point_http),
        )
        .route(
            "/api/collections/{name}/cache/stats",
            get(get_cache_stats_http),
        )
        .route(
            "/api/collections/{name}/cache/clear",
            post(clear_cache_http),
        )
        .route(
            "/api/collections/{name}/cache/config",
            post(update_cache_config_http),
        )
        .route(
            "/api/collections/{name}/payload",
            post(update_payload_http).patch(update_payload_http),
        )
        .route("/api/collections/{name}/scroll", post(scroll_http))
        .route("/api/collections/{name}/count", post(count_http))
        .route("/api/search/multi", post(search_multi_http))
        .route("/api/health", get(health_check_http))
        .route("/health", get(health_check_http))
        // P2P Swarm API (Task 3.4) — Gossip peer registry
        .route("/api/swarm/peers", get(get_swarm_peers))
        .route("/api/admin/trajectory/stream", get(stream_trajectory_sse))
        .route(
            "/api/admin/trajectory/history",
            get(get_trajectory_history_http),
        )
        .route("/api/admin/runs/start", post(start_run_http))
        .route("/api/admin/runs/step", post(step_run_http))
        .route("/api/admin/runs/end", post(end_run_http))
        .route("/api/admin/runs", get(get_runs_http))
        .route("/api/admin/runs/{session_id}", get(get_run_by_id_http))
        // Hyperspace PDK Extension System (v4.2.0)
        .route("/api/extensions", get(list_extensions_http))
        .route("/v1/extensions/schema", get(list_extensions_http))
        .route("/api/extensions/reload", post(reload_extensions_http))
        .route("/v1/extensions/reload", post(reload_extensions_http))
        .route("/api/extensions/upload", post(upload_extension_hsp_http))
        .route("/v1/extensions/upload", post(upload_extension_hsp_http))
        .route("/api/hub/install", post(install_from_hub_http))
        .route("/v1/hub/install", post(install_from_hub_http))
        .route(
            "/api/extensions/{plugin}/enable",
            post(enable_extension_http),
        )
        .route(
            "/v1/extensions/{plugin}/enable",
            post(enable_extension_http),
        )
        .route(
            "/api/extensions/{plugin}/disable",
            post(disable_extension_http),
        )
        .route(
            "/v1/extensions/{plugin}/disable",
            post(disable_extension_http),
        )
        .route(
            "/api/ext/{plugin}/{method}",
            post(call_extension_global_http),
        )
        .route(
            "/api/collections/{name}/ext/{plugin}/{method}",
            post(call_extension_collection_http),
        )
        .route("/api/admin/keys", get(list_keys_http).post(issue_key_http))
        .route("/api/admin/keys/{id}", delete(revoke_key_http))
        // Batches of vectors and plugin packages exceed the default of 2 MB.
        .layer(axum::extract::DefaultBodyLimit::max(max_body_bytes()))
        .layer(middleware::from_fn_with_state(read_only_node, authorize))
        .fallback(static_handler)
        .layer(cors_layer())
        .layer(axum::Extension(Arc::new(peer_registry)))
        .layer(axum::Extension(replication_tx))
        .with_state((manager, start_time, embedding_state));

    let addr = std::net::SocketAddr::new(ip, port);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;

    if let (Some(cert_path), Some(key_path)) = (tls_cert, tls_key) {
        tracing::info!("🔒 HTTP Dashboard listening on https://{addr}");

        if tls_ca.is_some() {
            tracing::info!("🔒 mTLS Client Certificate Verification Enabled");
        }
        let server_config = tls_config(&cert_path, &key_path, tls_ca.as_deref())?;
        let acceptor = tokio_rustls::TlsAcceptor::from(std::sync::Arc::new(server_config));
        let make_service = app.into_make_service_with_connect_info::<std::net::SocketAddr>();

        loop {
            let (stream, peer_addr) = match listener.accept().await {
                Ok(conn) => conn,
                Err(e) => {
                    tracing::error!("Failed to accept connection: {e}");
                    continue;
                }
            };

            let acceptor = acceptor.clone();
            use tower_service::Service;
            let mut make_service_clone = make_service.clone();

            tokio::spawn(async move {
                let tower_service = match make_service_clone.call(peer_addr).await {
                    Ok(s) => s,
                    Err(e) => {
                        tracing::error!("Failed to create service: {e}");
                        return;
                    }
                };

                let tls_stream = match acceptor.accept(stream).await {
                    Ok(s) => s,
                    Err(e) => {
                        tracing::error!("TLS handshake failed: {e}");
                        return;
                    }
                };

                let hyper_service = hyper_util::service::TowerToHyperService::new(tower_service);
                let _ = hyper_util::server::conn::auto::Builder::new(
                    hyper_util::rt::TokioExecutor::new(),
                )
                .serve_connection(hyper_util::rt::TokioIo::new(tls_stream), hyper_service)
                .await;
            });
        }
    }

    tracing::info!("HTTP Dashboard listening on http://{addr}");

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .await
    .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;

    Ok(())
}

async fn static_handler(uri: Uri) -> impl IntoResponse {
    let path = uri.path().trim_start_matches('/');

    if path.is_empty() || path == "index.html" {
        return index_html().await;
    }

    match FrontendAssets::get(path) {
        Some(content) => {
            let mime = mime_guess::from_path(path).first_or_octet_stream();
            (
                [(axum::http::header::CONTENT_TYPE, mime.as_ref())],
                content.data,
            )
                .into_response()
        }
        None => {
            if path.starts_with("api") {
                (StatusCode::NOT_FOUND, "API Route Not Found").into_response()
            } else {
                // SPA fallback
                index_html().await
            }
        }
    }
}

async fn index_html() -> Response {
    match FrontendAssets::get("index.html") {
        Some(content) => Html(content.data).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            "Dashboard not built. Run `npm run build` in dashboard/",
        )
            .into_response(),
    }
}

// Handlers
