//! Opening data directories of earlier releases, and going back.
//!
//! Collections of 4.0 and later are upgraded where they are when they are opened. Because
//! older servers cannot read the result, the whole directory is copied to
//! `.before-<version>` first; `hyperspace-server data rollback` puts that copy back.
//! (Collections of 3.x are converted by [`crate::migration`].)
//!
//! `storage.json` names the format. It is written once every collection has been opened, so
//! an interrupted or failed upgrade is taken up again at the next start, and the first copy
//! is never overwritten.

use crate::storage_util::{available, copy_tree, write_atomic};
use hyperspace_store::wal::sync_dir;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Increase when a release writes something the previous one cannot read.
const FORMAT: u32 = 2;
const MARKER: &str = "storage.json";
const BACKUP: &str = ".before-4.3.0";
const BACKUP_TMP: &str = ".before-4.3.0.tmp";
/// Current data on its way out, and the copy on its way in, during a rollback.
const LEAVING: &str = ".rollback-leaving";
const RETURNING: &str = ".rollback-returning";
/// Copy of a backup that is about to be restored.
const INCOMING: &str = ".restore-incoming";
const INCOMING_TMP: &str = ".restore-incoming.tmp";

#[derive(Serialize, Deserialize)]
struct Marker {
    format: u32,
    written_by: String,
}

fn text(path: &Path, e: &std::io::Error) -> String {
    format!("{}: {e}", path.display())
}

