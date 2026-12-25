//! Small file-system and runtime helpers of the storage layer.

use std::io::Write;
use std::path::Path;

/// Runs code that may block (disk, tiered-storage downloads) from a synchronous function
/// that can be called on an async worker thread.
pub fn run_blocking<T>(f: impl FnOnce() -> T) -> T {
    match tokio::runtime::Handle::try_current() {
        Ok(h) if h.runtime_flavor() == tokio::runtime::RuntimeFlavor::MultiThread => {
            tokio::task::block_in_place(f)
        }
        _ => f(),
    }
}

/// Where the server keeps everything (`HS_DATA_DIR`).
pub fn data_dir() -> std::path::PathBuf {
    std::env::var("HS_DATA_DIR")
        .unwrap_or_else(|_| "data_v4".to_string())
        .into()
}

/// Replaces `path` atomically and durably: a crash leaves the old or the new content.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension("tmp");
    {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    std::fs::rename(&tmp, path)?;
    if let Some(dir) = path.parent() {
        hyperspace_store::wal::sync_dir(dir)?;
    }
    Ok(())
}

/// Size of a file tree in bytes.
pub fn dir_size(path: &Path) -> u64 {
    std::fs::read_dir(path)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.metadata().ok().map(|m| (e.path(), m)))
        .map(|(p, m)| if m.is_dir() { dir_size(&p) } else { m.len() })
        .sum()
}

/// Space a file tree takes on disk. Less than [`dir_size`]: vector files are sparse.
pub fn disk_usage(path: &Path) -> u64 {
    std::fs::read_dir(path)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.metadata().ok().map(|m| (e.path(), m)))
        .map(|(p, m)| {
            if m.is_dir() {
                return disk_usage(&p);
            }
            #[cfg(unix)]
            {
                std::os::unix::fs::MetadataExt::blocks(&m) * 512
            }
            #[cfg(not(unix))]
            m.len()
        })
        .sum()
}

/// Copies files and directories durably. Blocks are shared where the file system can do that,
/// and holes stay holes: vector files are allocated ahead of their content.
pub fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    if !from.is_dir() {
        copy_file(from, to)?;
        return std::fs::File::open(to)?.sync_all();
    }
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        copy_tree(&entry.path(), &to.join(entry.file_name()))?;
    }
    hyperspace_store::wal::sync_dir(to)
}

/// Clones on APFS.
#[cfg(target_os = "macos")]
fn copy_file(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::copy(from, to).map(drop)
}

#[cfg(not(target_os = "macos"))]
fn copy_file(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::io::{Read, Seek, SeekFrom};
    let mut source = std::fs::File::open(from)?;
    let mut target = std::fs::File::create(to)?;
    let meta = source.metadata()?;
    target.set_permissions(meta.permissions())?;
    #[cfg(target_os = "linux")]
    {
        use std::os::fd::AsRawFd;
        // SAFETY: both descriptors are open files for the duration of the call.
        let cloned =
            unsafe { libc::ioctl(target.as_raw_fd(), libc::FICLONE as _, source.as_raw_fd()) };
        if cloned == 0 {
            return Ok(());
        }
    }
    let mut block = vec![0u8; 1 << 20];
    let mut len = 0u64;
    loop {
        let read = source.read(&mut block)?;
        if read == 0 {
            break;
        }
        len += read as u64;
        if block[..read].iter().all(|b| *b == 0) {
            target.seek(SeekFrom::Start(len))?;
        } else {
            target.write_all(&block[..read])?;
        }
    }
    target.set_len(len)
}

/// Free space on the disk that holds `dir`.
pub fn available(dir: &Path) -> Option<u64> {
    let dir = dir.canonicalize().ok()?;
    sysinfo::Disks::new_with_refreshed_list()
        .iter()
        .filter(|d| dir.starts_with(d.mount_point()))
        .max_by_key(|d| d.mount_point().as_os_str().len())
        .map(sysinfo::Disk::available_space)
}

/// Hard-links `from` to `to`, copying when the file system has no hard links.
pub fn link_or_copy(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::hard_link(from, to).or_else(|_| std::fs::copy(from, to).map(|_| ()))
}

/// Reads a log without holding all of it in memory. A read error is the last item.
pub(crate) fn replay_stream(
    path: &Path,
) -> tokio::sync::mpsc::Receiver<Result<hyperspace_store::wal::WalEntry, String>> {
    let (tx, rx) = tokio::sync::mpsc::channel(1024);
    let path = path.to_path_buf();
    tokio::task::spawn_blocking(move || {
        let read = hyperspace_store::wal::Wal::replay(&path, |entry| {
            let _ = tx.blocking_send(Ok(entry));
        });
        if let Err(e) = read {
            let _ = tx.blocking_send(Err(format!("Cannot read {}: {e}", path.display())));
        }
    });
    rx
}
