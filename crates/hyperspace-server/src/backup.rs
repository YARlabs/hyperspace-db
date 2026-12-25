//! Backups made while the server runs, and their restoration.
//!
//! A backup is a directory `<HS_BACKUP_DIR>/<time>/` laid out like a data directory, plus
//! `backup.json`. It is written under a hidden name and renamed when complete, so whatever
//! has a visible name can be restored. Writers of a shard are paused while its changing
//! files are copied; searches are not. Every shard is copied in one state of its own:
//! points written while a backup runs may or may not be in it.
//!
//! With `HS_BACKUP_KEY` everything but the manifest is encrypted (see [`encryption`]).
//!
//! One collection can be restored under a free name by a running server, everything by
//! `hyperspace-server data restore` while the server is stopped.

mod encryption;

use crate::manager::CollectionManager;
use crate::replication::Event;
use crate::storage_util::{available, copy_tree, dir_size, disk_usage, write_atomic};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

const MANIFEST: &str = "backup.json";
/// Hidden, so neither a collection nor part of the copy that an upgrade makes.
const DEFAULT_DIR: &str = ".backups";
/// Where a backup is put together before it is encrypted: beside the data, which is not
/// encrypted either, so that nothing readable reaches the backup directory.
const STAGING: &str = ".backup-staging";

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct BackedUpCollection {
    /// Internal name, `{user}_{collection}`.
    pub name: String,
    pub vectors: usize,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct BackupInfo {
    #[serde(default)]
    pub name: String,
    pub created_at: u64,
    /// Version of the server that made it.
    pub version: String,
    pub bytes: u64,
    #[serde(default)]
    pub encrypted: bool,
    pub collections: Vec<BackedUpCollection>,
}

/// State of the current or last backup of this process.
#[derive(Default)]
pub struct Backups {
    running: AtomicBool,
    last_error: parking_lot::Mutex<Option<String>>,
}

impl Backups {
    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Acquire)
    }

    pub fn last_error(&self) -> Option<String> {
        self.last_error.lock().clone()
    }

    /// `None` while another backup runs.
    fn begin(&self) -> Option<Running<'_>> {
        (!self.running.swap(true, Ordering::AcqRel)).then_some(Running(self))
    }
}

struct Running<'a>(&'a Backups);

impl Drop for Running<'_> {
    fn drop(&mut self) {
        self.0.running.store(false, Ordering::Release);
    }
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Where the backups of the data in `data_dir` are.
pub fn root(data_dir: &Path) -> PathBuf {
    std::env::var("HS_BACKUP_DIR")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .map_or_else(|| data_dir.join(DEFAULT_DIR), PathBuf::from)
}

/// The directory of an existing backup. The name comes from requests.
fn existing(root: &Path, name: &str) -> Result<PathBuf, String> {
    let plain = !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    let dir = root.join(name);
    if !plain || !dir.join(MANIFEST).exists() {
        return Err(format!("There is no backup '{}'", name.escape_debug()));
    }
    Ok(dir)
}

fn read(dir: &Path) -> Result<BackupInfo, String> {
    let path = dir.join(MANIFEST);
    let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut info: BackupInfo =
        serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    info.name = dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    Ok(info)
}

/// Complete backups, newest first.
pub fn list(root: &Path) -> Vec<BackupInfo> {
    let mut found: Vec<BackupInfo> = std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
        .filter_map(|e| read(&e.path()).ok())
        .collect();
    found.sort_by(|a, b| b.created_at.cmp(&a.created_at).then(b.name.cmp(&a.name)));
    found
}

pub fn delete(root: &Path, name: &str) -> Result<(), String> {
    let dir = existing(root, name)?;
    // Without its manifest it no longer counts as a backup, whatever happens next.
    std::fs::remove_file(dir.join(MANIFEST))
        .and_then(|()| std::fs::remove_dir_all(&dir))
        .map_err(|e| format!("{}: {e}", dir.display()))
}

/// Backs up everything. Fails when any collection cannot be copied: a backup that silently
/// lacks one would be worse than none.
pub async fn create(manager: &CollectionManager) -> Result<BackupInfo, String> {
    let _running = manager.backups.begin().ok_or("Another backup is running")?;
    let result = make(manager).await;
    *manager.backups.last_error.lock() = result.as_ref().err().cloned();
    match &result {
        Ok(info) => tracing::info!(
            "Backup {} complete: {} collections, {:.2} GB",
            info.name,
            info.collections.len(),
            info.bytes as f64 / f64::from(1 << 30)
        ),
        Err(e) => tracing::error!("Backup failed: {e}"),
    }
    result
}