fn read_marker(dir: &Path) -> Result<Option<Marker>, String> {
    let path = dir.join(MARKER);
    match std::fs::read(&path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|e| format!("{}: {e}", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(text(&path, &e)),
    }
}

/// Everything in a data directory except hidden entries (copies, temporary files) and
/// collections that the 3.x conversion has already archived.
fn entries(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(|e| text(dir, &e))? {
        let entry = entry.map_err(|e| text(dir, &e))?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if !name.starts_with('.') && name != "legacy_v3_migrated" && name != "lost+found" {
            found.push(entry.path());
        }
    }
    Ok(found)
}

fn size(path: &Path) -> std::io::Result<u64> {
    if !path.is_dir() {
        return Ok(path.metadata()?.len());
    }
    let mut total = 0;
    for entry in std::fs::read_dir(path)? {
        total += size(&entry?.path())?;
    }
    Ok(total)
}

fn gib(bytes: u64) -> f64 {
    bytes as f64 / f64::from(1 << 30)
}

/// An upgrade that has begun; [`Upgrade::finish`] completes it.
pub struct Upgrade {
    dir: PathBuf,
}

/// Call before anything in `dir` is opened. Returns `None` if the data is current.
pub fn begin(dir: &Path) -> Result<Option<Upgrade>, String> {
    let backup = !std::env::var("HS_UPGRADE_BACKUP")
        .is_ok_and(|v| matches!(v.to_lowercase().as_str(), "0" | "false" | "no" | "off"));
    begin_with(dir, backup)
}

fn begin_with(dir: &Path, backup: bool) -> Result<Option<Upgrade>, String> {
    std::fs::create_dir_all(dir).map_err(|e| text(dir, &e))?;
    if dir.join(LEAVING).exists() || dir.join(RETURNING).exists() {
        return Err(
            "A rollback or restore was interrupted: run the same `hyperspace-server data` command \
             again"
                .to_string(),
        );
    }
    match read_marker(dir)? {
        Some(m) if m.format == FORMAT => return Ok(None),
        Some(m) if m.format > FORMAT => {
            return Err(format!(
                "{} was written by HyperspaceDB {}, which is newer than this server ({}). Use \
                 that version or a later one",
                dir.display(),
                m.written_by,
                env!("CARGO_PKG_VERSION")
            ))
        }
        _ => {}
    }
    let upgrade = Upgrade {
        dir: dir.to_path_buf(),
    };
    let old = entries(dir)?;
    if !old.iter().any(|p| p.is_dir()) {
        upgrade.write_marker()?;
        return Ok(None);
    }
    if dir.join(BACKUP).exists() {
        tracing::info!("Continuing the upgrade; the original data is in {BACKUP}");
    } else if backup {
        upgrade.back_up(&old)?;
    } else {
        tracing::warn!("Upgrading the data without a copy (HS_UPGRADE_BACKUP=false)");
    }
    Ok(Some(upgrade))
}

impl Upgrade {
    fn write_marker(&self) -> Result<(), String> {
        let marker = Marker {
            format: FORMAT,
            written_by: env!("CARGO_PKG_VERSION").to_string(),
        };
        let json = serde_json::to_vec_pretty(&marker).map_err(|e| e.to_string())?;
        write_atomic(&self.dir.join(MARKER), &json).map_err(|e| text(&self.dir, &e))
    }

    fn back_up(&self, old: &[PathBuf]) -> Result<(), String> {
        let tmp = self.dir.join(BACKUP_TMP);
        if tmp.exists() {
            std::fs::remove_dir_all(&tmp).map_err(|e| text(&tmp, &e))?;
        }
        let mut need = 0;
        for path in old {
            need += size(path).map_err(|e| text(path, &e))?;
        }
        // Leave room for the server itself.
        let reserve = (need / 10).max(256 << 20);
        if let Some(free) = available(&self.dir).filter(|&free| free < need + reserve) {
            return Err(format!(
                "The data was written by an earlier version. Upgrading it needs {:.1} GB for a \
                 copy, but only {:.1} GB are free. Nothing was changed. Free some space, or make \
                 your own backup and set HS_UPGRADE_BACKUP=false",
                gib(need + reserve),
                gib(free)
            ));
        }
        tracing::info!(
            "The data was written by an earlier version: copying {:.2} GB to {BACKUP} before the \
             upgrade",
            gib(need)
        );
        let copied = (|| {
            std::fs::create_dir(&tmp)?;
            for path in old {
                copy_tree(path, &tmp.join(path.file_name().unwrap_or_default()))?;
            }
            sync_dir(&tmp)?;
            std::fs::rename(&tmp, self.dir.join(BACKUP))?;
            sync_dir(&self.dir)
        })();
        copied.map_err(|e| {
            let _ = std::fs::remove_dir_all(&tmp);
            format!("Cannot copy the data before the upgrade: {e}. Nothing was changed")
        })
    }

    /// Call after every collection was opened; `failed` are those that could not be.
    pub fn finish(self, failed: &[String]) -> Result<(), String> {
        if !failed.is_empty() {
            tracing::error!(
                "Upgrade incomplete, the next start tries again. Not opened: {}. The original \
                 data is unchanged in {}",
                failed.join(", "),
                self.dir.join(BACKUP).display()
            );
            return Ok(());
        }
        self.write_marker()?;
        if self.dir.join(BACKUP).exists() {
            tracing::info!(
                "Upgrade finished. To return to the earlier version, stop the server and run \
                 `hyperspace-server data rollback`. Once you do not need that any more, delete {}",
                self.dir.join(BACKUP).display()
            );
        }
        Ok(())
    }
}

#[derive(Serialize)]
pub struct StorageInfo {
    pub data_dir: String,
    /// `None`: written before 4.3.0, or empty.
    pub format: Option<u32>,
    pub written_by: Option<String>,
    /// Copy from before the upgrade.
    pub backup: Option<String>,
    pub backup_bytes: u64,
}

pub fn info(dir: &Path) -> Result<StorageInfo, String> {
    let marker = if dir.exists() {
        read_marker(dir)?
    } else {
        None
    };
    let backup = Some(dir.join(BACKUP)).filter(|p| p.exists());
    Ok(StorageInfo {
        data_dir: dir.display().to_string(),
        format: marker.as_ref().map(|m| m.format),
        written_by: marker.map(|m| m.written_by),
        backup_bytes: match &backup {
            Some(path) => size(path).map_err(|e| text(path, &e))?,
            None => 0,
        },
        backup: backup.map(|p| p.display().to_string()),
    })
}

/// What `hyperspace-server data status` prints.
pub fn status(dir: &Path) -> Result<String, String> {
    let info = info(dir)?;
    let mut lines = vec![format!("Data directory: {}", info.data_dir)];
    lines.push(match (info.format, info.written_by) {
        (Some(format), Some(by)) => format!("Format: {format} (written by {by})"),
        _ if dir.exists() && entries(dir)?.iter().any(|p| p.is_dir()) => {
            "Format: earlier than 4.3.0. The next start makes a copy and upgrades it".to_string()
        }
        _ => "Format: none, the directory is empty".to_string(),
    });
    if let Some(backup) = info.backup {
        lines.push(format!(
            "Copy from before the upgrade: {backup} ({:.2} GB)",
            gib(info.backup_bytes)
        ));
    }
    Ok(lines.join("\n") + "\n")
}

/// Puts the copy from before the upgrade back. The current data is kept in a hidden
/// directory whose path is returned. Can be repeated after an interruption.
pub fn rollback(dir: &Path) -> Result<PathBuf, String> {
    let backup = dir.join(BACKUP);
    if !backup.exists() && !dir.join(RETURNING).exists() && !dir.join(LEAVING).exists() {
        return Err(format!("There is no copy ({})", backup.display()));
    }
    swap(dir, &backup, "after-4.3.0")
}

/// Replaces the data in `dir` with what `fill` writes to a directory, about `need` bytes. The
/// current data is kept in a hidden directory whose path is returned. Can be repeated after
/// an interruption.
pub fn replace_with(
    dir: &Path,
    need: u64,
    fill: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dir).map_err(|e| text(dir, &e))?;
    let incoming = dir.join(INCOMING);
    // Once data has been moved, the copy made then has to go in.
    if !dir.join(LEAVING).exists() && !dir.join(RETURNING).exists() {
        for left in [&incoming, &dir.join(INCOMING_TMP)] {
            if left.exists() {
                std::fs::remove_dir_all(left).map_err(|e| text(left, &e))?;
            }
        }
        if let Some(free) = available(dir).filter(|&free| free < need) {
            return Err(format!(
                "Restoring needs {:.1} GB in {}, but only {:.1} GB are free. Nothing was changed",
                gib(need),
                dir.display(),
                gib(free)
            ));
        }
        let tmp = dir.join(INCOMING_TMP);
        fill(&tmp)
            .and_then(|()| std::fs::rename(&tmp, &incoming).map_err(|e| text(&tmp, &e)))
            .map_err(|e| format!("{e}. Nothing was changed"))?;
    }
    swap(dir, &incoming, "before-restore")
}

