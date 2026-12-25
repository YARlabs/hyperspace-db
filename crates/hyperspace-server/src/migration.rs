use crate::manager::CollectionMetadata;
use hyperspace_core::{
    Collection, CosineMetric, EuclideanMetric, HybridMetric, LorentzMetric, PoincareMetric,
};
use hyperspace_proto::hyperspace::CollectionSchema;
use hyperspace_store::VectorStore;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationManifest {
    pub collection_name: String,
    pub source_path: String,
    pub target_path: String,
    pub vector_count: usize,
    pub timestamp_epoch_secs: u64,
    pub status: String,
}

#[derive(Debug, Clone)]
pub struct MigrationReport {
    pub collection_name: String,
    pub vector_count: usize,
    pub duration_ms: u128,
    /// Why the collection was left as it was.
    pub error: Option<String>,
}

/// HyperspaceDB Automatic Migration Engine (v3.x -> v4.0.0).
///
/// On server boot, inspects legacy drop folders (`data/legacy_v3/`, `data/legacy/`)
/// and unmigrated root directories, converts .hyp and wal.log files to v4 sharded Direct I/O layout,
/// and archives processed legacy files to `data/legacy_v3_migrated/`.
///
/// Guarantees:
/// 1. Strict idempotency: already migrated collections are NEVER re-migrated, protecting new writes.
/// 2. Lossless data preservation: utilizes WAL log when available for full f64 fidelity and metadata,
///    with robust fallback to dequantizing chunk_0.hyp.
/// 3. Verified persistence: ensures all shards flush WriteBuffers and save index.snap snapshots before completion.
pub struct MigrationEngine;

/// Marks a target directory until the conversion is complete.
const IN_PROGRESS: &str = ".migration_in_progress";

impl MigrationEngine {
    /// Discovers all legacy collections and migrates them to v4 format.
    /// By default migrates from `data_dir` into `data_dir/v4`.
    pub async fn run_startup_migration(data_dir: &Path) -> Result<Vec<MigrationReport>, String> {
        let v4_dir = data_dir.join("v4");
        Self::run_startup_migration_with_legacy(&v4_dir, data_dir).await
    }

    /// Migrates collections from legacy directory (`legacy_v3_dir`, e.g. `./data`)
    /// into target v4 storage (`v4_data_dir`, e.g. `./data_v4`).
    pub async fn run_startup_migration_with_legacy(
        v4_data_dir: &Path,
        legacy_v3_dir: &Path,
    ) -> Result<Vec<MigrationReport>, String> {
        if std::env::var("HS_DISABLE_V3_MIGRATION")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false)
        {
            tracing::info!(
                "⏭️ [MigrationEngine] V3 migration disabled via HS_DISABLE_V3_MIGRATION."
            );
            return Ok(Vec::new());
        }

        let legacy_sub_dir = legacy_v3_dir.join("legacy_v3");
        let legacy_alt_dir = legacy_v3_dir.join("legacy");
        let v4_legacy_sub = v4_data_dir.join("legacy_v3");
        let migrated_archive_dir = legacy_v3_dir.join("legacy_v3_migrated");

        fs::create_dir_all(v4_data_dir).map_err(|e| e.to_string())?;

        Self::resume_in_place(v4_data_dir, &migrated_archive_dir)?;

        let is_already_migrated = |col_name: &str| -> bool {
            let target = v4_data_dir.join(col_name);
            // 1. Explicit completion manifest in v4 directory
            if target.join(".migration_v4_complete.json").exists() {
                return true;
            }
            if target.join(IN_PROGRESS).exists() {
                return false;
            }
            // 2. Collection exists with v4 shards and non-empty index snapshots
            if target.join("meta.json").exists() {
                // 4.3.0 keeps snapshots in chunk directories once something was sealed.
                let sealed = fs::read_dir(target.join("shard_0")).is_ok_and(|entries| {
                    entries.flatten().any(|e| {
                        e.path().is_dir() && e.file_name().to_string_lossy().ends_with(".hyp")
                    })
                });
                if sealed {
                    return true;
                }
                let shard0_snap = target.join("shard_0").join("index.snap");
                if shard0_snap.exists() {
                    if let Ok(meta) = fs::metadata(&shard0_snap) {
                        if meta.len() > 56 {
                            // 56 bytes is empty snapshot header
                            return true;
                        }
                    }
                }
            }
            // 3. Collection is already archived in legacy_v3_migrated
            migrated_archive_dir.join(col_name).exists()
        };

