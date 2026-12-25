//! Process startup: configuration, background services and both servers.

use crate::manager::CollectionManager;
use crate::storage_util::data_dir;
#[allow(clippy::wildcard_imports)] // one module, split over files
use crate::*;
use clap::Parser;
use hyperspace_proto::hyperspace::database_server::DatabaseServer;
use std::sync::Arc;
use tokio::sync::broadcast;
use tonic::transport::Server;

pub async fn start_server(
    args: Args,
    #[cfg(feature = "depin")] billing_override: Option<hyperspace_billing::BillingContext>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // Dependencies enable several TLS providers; without a choice the first handshake panics.
    let _ = tokio_rustls::rustls::crypto::aws_lc_rs::default_provider().install_default();

    // Read TLS/mTLS parameters from environment
    let tls_cert = std::env::var("HS_TLS_CERT")
        .ok()
        .filter(|s| !s.is_empty() && s != "off" && s != "OFF");
    let tls_key = std::env::var("HS_TLS_KEY")
        .ok()
        .filter(|s| !s.is_empty() && s != "off" && s != "OFF");
    let tls_ca = std::env::var("HS_TLS_CA")
        .ok()
        .filter(|s| !s.is_empty() && s != "off" && s != "OFF");

    // Setup Manager & Migration
    // v4 data directory defaults to "data_v4", override via HS_DATA_DIR
    let v4_data_dir = data_dir();
    // Legacy v3 data directory defaults to "data", override via HS_LEGACY_V3_DIR.
    // If custom HS_DATA_DIR is provided (e.g. /app/data in Kubernetes), default legacy dir to the same path
    // so in-place migration automatically discovers unmigrated collections on the mounted volume.
    let legacy_v3_dir =
        std::path::PathBuf::from(std::env::var("HS_LEGACY_V3_DIR").unwrap_or_else(|_| {
            if v4_data_dir.as_path() != std::path::Path::new("data_v4") {
                v4_data_dir.to_string_lossy().to_string()
            } else {
                "data".to_string()
            }
        }));

    // Before anything is opened: older data is copied first.
    let upgrade = upgrade::begin(&v4_data_dir)?;

    // If legacy security.db exists and v4 doesn't, migrate security.db automatically
    let legacy_sec = legacy_v3_dir.join("security.db");
    let v4_sec = v4_data_dir.join("security.db");
    if legacy_sec.exists() && !v4_sec.exists() {
        let _ = std::fs::create_dir_all(&v4_data_dir);
        let _ = std::fs::copy(&legacy_sec, &v4_sec);
        tracing::info!(
            "🔑 [Security] Migrated legacy security.db to {}",
            v4_sec.display()
        );
    }

    security::init(&v4_data_dir);
    let addr = std::net::SocketAddr::new(auth::bind_address()?, args.port);

    // Automatic Migration: checks for legacy v3.x files in legacy_v3_dir ("data") and converts to v4 sharded Direct I/O in v4_data_dir ("data_v4")
    let unconverted: Vec<String> =
        migration::MigrationEngine::run_startup_migration_with_legacy(&v4_data_dir, &legacy_v3_dir)
            .await?
            .into_iter()
            .filter(|report| report.error.is_some())
            .map(|report| report.collection_name)
            .collect();

    let manager_dir = v4_data_dir;

    let event_buffer = std::env::var("HS_EVENT_STREAM_BUFFER")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(1024)
        .max(64);
    tracing::info!("⚙️ Event Stream Buffer: {event_buffer}");
    let (replication_tx, _) = broadcast::channel(event_buffer);
    let (event_tx, _) = broadcast::channel(event_buffer);
    let manager = Arc::new(CollectionManager::new(
        manager_dir,
        replication_tx.clone(),
        event_tx.clone(),
    ));

    // Load existing
    // Objects in a bucket are named after the collection, so there it keeps its name.
    if std::env::var("HS_STORAGE_BACKEND").is_ok_and(|b| b == "s3") {
        if !manager.list("anonymous").is_empty() {
            tracing::warn!(
                "Collections made without an API key keep the owner `anonymous`: name them \
                 'anonymous/<collection>'"
            );
        }
    } else {
        manager.adopt_anonymous().await;
    }

    tracing::info!("Loading collections...");
    let mut failed = manager.load_existing().await?;
    failed.extend(unconverted);
    if let Some(upgrade) = upgrade {
        upgrade.finish(&failed)?;
    }

    // Use env vars for default
    let dim_str = std::env::var("HS_DIMENSION").unwrap_or("1024".to_string());
    let dim: u32 = dim_str.parse().unwrap_or(1024);

    // Support HS_METRIC and HS_DISTANCE_METRIC (compatibility alias)
    let metric = std::env::var("HS_METRIC")
        .or_else(|_| std::env::var("HS_DISTANCE_METRIC"))
        .unwrap_or("poincare".to_string())
        .to_lowercase();

    tracing::info!("🚀 Booting HyperspaceDB | Dim: {dim} | Metric: {metric}");

    let is_follower = args.role == "follower";
    // Create default collection if not exists. A follower gets all of its data from the leader.
    let default_failed = failed.iter().any(|name| name == "default_admin_default");
    if !is_follower && !default_failed && manager.get("default_admin", "default").await.is_none() {
        tracing::info!("Creating default collection...");
        let schema = hyperspace_proto::hyperspace::CollectionSchema {
            components: vec![hyperspace_proto::hyperspace::VectorComponent {
                name: "default".to_string(),
                metric: metric.clone(),
                full_dimension: dim,
                weight: 1.0,
            }],
            cascade_pipeline: vec![],
            encrypted: Some(false),
        };
        manager
            .create_collection("default_admin", "default", schema)
            .await?;
    }

    match args.role.as_str() {
        "follower" => {
            let leader = args
                .leader
                .clone()
                .ok_or("--role follower needs --leader <address>")?;
            tracing::info!("🚀 Starting as FOLLOWER of: {leader}");
            {
                let mut state = manager.cluster_state.write().await;
                state.role = manager::ClusterRole::Follower;
                state.upstream_peer = Some(leader.clone());
            }
            let config = replication::FollowerConfig {
                leader,
                api_key: std::env::var("HS_LEADER_API_KEY")
                    .or_else(|_| std::env::var("HYPERSPACE_API_KEY"))
                    .ok()
                    .filter(|k| !k.is_empty()),
                user_id: args.user_id.clone(),
            };
            tokio::spawn(replication::run_follower(Arc::downgrade(&manager), config));
        }
        "leader" => {
            tracing::info!("🚀 Starting as LEADER");
            replication::forget_replica(manager.base_path());
        }
        other => return Err(format!("--role must be leader or follower, not '{other}'").into()),
    }

    backup::spawn_schedule(&manager);

    // 1. Initialize Vectorizer (Moved before HTTP Server)
    //
    // Per-Metric Embedding Architecture:
    // Each geometry (l2, cosine, poincare, lorentz) can have its own embedding backend.
    // Priority per metric:
    //   1. HS_EMBED_<METRIC>_PROVIDER=local   → HYPERSPACE_<METRIC>_MODEL_PATH + TOKENIZER_PATH (filesystem ONNX)
    //   2. HS_EMBED_<METRIC>_PROVIDER=huggingface → HS_EMBED_<METRIC>_HF_MODEL_ID (downloads from HF Hub)
    //   3. HS_EMBED_<METRIC>_PROVIDER=<api>   → HYPERSPACE_API_KEY / HYPERSPACE_EMBED_MODEL (cloud API)
    //
    // Fallback: if no per-metric config exists, use the global HYPERSPACE_EMBED_PROVIDER config.
    let vectorizer = hyperspace_pdk::embed::MultiVectorizer::from_env();
    manager.plugins.set_embed_vectorizer(vectorizer.clone());

    // 2. Prepare Embedding Info for Dashboard
    let embedding_info = {
        let mut models_map = std::collections::HashMap::new();
        let metrics = ["l2", "cosine", "poincare", "lorentz", "hybrid"];

        for metric in metrics {
            let status = if let Some(multi) = &vectorizer {
                if let Some(v) = multi.models.get(metric) {
                    let m_u = metric.to_uppercase();
                    let provider = std::env::var(format!("HS_EMBED_{m_u}_PROVIDER"))
                        .or_else(|_| std::env::var("HYPERSPACE_EMBED_PROVIDER"))
                        .unwrap_or("local".to_string());
                    let model_id = std::env::var(format!("HS_EMBED_{m_u}_HF_MODEL_ID"))
                        .or_else(|_| std::env::var(format!("HS_EMBED_{m_u}_EMBED_MODEL")))
                        .or_else(|_| std::env::var("HYPERSPACE_EMBED_MODEL"))
                        .unwrap_or("default".to_string());

                    http_server::ModelStatus {
                        enabled: true,
                        provider,
                        model: model_id,
                        dimension: v.dimension(),
                    }
                } else {
                    http_server::ModelStatus {
                        enabled: false,
                        provider: "-".into(),
                        model: "-".into(),
                        dimension: 0,
                    }
                }
            } else {
                http_server::ModelStatus {
                    enabled: false,
                    provider: "-".into(),
                    model: "-".into(),
                    dimension: 0,
                }
            };
            models_map.insert(metric.to_string(), status);
        }

        Some(http_server::EmbeddingInfo {
            enabled: vectorizer.is_some(),
            models: models_map,
        })
    };

    // 3. Start Gossip Engine (Task 3.4) — optional, driven by HS_GOSSIP_PEERS env var
    let http_port = args.http_port;
    let _ = http_server::SERVER_INFO.set(http_server::ServerInfo {
        grpc_port: args.port,
        replication_allowed: args.replication_allowed,
    });
    let gossip_enabled =
        std::env::var("HS_GOSSIP_ENABLED").is_ok_and(|v| v.to_lowercase() == "true");

    let peer_registry: Option<gossip::PeerRegistry> = if gossip_enabled {
        let (node_id, role, logical_clock) = {
            let state = manager.cluster_state.read().await;
            (
                state.node_id.clone(),
                state.role.clone(),
                state.logical_clock,
            )
        };
        // Digests ref: empty initially, populated as insert/search ops update bucket hashes
        let digests_ref = Arc::new(tokio::sync::RwLock::new(Vec::new()));
        // Logical clock ref: mirrors the cluster Lamport clock
        let clock_ref = Arc::new(tokio::sync::RwLock::new(logical_clock));
        let registry = gossip::start_gossip(node_id, role, http_port, clock_ref, digests_ref).await;
        Some(registry)
    } else {
        tracing::info!(
            "ℹ️  Gossip disabled — set HS_GOSSIP_PEERS=<ip:port,...> to enable swarm mode"
        );
        None
    };

    // 4. Start HTTP Dashboard
    let http_mgr = manager.clone();
    let tls_cert_clone = tls_cert.clone();
    let tls_key_clone = tls_key.clone();
    let tls_ca_clone = tls_ca.clone();
    let http_read_only = is_follower;
    tokio::spawn(async move {
        if let Err(e) = http_server::start_http_server(
            http_mgr,
            http_port,
            embedding_info,
            peer_registry,
            event_tx.clone(),
            tls_cert_clone,
            tls_key_clone,
            tls_ca_clone,
            addr.ip(),
            http_read_only,
        )
        .await
        {
            // Half a server is worse than none: let the supervisor see the failure.
            tracing::error!("HTTP server on port {http_port} failed: {e}");
            std::process::exit(1);
        }
    });

    let node_id = args
        .node_id
        .clone()
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());

    tracing::info!("⚡ Local Node ID: {node_id}");
    if args.replication_allowed {
        tracing::info!("📡 Replication: [ENABLED] (Accepting outgoing streams)");
    } else {
        tracing::info!("🔒 Replication: [DISABLED] (Outgoing streams blocked)");
    }

    // ─── DePIN auto-init from env vars ───────────────────────────────────────
    // When `HS_DEPIN_MODE=1`, start_server bootstraps the billing subsystem
    // directly (useful when running `hyperspace-server --features depin` without
    // the separate `hyperspace-miner` binary).
    #[cfg(feature = "depin")]
    let billing_ctx = {
        let resolved = match billing_override {
            Some(b) => Some(b),
            None if std::env::var("HS_DEPIN_MODE").as_deref() == Ok("1") => {
                let coordinator = std::env::var("HS_DEPIN_COORDINATOR_URL")
                    .unwrap_or_else(|_| "http://localhost:8080".to_string());
                let db_path = std::env::var("HS_DEPIN_DB_PATH")
                    .unwrap_or_else(|_| "./billing.redb".to_string());
                let interval: u64 = std::env::var("HS_DEPIN_SYNC_INTERVAL_SECS")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(600);
                let max_rps: u32 = std::env::var("HS_DEPIN_MAX_RPS")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(10_000);

                match hyperspace_billing::BillingContext::start(
                    &db_path,
                    coordinator.clone(),
                    max_rps,
                    interval,
                ) {
                    Ok(ctx) => {
                        tracing::info!("⛏️  DePIN billing active → {}", coordinator);
                        Some(ctx)
                    }
                    Err(e) => {
                        tracing::warn!("⚠️  Failed to init DePIN billing: {e}");
                        None
                    }
                }
            }
            None => None,
        };
        resolved
    };

    #[cfg(feature = "depin")]
    let is_full = Arc::new(std::sync::atomic::AtomicBool::new(false));

    #[cfg(feature = "depin")]
    {
        let is_full_clone = is_full.clone();
        tokio::spawn(async move {
            use sysinfo::{Disks, System};
            let mut sys = System::new_all();

            loop {
                sys.refresh_all();

                // 1. RAM Capacity
                let ram_capacity_bytes = if let Ok(val) = std::env::var("HS_RAM_CAPACITY_BYTES") {
                    val.parse::<u64>().unwrap_or(0)
                } else if let Ok(val) = std::env::var("HS_RAM_CAPACITY_GB") {
                    val.parse::<u64>().unwrap_or(0) * 1024 * 1024 * 1024
                } else {
                    sys.total_memory()
                };

                // 2. RAM Used
                let pid = sysinfo::get_current_pid().ok();
                let ram_used_bytes = if let Some(p) = pid.and_then(|p| sys.process(p)) {
                    p.memory()
                } else {
                    0
                };

                // 3. Disk Capacity
                let disk_capacity_bytes = if let Ok(val) = std::env::var("HS_DISK_CAPACITY_BYTES") {
                    val.parse::<u64>().unwrap_or(0)
                } else if let Ok(val) = std::env::var("HS_DISK_CAPACITY_GB") {
                    val.parse::<u64>().unwrap_or(0) * 1024 * 1024 * 1024
                } else {
                    let path = data_dir().canonicalize().unwrap_or_else(|_| data_dir());
                    let disks = Disks::new_with_refreshed_list();
                    let mut best_disk_size = 100 * 1024 * 1024 * 1024;
                    let mut max_prefix = 0;
                    for disk in &disks {
                        let mount_point = disk.mount_point();
                        if path.starts_with(mount_point) {
                            let len = mount_point.to_string_lossy().len();
                            if len > max_prefix {
                                max_prefix = len;
                                best_disk_size = disk.total_space();
                            }
                        }
                    }
                    best_disk_size
                };

                // 4. Disk Used recursively
                let disk_used_bytes = crate::storage_util::disk_usage(&data_dir());

                let is_now_full = disk_capacity_bytes > 0
                    && ram_capacity_bytes > 0
                    && ((disk_used_bytes as f64 / disk_capacity_bytes as f64 >= 0.90)
                        || (ram_used_bytes as f64 / ram_capacity_bytes as f64 >= 0.90));

                is_full_clone.store(is_now_full, std::sync::atomic::Ordering::Relaxed);

                tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
            }
        });
    }

    let replication_service = auth::GuardedService::new(
        replication::ReplicationService::new(
            manager.clone(),
            replication_tx.clone(),
            args.replication_allowed,
        )
        .into_server(),
        is_follower,
    );
    let service = HyperspaceService {
        manager: manager.clone(),
        replication_tx,
        role: args.role,
        replication_allowed: args.replication_allowed,
        vectorizer,
        #[cfg(feature = "depin")]
        billing: billing_ctx,
        #[cfg(feature = "depin")]
        is_full,
    };

    tracing::info!("HyperspaceDB listening on {addr}");

    // Limit GRPC message size
    let max_msg_size = 64 * 1024 * 1024; // 64 MB

    let db_service = DatabaseServer::new(service)
        .max_decoding_message_size(max_msg_size)
        .max_encoding_message_size(max_msg_size);

    let guarded_service = auth::GuardedService::new(db_service, is_follower);

    let mut server = Server::builder()
        .tcp_nodelay(true)
        .initial_connection_window_size(Some(8 * 1024 * 1024))
        .initial_stream_window_size(Some(4 * 1024 * 1024))
        .tcp_keepalive(Some(std::time::Duration::from_mins(1)));

    if let (Some(cert_path), Some(key_path)) = (&tls_cert, &tls_key) {
        tracing::info!("🔒 TLS/mTLS gRPC Server Configured");
        let cert_pem = std::fs::read(cert_path)
            .map_err(|e| format!("Failed to read gRPC TLS certificate from {cert_path}: {e}"))?;
        let key_pem = std::fs::read(key_path)
            .map_err(|e| format!("Failed to read gRPC TLS private key from {key_path}: {e}"))?;

        let identity = tonic::transport::Identity::from_pem(cert_pem, key_pem);
        let mut tls_config = tonic::transport::ServerTlsConfig::new().identity(identity);

        if let Some(ca_path) = &tls_ca {
            tracing::info!("🔒 mTLS Client Certificate Verification Enabled");
            let ca_pem = std::fs::read(ca_path).map_err(|e| {
                format!("Failed to read gRPC client CA certificate from {ca_path}: {e}")
            })?;
            let client_ca = tonic::transport::Certificate::from_pem(ca_pem);
            tls_config = tls_config.client_ca_root(client_ca);
        }

        server = server.tls_config(tls_config)?;
    }

    let shutdown_manager = manager.clone();
    let shutdown_signal_fut = async move {
        let ctrl_c = async {
            tokio::signal::ctrl_c()
                .await
                .expect("failed to install Ctrl+C handler");
        };

        #[cfg(unix)]
        let terminate = async {
            match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
                Ok(mut sig) => {
                    sig.recv().await;
                }
                Err(_) => {
                    std::future::pending::<()>().await;
                }
            }
        };

        #[cfg(not(unix))]
        let terminate = std::future::pending::<()>();

        tokio::select! {
            _ = ctrl_c => {},
            _ = terminate => {},
        }

        tracing::info!("🛑 Received shutdown signal. Initiating graceful shutdown...");

        // 1. Snapshot all active collections so no metadata or writes are lost
        let active = shutdown_manager.list_active_collections();
        for (name, col) in active {
            tracing::info!("💾 Persisting snapshot for collection '{name}'...");
            if let Err(e) = col.create_snapshot().await {
                tracing::warn!("⚠️ Failed to create snapshot for '{name}': {e}");
            }
        }
        tracing::info!("✅ All collection snapshots persisted cleanly.");

        // Watchdog to guarantee exit within 1.5s even if gRPC keep-alive connections linger
        tokio::spawn(async {
            tokio::time::sleep(tokio::time::Duration::from_millis(1500)).await;
            tracing::info!("👋 HyperspaceDB stopped cleanly.");
            std::process::exit(0);
        });
    };

    server
        .add_service(guarded_service)
        .add_service(replication_service)
        .serve_with_shutdown(addr, shutdown_signal_fut)
        .await
        .map_err(|e| format!("gRPC server on {addr}: {e:?}"))?;

    tracing::info!("👋 HyperspaceDB stopped cleanly.");
    std::process::exit(0);
}