async fn make(manager: &CollectionManager) -> Result<BackupInfo, String> {
    let key = encryption::Key::from_env()?;
    let data = manager.base_path().to_path_buf();
    let root = root(&data);
    std::fs::create_dir_all(&root).map_err(|e| format!("{}: {e}", root.display()))?;
    let need: u64 = manager
        .list_stored()
        .iter()
        .map(|name| disk_usage(&data.join(name)))
        .sum();
    // Filling the disk would stop the database itself.
    let reserve = (need / 10).max(256 << 20);
    let places = [Some(&root), key.is_some().then_some(&data)];
    for place in places.into_iter().flatten() {
        let Some(free) = available(place).filter(|&free| free < need + reserve) else {
            continue;
        };
        let gb = |bytes: u64| bytes as f64 / f64::from(1 << 30);
        return Err(format!(
            "{} has {:.1} GB free, a backup needs up to {:.1} GB. Set HS_BACKUP_DIR to a larger \
             disk or delete old backups",
            place.display(),
            gb(free),
            gb(need + reserve)
        ));
    }
    let created_at = now();
    let name = chrono::DateTime::from_timestamp(created_at as i64, 0)
        .unwrap_or_default()
        .format("%Y%m%d-%H%M%S")
        .to_string();
    let target = root.join(&name);
    if target.exists() {
        return Err(format!("Backup '{name}' was made this very second"));
    }
    let partial = root.join(format!(".{name}.partial"));
    let staging = data.join(STAGING);
    let result = match key {
        None => fill(manager, &data, &partial, created_at).await,
        Some(key) => match fill(manager, &data, &staging, created_at).await {
            Ok(info) => {
                let (from, to) = (staging.clone(), partial.clone());
                tokio::task::spawn_blocking(move || encrypt(&key, &from, &to, info))
                    .await
                    .unwrap_or_else(|e| Err(e.to_string()))
            }
            Err(e) => Err(e),
        },
    };
    if staging.exists() {
        std::fs::remove_dir_all(&staging).map_err(|e| format!("{}: {e}", staging.display()))?;
    }
    let finished = result.and_then(|mut info| {
        std::fs::rename(&partial, &target)
            .and_then(|()| hyperspace_store::wal::sync_dir(&root))
            .map_err(|e| format!("{}: {e}", target.display()))?;
        info.name = name;
        Ok(info)
    });
    if finished.is_err() {
        let _ = std::fs::remove_dir_all(&partial);
    }
    finished
}

async fn fill(
    manager: &CollectionManager,
    data: &Path,
    to: &Path,
    created_at: u64,
) -> Result<BackupInfo, String> {
    let _ = std::fs::remove_dir_all(to);
    std::fs::create_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?;
    let mut collections = Vec::new();
    for name in manager.list_stored() {
        let vectors = manager
            .back_up_collection(&name, &to.join(&name))
            .await
            .map_err(|e| format!("Collection '{name}': {e}"))?;
        // `None`: deleted since it was listed.
        if let Some(vectors) = vectors {
            collections.push(BackedUpCollection { name, vectors });
        }
    }
    let (data, to) = (data.to_path_buf(), to.to_path_buf());
    tokio::task::spawn_blocking(move || {
        for entry in std::fs::read_dir(&data)
            .map_err(|e| format!("{}: {e}", data.display()))?
            .flatten()
        {
            let file = entry.file_name().to_string_lossy().into_owned();
            let path = entry.path();
            if !path.is_file() || file.starts_with('.') || file.ends_with(".tmp") {
                continue;
            }
            let copied = if file == crate::security::FILE {
                crate::security::copy_to(&path, &to.join(&file))
            } else {
                copy_tree(&path, &to.join(&file)).map_err(|e| e.to_string())
            };
            copied.map_err(|e| format!("{}: {e}", path.display()))?;
        }
        let info = BackupInfo {
            name: String::new(),
            created_at,
            version: env!("CARGO_PKG_VERSION").to_string(),
            bytes: dir_size(&to),
            encrypted: false,
            collections,
        };
        write_manifest(&to, &info)?;
        Ok(info)
    })
    .await
    .map_err(|e| e.to_string())?
}

fn write_manifest(dir: &Path, info: &BackupInfo) -> Result<(), String> {
    let json = serde_json::to_vec_pretty(info).map_err(|e| e.to_string())?;
    write_atomic(&dir.join(MANIFEST), &json).map_err(|e| e.to_string())
}

fn encrypt(
    key: &encryption::Key,
    from: &Path,
    to: &Path,
    mut info: BackupInfo,
) -> Result<BackupInfo, String> {
    if to.exists() {
        std::fs::remove_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?;
    }
    encryption::encrypt_tree(key, from, to)?;
    info.encrypted = true;
    info.bytes = dir_size(to);
    write_manifest(to, &info)?;
    Ok(info)
}