/// Moves everything visible in `dir` to a hidden directory (returned) and the content of
/// `incoming`, itself a directory in `dir`, to its place.
fn swap(dir: &Path, incoming: &Path, kept_as: &str) -> Result<PathBuf, String> {
    let (leaving, returning) = (dir.join(LEAVING), dir.join(RETURNING));
    // A running server holds this file open.
    let security = dir.join(crate::security::FILE);
    if security.exists() {
        redb::Database::open(&security)
            .map_err(|e| format!("Stop the server first ({}: {e})", security.display()))?;
    }
    let rename = |from: &Path, to: &Path| std::fs::rename(from, to).map_err(|e| text(from, &e));
    let sync = || sync_dir(dir).map_err(|e| text(dir, &e));

    if incoming.exists() && !returning.exists() {
        // Everything visible is current data until the copy is renamed.
        std::fs::create_dir_all(&leaving).map_err(|e| text(&leaving, &e))?;
        for path in entries(dir)? {
            rename(&path, &leaving.join(path.file_name().unwrap_or_default()))?;
        }
        sync()?;
        rename(incoming, &returning)?;
        sync()?;
    }
    if returning.exists() {
        for path in entries(&returning)? {
            rename(&path, &dir.join(path.file_name().unwrap_or_default()))?;
        }
        std::fs::remove_dir(&returning).map_err(|e| text(&returning, &e))?;
    }
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let kept = dir.join(format!(".{kept_as}-{seconds}"));
    if leaving.exists() {
        rename(&leaving, &kept)?;
    }
    sync()?;
    Ok(kept)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn old_data() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("a_docs/shard_0")).unwrap();
        fs::write(dir.path().join("a_docs/shard_0/wal.log"), b"old").unwrap();
        fs::write(dir.path().join("cluster.json"), b"{}").unwrap();
        dir
    }

    fn log_of(dir: &Path) -> Vec<u8> {
        fs::read(dir.join("a_docs/shard_0/wal.log")).unwrap()
    }

    #[test]
    fn empty_directories_need_no_upgrade() {
        let dir = tempfile::tempdir().unwrap();
        assert!(begin_with(dir.path(), true).unwrap().is_none());
        assert!(!dir.path().join(BACKUP).exists());
        assert_eq!(read_marker(dir.path()).unwrap().unwrap().format, FORMAT);
    }

    #[test]
    fn the_first_copy_survives_a_failed_upgrade() {
        let dir = old_data();
        let upgrade = begin_with(dir.path(), true).unwrap().unwrap();
        fs::write(dir.path().join("a_docs/shard_0/wal.log"), b"new").unwrap();
        upgrade.finish(&["a_docs".to_string()]).unwrap();
        // The next start continues and keeps the copy.
        let upgrade = begin_with(dir.path(), true).unwrap().unwrap();
        assert_eq!(log_of(&dir.path().join(BACKUP)), b"old");
        upgrade.finish(&[]).unwrap();
        assert!(begin_with(dir.path(), true).unwrap().is_none());
    }

    #[test]
    fn an_interrupted_copy_is_made_again() {
        let dir = old_data();
        fs::create_dir_all(dir.path().join(BACKUP_TMP).join("partial")).unwrap();
        begin_with(dir.path(), true).unwrap().unwrap();
        assert!(!dir.path().join(BACKUP_TMP).exists());
        assert!(!dir.path().join(BACKUP).join("partial").exists());
        assert_eq!(log_of(&dir.path().join(BACKUP)), b"old");
    }

    #[test]
    fn newer_data_is_refused() {
        let dir = old_data();
        let marker = format!(r#"{{"format": {}, "written_by": "9.0.0"}}"#, FORMAT + 1);
        fs::write(dir.path().join(MARKER), marker).unwrap();
        let error = begin_with(dir.path(), true).err().unwrap();
        assert!(error.contains("9.0.0"), "{error}");
    }

    fn upgraded() -> tempfile::TempDir {
        let dir = old_data();
        let upgrade = begin_with(dir.path(), true).unwrap().unwrap();
        fs::write(dir.path().join("a_docs/shard_0/wal.log"), b"new").unwrap();
        fs::create_dir(dir.path().join("a_later")).unwrap();
        upgrade.finish(&[]).unwrap();
        dir
    }

    fn assert_rolled_back(dir: &Path, kept: &Path) {
        assert_eq!(log_of(dir), b"old");
        assert!(dir.join("cluster.json").exists());
        assert!(!dir.join("a_later").exists() && !dir.join(MARKER).exists());
        assert_eq!(log_of(kept), b"new");
        assert!(kept.join("a_later").exists());
        assert!(rollback(dir).is_err(), "only once");
        // Upgrading again starts from scratch.
        assert!(begin_with(dir, true).unwrap().is_some());
        assert_eq!(log_of(&dir.join(BACKUP)), b"old");
    }

    #[test]
    fn rollback_returns_the_original_and_keeps_the_rest() {
        let dir = upgraded();
        let kept = rollback(dir.path()).unwrap();
        assert_rolled_back(dir.path(), &kept);
    }

    #[test]
    fn rollback_continues_after_an_interruption() {
        // While the current data is moved out.
        let dir = upgraded();
        fs::create_dir(dir.path().join(LEAVING)).unwrap();
        fs::rename(
            dir.path().join("a_docs"),
            dir.path().join(LEAVING).join("a_docs"),
        )
        .unwrap();
        assert!(begin_with(dir.path(), true).is_err());
        let kept = rollback(dir.path()).unwrap();
        assert_rolled_back(dir.path(), &kept);

        // While the copy is moved in.
        let dir = upgraded();
        fs::create_dir(dir.path().join(LEAVING)).unwrap();
        for path in entries(dir.path()).unwrap() {
            let to = dir.path().join(LEAVING).join(path.file_name().unwrap());
            fs::rename(path, to).unwrap();
        }
        fs::rename(dir.path().join(BACKUP), dir.path().join(RETURNING)).unwrap();
        fs::rename(
            dir.path().join(RETURNING).join("cluster.json"),
            dir.path().join("cluster.json"),
        )
        .unwrap();
        assert!(begin_with(dir.path(), true).is_err());
        let kept = rollback(dir.path()).unwrap();
        assert_rolled_back(dir.path(), &kept);
    }
}