/// Logs go to stderr; `RUST_LOG` selects them (default `info`).
fn init_logging() {
    use std::io::IsTerminal;
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .with_ansi(std::io::stderr().is_terminal())
        .try_init();
}

fn print_banner() {
    let version = env!("CARGO_PKG_VERSION");
    println!("\x1b[36m");
    println!(r"█▀▀  █║  █║  ▀▀█  [H] HyperspaceDB v{version}");
    println!(r"█    █║  █║    █  🦺 Dashboard: http://localhost:50050");
    println!(r"█    █████║    █  🚀 SaaS: https://yar.ink");
    println!(r"█▄▄  █║  █║  ▄▄█  ⭐ Star: https://github.com/YARlabs/hyperspace-db");
    println!("\x1b[0m");
    hyperspace_core::check_simd();
}

pub async fn main_entry() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    dotenvy::dotenv().ok();
    init_logging();
    audit_log::init();
    let args = Args::parse();
    if let Some(cmd) = &args.command {
        match cmd {
            server_args::Commands::Plugin { action } => {
                plugin_cli::handle_plugin_cli(action).await?;
                return Ok(());
            }
            server_args::Commands::Data { action } => {
                let dir = data_dir();
                match action {
                    server_args::DataCommands::Status => print!("{}", upgrade::status(&dir)?),
                    server_args::DataCommands::Backups => print!("{}", backup::describe(&dir)),
                    server_args::DataCommands::Restore { name } => {
                        let kept = backup::restore_all(&dir, name)?;
                        println!(
                            "{} now has the data of backup {name}. The data as it was a moment \
                             ago is in {}",
                            dir.display(),
                            kept.display()
                        );
                    }
                    server_args::DataCommands::Rollback => {
                        let kept = upgrade::rollback(&dir)?;
                        println!(
                            "The data from before the upgrade is back in {}. Start the earlier \
                             version now: this one would upgrade it again.\nThe data as it was \
                             a moment ago is in {}",
                            dir.display(),
                            kept.display()
                        );
                    }
                }
                return Ok(());
            }
        }
    }
    print_banner();
    start_server(
        args,
        #[cfg(feature = "depin")]
        None, // metering is None in standard server mode; hyperspace-miner injects it
    )
    .await
}