/// Writes a backup, or only its collection `part`, readable to the directory `to`.
fn extract(backup: &Path, part: Option<&str>, to: &Path) -> Result<(), String> {
    if read(backup)?.encrypted {
        let key = encryption::Key::from_env()?
            .ok_or("This backup is encrypted: set HS_BACKUP_KEY to its key")?;
        encryption::decrypt_tree(&key, backup, part, to)?;
    } else {
        let from = part.map_or_else(|| backup.to_path_buf(), |p| backup.join(p));
        copy_tree(&from, to).map_err(|e| format!("Cannot copy {}: {e}", from.display()))?;
    }
    match std::fs::remove_file(to.join(MANIFEST)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
        _ => Ok(()),
    }
}

/// The internal name in a backup for `name`, which may lack the owner: `own` is `name` with it.
pub fn find_collection(
    manager: &CollectionManager,
    backup: &str,
    name: &str,
    own: &str,
) -> Result<String, String> {
    let dir = existing(&root(manager.base_path()), backup)?;
    let names: Vec<String> = read(&dir)?
        .collections
        .into_iter()
        .map(|c| c.name)
        .collect();
    [name, own]
        .into_iter()
        .find(|wanted| names.iter().any(|n| n == wanted))
        .map(str::to_string)
        .ok_or_else(|| {
            format!(
                "Backup '{backup}' has no collection '{}', only: {}",
                name.escape_debug(),
                names.join(", ")
            )
        })
}

/// Restores `collection` (internal name) of a backup as `target` (internal, must be free).
pub async fn restore_collection(
    manager: &CollectionManager,
    backup: &str,
    collection: &str,
    target: &str,
) -> Result<(), String> {
    let dir = existing(&root(manager.base_path()), backup)?;
    let name = collection.to_string();
    manager
        .adopt_directory(target, move |to| extract(&dir, Some(&name), to))
        .await?;
    // Followers learn about it by synchronizing again.
    manager.announce(Event::Resync);
    tracing::info!("Collection '{collection}' of backup {backup} restored as '{target}'");
    Ok(())
}

/// Makes backups every `HS_BACKUP_INTERVAL_HOURS` and keeps the newest `HS_BACKUP_KEEP` (7).
pub fn spawn_schedule(manager: &Arc<CollectionManager>) {
    let number = |key: &str| {
        std::env::var(key)
            .ok()
            .and_then(|v| v.trim().parse::<f64>().ok())
            .filter(|v| v.is_finite() && *v > 0.0)
    };
    let Some(hours) = number("HS_BACKUP_INTERVAL_HOURS") else {
        return;
    };
    let keep = number("HS_BACKUP_KEEP").map_or(7, |v| (v as usize).max(1));
    let interval = Duration::from_secs_f64((hours * 3600.0).clamp(1.0, 1e9));
    let manager = Arc::downgrade(manager);
    tracing::info!("Backups every {hours} h, the newest {keep} are kept");
    tokio::spawn(async move {
        loop {
            let Some(strong) = manager.upgrade() else {
                return;
            };
            let root = root(strong.base_path());
            let age = list(&root)
                .first()
                .map(|b| Duration::from_secs(now().saturating_sub(b.created_at)));
            // Also right after a start, so restarts do not put backups off for ever.
            if age.is_none_or(|age| age >= interval) && create(&strong).await.is_ok() {
                for old in list(&root).iter().skip(keep) {
                    if let Err(e) = delete(&root, &old.name) {
                        tracing::error!("Old backup not deleted: {e}");
                    }
                }
            }
            drop(strong);
            let wait = age.map_or(interval, |age| interval.saturating_sub(age));
            // A failed backup is tried again in a while, not at once.
            tokio::time::sleep(wait.clamp(Duration::from_secs(1), interval)).await;
        }
    });
}

/// What `hyperspace-server data backups` prints.
pub fn describe(data_dir: &Path) -> String {
    let root = root(data_dir);
    use std::fmt::Write;
    let mut text = format!("Backups in {}:\n", root.display());
    for b in list(&root) {
        let time = chrono::DateTime::from_timestamp(b.created_at as i64, 0).unwrap_or_default();
        let vectors: usize = b.collections.iter().map(|c| c.vectors).sum();
        let _ = writeln!(
            text,
            "  {}  {}  {} collections, {vectors} vectors, {:.2} GB (version {})",
            b.name,
            time.format("%Y-%m-%d %H:%M UTC"),
            b.collections.len(),
            b.bytes as f64 / f64::from(1 << 30),
            b.version
        );
    }
    text
}

/// Replaces all data with a backup while the server is stopped. Returns where the data that
/// was there is kept.
pub fn restore_all(data_dir: &Path, name: &str) -> Result<PathBuf, String> {
    let dir = existing(&root(data_dir), name)?;
    let bytes = read(&dir)?.bytes;
    crate::upgrade::replace_with(data_dir, bytes, |to| extract(&dir, None, to))
}