        let mut candidate_dirs: Vec<(String, PathBuf)> = Vec::new();

        // 1. Check legacy drop directories (legacy_v3, legacy)
        for drop_dir in &[&legacy_sub_dir, &legacy_alt_dir, &v4_legacy_sub] {
            if drop_dir.exists() {
                if let Ok(entries) = fs::read_dir(drop_dir) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if path.is_dir() && Self::is_v3_collection_dir(&path) {
                            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                                if !is_already_migrated(name) {
                                    candidate_dirs.push((name.to_string(), path));
                                } else {
                                    tracing::info!("⏭️ [MigrationEngine] Collection '{name}' already migrated to v4. Skipping to protect data.");
                                }
                            }
                        }
                    }
                }
            }
        }

        // 2. Check root legacy_v3_dir for unmigrated v3 collections (e.g. data/)
        if legacy_v3_dir.exists() {
            if let Ok(entries) = fs::read_dir(legacy_v3_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        let dir_name = path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or_default();
                        if dir_name != "v4"
                            && dir_name != "legacy_v3"
                            && dir_name != "legacy"
                            && dir_name != "legacy_v3_migrated"
                            && dir_name != "lost+found"
                            && dir_name != "playbooks"
                            && !dir_name.starts_with('.')
                            && Self::is_v3_collection_dir(&path)
                        {
                            if !is_already_migrated(dir_name) {
                                candidate_dirs.push((dir_name.to_string(), path));
                            } else {
                                tracing::info!("⏭️ [MigrationEngine] Collection '{dir_name}' already migrated to v4. Skipping to protect data.");
                            }
                        }
                    }
                }
            }
        }

        if candidate_dirs.is_empty() {
            return Ok(Vec::new());
        }

        tracing::info!(
            "🔄 [MigrationEngine] Found {} legacy v3.x collection(s) to migrate to v4.0.0 (from {} to {})",
            candidate_dirs.len(),
            legacy_v3_dir.display(),
            v4_data_dir.display()
        );

        let mut reports = Vec::new();

        for (col_name, source_path) in candidate_dirs {
            let start = Instant::now();
            tracing::info!(
                "🚀 [MigrationEngine] Migrating '{col_name}' from {} to v4 format in {}...",
                source_path.display(),
                v4_data_dir.display()
            );

            let target_col_dir = v4_data_dir.join(&col_name);
            let in_place = source_path == target_col_dir
                || match (source_path.canonicalize(), target_col_dir.canonicalize()) {
                    (Ok(p1), Ok(p2)) => p1 == p2,
                    _ => match (
                        source_path.parent().and_then(|p| p.canonicalize().ok()),
                        target_col_dir.parent().and_then(|p| p.canonicalize().ok()),
                    ) {
                        (Some(p1), Some(p2)) => {
                            p1 == p2 && source_path.file_name() == target_col_dir.file_name()
                        }
                        _ => false,
                    },
                };
            let actual_source = if in_place {
                let staging_parent = v4_data_dir.join(".migrating_v3");
                let _ = fs::create_dir_all(&staging_parent);
                let staging_dir = staging_parent.join(&col_name);
                if staging_dir.exists() {
                    let _ = fs::remove_dir_all(&staging_dir);
                }
                if let Err(e) = fs::rename(&source_path, &staging_dir) {
                    tracing::error!("❌ [MigrationEngine] Failed to stage legacy directory '{col_name}' for in-place migration: {e}");
                    continue;
                }
                staging_dir
            } else {
                // A partial attempt starts over; anything else there is kept.
                if target_col_dir.join(IN_PROGRESS).exists() {
                    fs::remove_dir_all(&target_col_dir).map_err(|e| e.to_string())?;
                } else if target_col_dir.exists() {
                    let kept = v4_data_dir.join(format!(".replaced-{col_name}"));
                    tracing::warn!(
                        "[MigrationEngine] '{col_name}' already exists and looks unfinished: \
                         kept as {}",
                        kept.display()
                    );
                    if kept.exists() {
                        fs::remove_dir_all(&kept).map_err(|e| e.to_string())?;
                    }
                    fs::rename(&target_col_dir, &kept).map_err(|e| e.to_string())?;
                }
                source_path.clone()
            };

            match Self::migrate_single_collection(&actual_source, &target_col_dir, &col_name).await
            {
                Ok(vector_count) => {
                    let duration = start.elapsed().as_millis();
                    tracing::info!(
                        "✅ [MigrationEngine] Successfully migrated '{col_name}' ({vector_count} vectors in {duration} ms)"
                    );

                    // Create manifest in target v4 directory
                    let manifest = MigrationManifest {
                        collection_name: col_name.clone(),
                        source_path: source_path.display().to_string(),
                        target_path: target_col_dir.display().to_string(),
                        vector_count,
                        timestamp_epoch_secs: std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap_or_default()
                            .as_secs(),
                        status: "COMPLETED".to_string(),
                    };
                    let manifest_json = serde_json::to_string_pretty(&manifest).unwrap_or_default();
                    let _ = fs::write(
                        target_col_dir.join(".migration_v4_complete.json"),
                        manifest_json,
                    );

                    let _ = fs::remove_file(target_col_dir.join(IN_PROGRESS));

                    // Archive source files to legacy_v3_migrated/{col_name}
                    let _ = fs::create_dir_all(&migrated_archive_dir);
                    let archive_target = migrated_archive_dir.join(&col_name);
                    Self::archive_source_directory(&actual_source, &archive_target);

                    reports.push(MigrationReport {
                        collection_name: col_name,
                        vector_count,
                        duration_ms: duration,
                        error: None,
                    });
                }
                Err(e) => {
                    tracing::error!("❌ [MigrationEngine] Failed to migrate '{col_name}': {e}. Cleaning up partial target directory.");
                    reports.push(MigrationReport {
                        collection_name: col_name.clone(),
                        vector_count: 0,
                        duration_ms: start.elapsed().as_millis(),
                        error: Some(e),
                    });
                    let _ = fs::remove_dir_all(&target_col_dir);
                    if in_place {
                        let _ = fs::rename(&actual_source, &source_path);
                    }
                }
            }
        }

        // Clean up temporary staging directory if empty
        let staging_parent = v4_data_dir.join(".migrating_v3");
        if staging_parent.exists() {
            let _ = fs::remove_dir(&staging_parent);
        }

        Ok(reports)
    }

    /// Takes up in-place conversions that were interrupted after the original was moved to
    /// the staging directory: finished ones are archived, others start over.
    fn resume_in_place(data_dir: &Path, archive: &Path) -> Result<(), String> {
        let staging = data_dir.join(".migrating_v3");
        let Ok(staged) = fs::read_dir(&staging) else {
            return Ok(());
        };
        for source in staged.flatten() {
            let name = source.file_name();
            let target = data_dir.join(&name);
            if target.join(".migration_v4_complete.json").exists() {
                fs::create_dir_all(archive).map_err(|e| e.to_string())?;
                Self::archive_source_directory(&source.path(), &archive.join(&name));
                continue;
            }
            // Nothing served this directory yet: the server starts after the conversion.
            if target.exists() {
                fs::remove_dir_all(&target).map_err(|e| e.to_string())?;
            }
            fs::rename(source.path(), &target).map_err(|e| e.to_string())?;
        }
        let _ = fs::remove_dir(&staging);
        Ok(())
    }

    /// Checks if a directory contains v3.x collection markers (meta.json and/or chunk_*.hyp).
    pub fn is_v3_collection_dir(path: &Path) -> bool {
        if !path.is_dir() {
            return false;
        }
        if path.join(".legacy_migrated").exists()
            || path.join(".migration_v4_complete.json").exists()
        {
            return false;
        }
        // If it contains shard subdirectories (v4 architecture), it is NOT a v3 collection
        if path.join("shard_0").is_dir() {
            return false;
        }
        let meta_file = path.join("meta.json");
        let has_meta = meta_file.exists();

        // Check for chunk_*.hyp or payloads.hyp or wal.log
        let mut has_hyp_files = false;
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.ends_with(".hyp") || name == "wal.log" {
                    has_hyp_files = true;
                    break;
                }
            }
        }

        has_meta || has_hyp_files
    }

    /// Robust archiving of legacy collection to prevent duplicate migrations.
    fn archive_source_directory(source: &Path, target: &Path) {
        if target.exists() {
            let _ = fs::remove_dir_all(target);
        }
        if let Err(e) = fs::rename(source, target) {
            tracing::warn!(
                "⚠️ [MigrationEngine] fs::rename failed ({e}), attempting fallback copy + remove..."
            );
            if Self::copy_dir_all(source, target).is_ok() {
                let _ = fs::remove_dir_all(source);
                tracing::info!(
                    "📦 [MigrationEngine] Archived legacy files to {}",
                    target.display()
                );
            } else {
                // If even copy failed, place a .legacy_migrated sentinel so it is never rescanned
                let _ = fs::write(source.join(".legacy_migrated"), "MIGRATED_TO_V4");
                tracing::warn!(
                    "⚠️ [MigrationEngine] Placed .legacy_migrated sentinel in {}",
                    source.display()
                );
            }
        } else {
            tracing::info!(
                "📦 [MigrationEngine] Archived legacy files to {}",
                target.display()
            );
        }
    }

    fn copy_dir_all(src: &Path, dst: &Path) -> std::io::Result<()> {
        fs::create_dir_all(dst)?;
        for entry in fs::read_dir(src)? {
            let entry = entry?;
            let ty = entry.file_type()?;
            if ty.is_dir() {
                Self::copy_dir_all(&entry.path(), &dst.join(entry.file_name()))?;
            } else {
                fs::copy(entry.path(), dst.join(entry.file_name()))?;
            }
        }
        Ok(())
    }

    /// Migrates a single v3 collection directory to v4.
    async fn migrate_single_collection(
        source_dir: &Path,
        target_dir: &Path,
        col_name: &str,
    ) -> Result<usize, String> {
        fs::create_dir_all(target_dir).map_err(|e| e.to_string())?;
        fs::write(target_dir.join(IN_PROGRESS), b"").map_err(|e| e.to_string())?;

        // 1. Load or synthesize metadata
        let mut meta = if let Ok(m) = CollectionMetadata::load(source_dir) {
            m
        } else {
            CollectionMetadata {
                dimension: Some(128),
                metric: Some("euclidean".to_string()),
                quantization: "none".to_string(),
                sharded: true,
                encrypted: false,
                vector_count: 0,
                shards: None,
                schema: Some(CollectionSchema {
                    components: vec![hyperspace_proto::hyperspace::VectorComponent {
                        name: "default".to_string(),
                        metric: "euclidean".to_string(),
                        full_dimension: 128,
                        weight: 1.0,
                    }],
                    cascade_pipeline: vec![],
                    encrypted: Some(false),
                }),
            }
        };

        // Target collection in v4 is always sharded
        meta.sharded = true;
        meta.save(target_dir).map_err(|e| e.to_string())?;

        let dim = meta.dimension() as usize;
        let metric_str = meta.metric_name().to_lowercase();
        let quant_mode = meta.quantization_mode();
        let schema = meta.get_schema();

        // Load legacy state.json (contains authoritative id_map of live points and last_persisted_clock)
        let state_path = source_dir.join("state.json");
        let mut valid_id_set: Option<std::collections::HashSet<u64>> = None;
        let mut reverse_id_map: HashMap<u32, u32> = HashMap::new();
        let mut loaded_clock: u64 = 0;
        // Written by a 4.3.0+ classic engine: the log no longer has everything, and only
        // the engine itself knows the layout.
        let mut current_format = false;

        if let Ok(s) = fs::read_to_string(&state_path) {
            if let Ok(st) = serde_json::from_str::<serde_json::Value>(&s) {
                if let Some(id_map_obj) = st.get("id_map").and_then(|m| m.as_object()) {
                    let mut set = std::collections::HashSet::with_capacity(id_map_obj.len());
                    for (k, _) in id_map_obj {
                        if let Ok(id) = k.parse::<u64>() {
                            set.insert(id);
                        }
                    }
                    valid_id_set = Some(set);
                }
                if let Some(rev) = st.get("reverse_id_map").and_then(|m| m.as_object()) {
                    for (k, v) in rev {
                        if let (Ok(int_id), Some(ext_id)) = (k.parse::<u32>(), v.as_u64()) {
                            reverse_id_map.insert(int_id, ext_id as u32);
                        }
                    }
                }
                current_format = st.get("wal_applied_through").is_some_and(|v| v.is_u64());
                if let Some(c) = st.get("last_persisted_clock").and_then(|c| c.as_u64()) {
                    loaded_clock = c;
                }
            }
        }

        // 2. Initialize v4 ShardedCollection
        let (rep_tx, _) = tokio::sync::broadcast::channel(128);
        let node_id = "v4_migrator".to_string();

        macro_rules! migrate_with_metric {
            ($M:ty) => {{
                let v4_col = crate::sharded_engine::ShardedCollection::<$M>::new(
                    col_name.to_string(),
                    node_id,
                    target_dir.to_path_buf(),
                    quant_mode,
                    rep_tx,
                    dim,
                    schema,
                    None,
                )
                .await?;

                v4_col.set_importing(true);
                let mut migrated = 0;

                // Priority 1: Ingest via WAL log if present (Lossless f64 fidelity + full metadata + exact clocks)
                let wal_path = source_dir.join("wal.log");
                let mut wal_files = Vec::new();
                if current_format {
                    migrated = Self::copy_collection::<$M>(source_dir, &v4_col, quant_mode, dim)
                        .await?;
                } else if wal_path.exists() && fs::metadata(&wal_path).map(|m| m.len()).unwrap_or(0) > 0 {
                    wal_files = hyperspace_store::wal::Wal::frozen_segments(&wal_path)
                        .into_iter()
                        .map(|(_, p)| p)
                        .chain([wal_path.clone()])
                        .collect();
                }

                let mut wal_has_entries = false;
                for file in &wal_files {
                    let mut entries = crate::storage_util::replay_stream(file);
                    while let Some(entry) = entries.recv().await {
                        let entry = entry?;
                        wal_has_entries = true;
                        match entry {
                            hyperspace_store::wal::WalEntry::Insert {
                                id,
                                mut vector,
                                metadata,
                                logical_clock,
                            } => {
                                let id_u64 = id as u64;
                                // Issue #19 FIX: Filter out deleted points!
                                // Points present in WAL but absent from state.json id_map
                                // with logical_clock <= loaded_clock were deleted in v3.
                                if let Some(ref live_ids) = valid_id_set {
                                    if (loaded_clock == 0 || logical_clock <= loaded_clock)
                                        && !live_ids.contains(&id_u64)
                                    {
                                        continue;
                                    }
                                }

                                if vector.len() < dim {
                                    vector.resize(dim, 0.0);
                                } else if vector.len() > dim {
                                    vector.truncate(dim);
                                }
                                for val in &mut vector {
                                    if !val.is_finite() {
                                        *val = 0.0;
                                    }
                                }

                                v4_col
                                    .insert(
                                        &vector,
                                        id,
                                        metadata,
                                        logical_clock,
                                        hyperspace_core::Durability::Default,
                                    )
                                    .await?;
                                migrated += 1;
                            }
                            hyperspace_store::wal::WalEntry::Insert64 {
                                id,
                                mut vector,
                                metadata,
                                logical_clock,
                            } => {
                                if let Some(ref live_ids) = valid_id_set {
                                    if (loaded_clock == 0 || logical_clock <= loaded_clock)
                                        && !live_ids.contains(&id)
                                    {
                                        continue;
                                    }
                                }

                                if vector.len() < dim {
                                    vector.resize(dim, 0.0);
                                } else if vector.len() > dim {
                                    vector.truncate(dim);
                                }
                                for val in &mut vector {
                                    if !val.is_finite() {
                                        *val = 0.0;
                                    }
                                }

                                v4_col
                                    .insert_u64(
                                        &vector,
                                        id,
                                        metadata,
                                        logical_clock,
                                        hyperspace_core::Durability::Default,
                                    )
                                    .await?;
                                migrated += 1;
                            }
                            hyperspace_store::wal::WalEntry::Delete { id, .. } => {
                                // u32 ids are stored unchanged, larger ones per shard.
                                match u32::try_from(id) {
                                    Ok(id) => v4_col.delete(id).await?,
                                    Err(_) => v4_col.delete_u64(id).await?,
                                }
                                if migrated > 0 {
                                    migrated -= 1;
                                }
                            }
                            hyperspace_store::wal::WalEntry::UpdatePayload { id, metadata, .. } => {
                                let _ = v4_col.update_payload(id as u32, metadata).await;
                            }
                        }
                    }
                }
                if !wal_has_entries && !current_format {
                    // Priority 2: Fallback to reading chunk_*.hyp and state.json
                    let element_size = Self::calculate_element_size(quant_mode, dim);
                    let legacy_store = VectorStore::new(source_dir, element_size);
                    let mut total_vectors = legacy_store.count();

                    if let Some(max_int) = reverse_id_map.keys().copied().max() {
                        total_vectors = total_vectors.max((max_int as usize) + 1);
                    }

                    if let Some(ref live_ids) = valid_id_set {
                        total_vectors = total_vectors.max(live_ids.len());
                    }

                    if element_size > 0 {
                        let chunk_0 = source_dir.join("chunk_0.hyp");
                        if chunk_0.exists() {
                            if let Ok(file_bytes) = fs::read(&chunk_0) {
                                if let Some(last_pos) = file_bytes.iter().rposition(|&b| b != 0) {
                                    total_vectors = total_vectors.max((last_pos / element_size) + 1);
                                }
                            }
                        }
                    }

                    let legacy_payload_path = source_dir.join("payloads.hyp");
                    let payload_store = if legacy_payload_path.exists() {
                        hyperspace_store::PayloadStore::open(source_dir, 3).ok().map(Arc::new)
                    } else {
                        None
                    };

                    for i in 0..total_vectors {
                        let internal_id = i as u32;
                        // Issue #19 FIX: Do NOT fallback with unwrap_or(internal_id) if reverse_id_map exists!
                        // A missing entry indicates the point was deleted in v3.
                        let external_id = if !reverse_id_map.is_empty() {
                            match reverse_id_map.get(&internal_id) {
                                Some(&ext_id) => ext_id,
                                None => continue, // Deleted in v3!
                            }
                        } else if let Some(ref live_ids) = valid_id_set {
                            if !live_ids.contains(&(internal_id as u64)) {
                                continue;
                            }
                            internal_id
                        } else {
                            internal_id
                        };

                        if let Some(ref live_ids) = valid_id_set {
                            if !live_ids.contains(&(external_id as u64)) {
                                continue;
                            }
                        }

                        let raw_bytes = legacy_store.get(internal_id);
                        if raw_bytes.len() < element_size {
                            continue;
                        }

                        let coords = Self::decode_legacy_vector(raw_bytes, quant_mode, dim, &metric_str);

                        let mut meta_map = HashMap::new();
                        if let Some(ref p_store) = payload_store {
                            if let Ok(Some(bytes)) = p_store.fetch_blocking(internal_id) {
                                if let Ok(text) = String::from_utf8(bytes) {
                                    meta_map.insert("payload".to_string(), text);
                                }
                            }
                        }

                        v4_col
                            .insert(
                                &coords,
                                external_id,
                                meta_map,
                                (i as u64) + 1,
                                hyperspace_core::Durability::Default,
                            )
                            .await?;
                        migrated += 1;
                    }
                }

                // 3. Guarantee all asynchronous background indexing drains and persists snapshot to disk
                v4_col.flush_and_snapshot().await?;
                v4_col.set_importing(false);
                migrated
            }};
        }

        let migrated_count = match metric_str.as_str() {
            "poincare" => migrate_with_metric!(PoincareMetric),
            "cosine" => migrate_with_metric!(CosineMetric),
            "lorentz" => migrate_with_metric!(LorentzMetric),
            "hybrid" => migrate_with_metric!(HybridMetric),
            _ => migrate_with_metric!(EuclideanMetric),
        };

        Ok(migrated_count)
    }

    /// Copies every point and payload of a single-shard collection of the current format.
    async fn copy_collection<M: hyperspace_core::Metric>(
        source_dir: &Path,
        target: &crate::sharded_engine::ShardedCollection<M>,
        quant_mode: hyperspace_core::QuantizationMode,
        dim: usize,
    ) -> Result<usize, String> {
        use hyperspace_core::Collection;
        let (tx, _) = tokio::sync::broadcast::channel(16);
        let schema = CollectionMetadata::load(source_dir)
            .map_err(|e| format!("Cannot read meta.json: {e}"))?
            .get_schema();
        let source = crate::collection::CollectionImpl::<M>::new(
            "migration".to_string(),
            "v4_migrator".to_string(),
            source_dir.to_path_buf(),
            source_dir.join("wal.log"),
            quant_mode,
            tx,
            dim,
            schema,
        )
        .await
        .map_err(|e| e.to_string())?;
        let mut copied = 0;
        for ids in source.point_ids().chunks(1_000) {
            let points: Vec<_> = source
                .get_points(ids)
                .into_iter()
                .map(|(id, vector, meta)| (vector, id, meta))
                .collect();
            if points.len() != ids.len() {
                return Err(format!(
                    "{} points could not be read",
                    ids.len() - points.len()
                ));
            }
            let clock = source.last_clock();
            target
                .insert_batch(points, clock, hyperspace_core::Durability::Default)
                .await?;
            let payloads: Vec<(u32, Vec<u8>)> = ids
                .iter()
                .copied()
                .zip(source.fetch_payloads(ids).await)
                .filter_map(|(id, blob)| Some((id, blob?)))
                .collect();
            if !payloads.is_empty() {
                target.insert_payload_batch(payloads).await?;
            }
            copied += ids.len();
        }
        Ok(copied)
    }

    /// Calculates legacy element size in bytes matching v3 storage format.
    pub fn calculate_element_size(
        quant_mode: hyperspace_core::QuantizationMode,
        dim: usize,
    ) -> usize {
        match quant_mode {
            hyperspace_core::QuantizationMode::RaBitQ => hyperspace_core::rabitq::code_size(dim),
            hyperspace_core::QuantizationMode::RaBitQ4 => {
                hyperspace_core::rabitq::code_size_bits(dim, 4)
            }
            hyperspace_core::QuantizationMode::RaBitQ2 => {
                hyperspace_core::rabitq::code_size_bits(dim, 2)
            }
            hyperspace_core::QuantizationMode::PQ4 => {
                hyperspace_core::pq4::code_size(hyperspace_core::pq4::default_num_subvectors(dim))
            }
            hyperspace_core::QuantizationMode::ScalarI8 => dim + 4,
            hyperspace_core::QuantizationMode::Binary => dim.div_ceil(8) + 4,
            hyperspace_core::QuantizationMode::AsymmetricHybrid801 => {
                if dim > 33 {
                    33 * 4 + (dim - 33) + 4
                } else {
                    dim * 4 + 4
                }
            }
            hyperspace_core::QuantizationMode::AsymmetricHybridLowBit => {
                if dim > 33 {
                    let euc_dim = dim - 33;
                    let num_blocks = euc_dim.div_ceil(16);
                    33 * 4 + 4 + num_blocks * 12
                } else {
                    dim * 4 + 4
                }
            }
            hyperspace_core::QuantizationMode::AsymmetricHybridExtreme => {
                if dim > 33 {
                    let euc_dim = dim - 33;
                    33 * 4 + 4 + euc_dim.div_ceil(8)
                } else {
                    dim * 4 + 4
                }
            }
            hyperspace_core::QuantizationMode::ScalarI4 => {
                let head_dim = if dim == 801 { 33 } else { 0 };
                let tail_dim = dim.saturating_sub(head_dim);
                head_dim * 4 + 4 + tail_dim.div_ceil(16) * 12
            }
            hyperspace_core::QuantizationMode::Turbo => {
                let head_dim = if dim == 801 { 33 } else { 0 };
                let tail_dim = dim.saturating_sub(head_dim);
                head_dim * 4 + 4 + tail_dim.div_ceil(2) + 4
            }
            hyperspace_core::QuantizationMode::Ternary => {
                let head_dim = if dim == 801 { 33 } else { 0 };
                let tail_dim = dim.saturating_sub(head_dim);
                head_dim * 4 + 2 * tail_dim.div_ceil(8) + 8
            }
            hyperspace_core::QuantizationMode::ProductQuantization
            | hyperspace_core::QuantizationMode::OPQ => {
                hyperspace_core::pq::default_num_subvectors(dim)
            }
            hyperspace_core::QuantizationMode::None => dim * 8,
        }
    }

    /// Decodes raw quantized bytes into finite float coordinates.
    pub fn decode_legacy_vector(
        raw_bytes: &[u8],
        quant_mode: hyperspace_core::QuantizationMode,
        dim: usize,
        metric_str: &str,
    ) -> Vec<f64> {
        let mut coords = match quant_mode {
            hyperspace_core::QuantizationMode::AsymmetricHybridLowBit => {
                let lorentz_dim = 33.min(dim);
                let mut vec = Vec::with_capacity(dim);
                if raw_bytes.len() < lorentz_dim * 4 + 4 {
                    vec.resize(dim, 0.0);
                    return vec;
                }
                for i in 0..lorentz_dim {
                    let mut buf = [0u8; 4];
                    buf.copy_from_slice(&raw_bytes[i * 4..(i + 1) * 4]);
                    vec.push(f32::from_le_bytes(buf) as f64);
                }
                let mut sc_bytes = [0u8; 4];
                sc_bytes.copy_from_slice(&raw_bytes[lorentz_dim * 4..lorentz_dim * 4 + 4]);
                let scales_count = u32::from_le_bytes(sc_bytes) as usize;
                let scales_offset = lorentz_dim * 4 + 4;
                let mut scales = Vec::with_capacity(scales_count);
                for i in 0..scales_count {
                    let offset = scales_offset + i * 4;
                    if offset + 4 <= raw_bytes.len() {
                        let mut buf = [0u8; 4];
                        buf.copy_from_slice(&raw_bytes[offset..offset + 4]);
                        scales.push(f32::from_le_bytes(buf));
                    } else {
                        scales.push(1.0);
                    }
                }
                let packed_offset = scales_offset + scales_count * 4;
                let euclidean_packed = if packed_offset <= raw_bytes.len() {
                    &raw_bytes[packed_offset..]
                } else {
                    &[]
                };
                for b in 0..scales_count {
                    let scale = scales.get(b).copied().unwrap_or(1.0) as f64;
                    for i in 0..16 {
                        let pair_idx = i / 2;
                        let is_second = i % 2 == 1;
                        let byte_offset = b * 8 + pair_idx;
                        let byte = euclidean_packed.get(byte_offset).copied().unwrap_or(0);
                        let u_val = if is_second { byte & 0x0F } else { byte >> 4 };
                        let val = (u_val as i8) - 8;
                        vec.push(val as f64 * scale);
                        if vec.len() >= dim {
                            break;
                        }
                    }
                    if vec.len() >= dim {
                        break;
                    }
                }
                vec.resize(dim, 0.0);
                vec
            }
            hyperspace_core::QuantizationMode::AsymmetricHybrid801 => {
                let lorentz_dim = 33.min(dim);
                let mut vec = Vec::with_capacity(dim);
                if raw_bytes.len() < lorentz_dim * 4 + 4 {
                    vec.resize(dim, 0.0);
                    return vec;
                }
                for i in 0..lorentz_dim {
                    let mut buf = [0u8; 4];
                    buf.copy_from_slice(&raw_bytes[i * 4..(i + 1) * 4]);
                    vec.push(f32::from_le_bytes(buf) as f64);
                }
                let euc_bytes = &raw_bytes[lorentz_dim * 4 + 4..];
                for &b in euc_bytes {
                    let val = (b as i8) as f64 / 127.0;
                    vec.push(val);
                    if vec.len() >= dim {
                        break;
                    }
                }
                vec.resize(dim, 0.0);
                vec
            }
            hyperspace_core::QuantizationMode::ScalarI8 => {
                let mut vec = Vec::with_capacity(dim);
                let coords_len = if raw_bytes.len() >= 4 {
                    raw_bytes.len() - 4
                } else {
                    raw_bytes.len()
                };
                let alpha = if raw_bytes.len() >= coords_len + 4 {
                    let mut buf = [0u8; 4];
                    buf.copy_from_slice(&raw_bytes[coords_len..coords_len + 4]);
                    f32::from_le_bytes(buf) as f64
                } else {
                    1.0
                };
                for i in 0..dim.min(coords_len) {
                    let val = (raw_bytes[i] as i8) as f64 / 127.0;
                    let c = if metric_str == "lorentz" {
                        val * alpha
                    } else {
                        val
                    };
                    vec.push(c);
                }
                vec.resize(dim, 0.0);
                vec
            }
            hyperspace_core::QuantizationMode::Ternary => {
                let head_dim = if dim == 801 { 33 } else { 0 };
                let t = hyperspace_core::vector::TernaryHyperVector::from_bytes(
                    raw_bytes, dim, head_dim,
                );
                t.reconstruct_unrotated(dim)
            }
            hyperspace_core::QuantizationMode::None => {
                let mut vec = Vec::with_capacity(dim);
                if raw_bytes.len() >= dim * 8 {
                    for d in 0..dim {
                        let mut b = [0u8; 8];
                        b.copy_from_slice(&raw_bytes[d * 8..(d + 1) * 8]);
                        let f = f64::from_le_bytes(b);
                        vec.push(if f.is_finite() { f } else { 0.0 });
                    }
                } else if raw_bytes.len() >= dim * 4 {
                    for d in 0..dim {
                        let mut b = [0u8; 4];
                        b.copy_from_slice(&raw_bytes[d * 4..(d + 1) * 4]);
                        let f = f32::from_le_bytes(b) as f64;
                        vec.push(if f.is_finite() { f } else { 0.0 });
                    }
                } else {
                    vec.resize(dim, 0.0);
                }
                vec
            }
            _ => {
                let mut vec = Vec::with_capacity(dim);
                if raw_bytes.len() >= dim * 8 {
                    for d in 0..dim {
                        let mut b = [0u8; 8];
                        b.copy_from_slice(&raw_bytes[d * 8..(d + 1) * 8]);
                        let f = f64::from_le_bytes(b);
                        vec.push(if f.is_finite() { f } else { 0.0 });
                    }
                } else {
                    vec.resize(dim, 0.0);
                }
                vec
            }
        };

        // Strict guarantee: all values must be finite numbers
        for val in &mut coords {
            if !val.is_finite() {
                *val = 0.0;
            }
        }

        coords
    }
}

#[cfg(test)]
mod tests;
