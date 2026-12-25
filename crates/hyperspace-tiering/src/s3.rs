//! `S3Backend`: chunks are uploaded to S3-compatible storage, and the local disk keeps those used
//! last, up to a budget for the whole server.
//!
//! * A new chunk is uploaded in the background as one tar file. If that fails, it is tried again
//!   until it works; until then the chunk stays on the local disk, whatever the budget says.
//! * After a restart the server asks the bucket which of the local chunks are there.
//! * A chunk that is needed but was removed from the disk is downloaded into a temporary directory
//!   and moved into place when it is complete.
//! * Chunks never change. When a shard needs one no more, its object is deleted.

use std::collections::HashMap;
use std::fs::File;
use std::future::Future;
use std::io::{BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use futures_util::StreamExt;
use object_store::aws::AmazonS3Builder;
use object_store::path::Path as Key;
use object_store::{ObjectStore, ObjectStoreExt, PutPayload, WriteMultipart};
use parking_lot::Mutex;
use tokio::sync::Semaphore;

use crate::backend::{ChunkBackend, LocalChunk};
use crate::config::TieringConfig;

/// Size of the parts of large uploads. S3 allows 10,000 of them.
const PART: usize = 32 << 20;
/// Longest pause between attempts to upload a chunk.
const MAX_PAUSE: Duration = Duration::from_mins(5);
/// Suffix of files and directories that are not complete. A crash can leave them behind.
pub const PARTIAL: &str = ".part";

/// A chunk on the local disk.
struct Entry {
    bytes: u64,
    last_used: u64,
    /// The bucket has it, so the local copy may go.
    uploaded: bool,
    /// Cloned into every `LocalChunk`.
    pin: Arc<()>,
}

/// The local chunks of all shards.
#[derive(Default)]
struct Disk {
    chunks: HashMap<PathBuf, Entry>,
    tick: u64,
}

impl Disk {
    fn use_chunk(&mut self, path: &Path) -> Option<LocalChunk> {
        self.tick += 1;
        let entry = self.chunks.get_mut(path)?;
        entry.last_used = self.tick;
        Some(LocalChunk {
            path: path.to_path_buf(),
            _pin: Some(Arc::clone(&entry.pin)),
        })
    }

    fn insert(&mut self, path: &Path, bytes: u64, uploaded: bool) {
        self.tick += 1;
        let last_used = self.tick;
        self.chunks
            .entry(path.to_path_buf())
            .and_modify(|e| e.uploaded |= uploaded)
            .or_insert_with(|| Entry {
                bytes,
                last_used,
                uploaded,
                pin: Arc::new(()),
            });
    }

    /// Takes the chunk used longest ago off the list if the budget is exceeded.
    fn next_victim(&mut self, budget: u64) -> Option<PathBuf> {
        if self.chunks.values().map(|e| e.bytes).sum::<u64>() <= budget {
            return None;
        }
        let path = self
            .chunks
            .iter()
            .filter(|(_, e)| e.uploaded && Arc::strong_count(&e.pin) == 1)
            .min_by_key(|(_, e)| e.last_used)
            .map(|(path, _)| path.clone())?;
        self.chunks.remove(&path);
        Some(path)
    }
}

fn disk() -> &'static Mutex<Disk> {
    static DISK: OnceLock<Mutex<Disk>> = OnceLock::new();
    DISK.get_or_init(Mutex::default)
}

/// One lock per chunk that is being downloaded.
fn download_lock(path: &Path) -> Arc<Mutex<()>> {
    static LOCKS: OnceLock<Mutex<HashMap<PathBuf, Arc<Mutex<()>>>>> = OnceLock::new();
    let mut locks = LOCKS.get_or_init(Mutex::default).lock();
    locks.retain(|_, lock| Arc::strong_count(lock) > 1);
    Arc::clone(locks.entry(path.to_path_buf()).or_default())
}

struct Inner {
    config: TieringConfig,
    store: Arc<dyn ObjectStore>,
    evicted: fn(&Path),
}

pub struct S3Backend {
    inner: Arc<Inner>,
    runtime: tokio::runtime::Handle,
}

impl S3Backend {
    /// # Panics
    /// Panics if the S3 client cannot be built from the given config (invalid S3 env vars)
    /// or if called outside a Tokio runtime context.
    #[must_use]
    pub fn new(config: TieringConfig, evicted: fn(&Path)) -> Self {
        let mut builder = AmazonS3Builder::new()
            .with_bucket_name(&config.bucket)
            .with_region(&config.region);
        if let Some(ref endpoint) = config.endpoint {
            // MinIO and others need virtual-hosted-style disabled.
            builder = builder
                .with_endpoint(endpoint)
                .with_virtual_hosted_style_request(false)
                .with_allow_http(endpoint.starts_with("http://"));
        }
        if let Some(ref key) = config.access_key {
            builder = builder.with_access_key_id(key);
        }
        if let Some(ref secret) = config.secret_key {
            builder = builder.with_secret_access_key(secret);
        }
        let store = builder
            .build()
            .expect("Failed to build S3 client. Check HS_S3_* environment variables.");
        Self::with_store(config, Arc::new(store), evicted)
    }

    fn with_store(config: TieringConfig, store: Arc<dyn ObjectStore>, evicted: fn(&Path)) -> Self {
        let runtime = tokio::runtime::Handle::try_current()
            .expect("S3Backend must be created within a Tokio runtime");
        Self {
            inner: Arc::new(Inner {
                config,
                store,
                evicted,
            }),
            runtime,
        }
    }

    /// Runs `work` on the runtime and waits for it, from any thread that may block.
    fn wait<T: Send + 'static>(
        &self,
        work: impl Future<Output = Result<T, String>> + Send + 'static,
    ) -> Result<T, String> {
        let (tx, rx) = std::sync::mpsc::channel();
        self.runtime.spawn(async move {
            let _ = tx.send(work.await);
        });
        rx.recv()
            .unwrap_or_else(|_| Err("the server is shutting down".to_string()))
    }
}

impl Inner {
    fn key(&self, chunk_id: &str) -> Key {
        Key::from(self.config.object_key(chunk_id))
    }

    /// Limits parallel uploads of all shards.
    fn permits(&self) -> &'static Semaphore {
        static PERMITS: OnceLock<Semaphore> = OnceLock::new();
        PERMITS.get_or_init(|| Semaphore::new(self.config.upload_concurrency.max(1)))
    }

    async fn upload(&self, chunk_id: &str, dir: &Path) -> Result<(), String> {
        let _permit = self.permits().acquire().await;
        let tar = partial(dir, "tar");
        let result = self.upload_as(chunk_id, dir, &tar).await;
        let _ = std::fs::remove_file(&tar);
        result
    }

    async fn upload_as(&self, chunk_id: &str, dir: &Path, tar: &Path) -> Result<(), String> {
        let (from, to) = (dir.to_path_buf(), tar.to_path_buf());
        blocking(move || pack(&from, &to)).await?;
        let mut file = File::open(tar).map_err(text)?;
        let size = file.metadata().map_err(text)?.len();
        let key = self.key(chunk_id);
        if size <= PART as u64 {
            let mut bytes = Vec::with_capacity(size as usize);
            file.read_to_end(&mut bytes).map_err(text)?;
            let payload = PutPayload::from(bytes);
            return self.store.put(&key, payload).await.map(drop).map_err(text);
        }
        // Becomes visible as a whole when the last part has arrived.
        let upload = self.store.put_multipart(&key).await.map_err(text)?;
        let mut upload = WriteMultipart::new_with_chunk_size(upload, PART);
        loop {
            upload.wait_for_capacity(2).await.map_err(text)?;
            let read;
            (file, read) = blocking(move || {
                let mut part = Vec::with_capacity(PART);
                Read::by_ref(&mut file)
                    .take(PART as u64)
                    .read_to_end(&mut part)
                    .map_err(text)?;
                Ok((file, part))
            })
            .await?;
            if read.is_empty() {
                return upload.finish().await.map(drop).map_err(text);
            }
            upload.put(read.into());
        }
    }

    /// Makes sure that the bucket has the chunk, however long that takes.
    async fn keep_uploading(&self, chunk_id: &str, dir: &Path) {
        let mut attempt = 0u32;
        // The directory is gone when the shard does not need the chunk any more.
        while dir.exists() {
            let result = match self.store.head(&self.key(chunk_id)).await {
                Ok(_) => Ok(false),
                Err(object_store::Error::NotFound { .. }) => {
                    self.upload(chunk_id, dir).await.map(|()| true)
                }
                Err(e) => Err(e.to_string()),
            };
            match result {
                Ok(new) => {
                    if new {
                        tracing::info!("☁️  Uploaded {chunk_id} to {}", self.config.bucket);
                    }
                    let known = match disk().lock().chunks.get_mut(dir) {
                        Some(entry) => {
                            entry.uploaded = true;
                            true
                        }
                        None => false,
                    };
                    if !known && new {
                        // Forgotten during the upload.
                        self.delete(chunk_id).await;
                    }
                    return;
                }
                Err(e) => {
                    attempt += 1;
                    let pause =
                        MAX_PAUSE.min(Duration::from_millis(100 << (attempt.min(16)) as u64));
                    if attempt >= self.config.max_retries {
                        tracing::warn!(
                            "❌ {chunk_id} is not in {} yet, next attempt in {pause:?}: {e}",
                            self.config.bucket
                        );
                    }
                    tokio::time::sleep(pause).await;
                }
            }
        }
    }

    async fn download(&self, chunk_id: &str, tar: &Path) -> Result<(), String> {
        let object = self.store.get(&self.key(chunk_id)).await.map_err(text)?;
        let size = object.meta.size;
        let mut file = BufWriter::new(File::create(tar).map_err(text)?);
        let mut stream = object.into_stream();
        let mut received = 0u64;
        while let Some(bytes) = stream.next().await {
            let bytes = bytes.map_err(text)?;
            received += bytes.len() as u64;
            file.write_all(&bytes).map_err(text)?;
        }
        file.flush().map_err(text)?;
        if received != size {
            return Err(format!("{received} of {size} bytes arrived"));
        }
        Ok(())
    }

    async fn download_with_retries(&self, chunk_id: &str, tar: &Path) -> Result<(), String> {
        let mut attempt = 0u32;
        loop {
            attempt += 1;
            let error = match self.download(chunk_id, tar).await {
                Ok(()) => return Ok(()),
                Err(e) => e,
            };
            if attempt >= self.config.max_retries.max(1) {
                let bucket = &self.config.bucket;
                return Err(format!(
                    "{chunk_id} cannot be downloaded from {bucket}: {error}"
                ));
            }
            tracing::warn!("⚠️  Download of {chunk_id}, attempt {attempt}: {error}");
            tokio::time::sleep(Duration::from_millis(100 << attempt.min(6))).await;
        }
    }

    async fn delete(&self, chunk_id: &str) {
        match self.store.delete(&self.key(chunk_id)).await {
            Ok(()) | Err(object_store::Error::NotFound { .. }) => {}
            Err(e) => tracing::warn!(
                "{} stays in {}: {e}",
                self.config.object_key(chunk_id),
                self.config.bucket
            ),
        }
    }

    /// Deletes local copies that exceed the budget.
    fn make_room(&self) {
        loop {
            // Renamed under the lock: nobody can get the directory while it is deleted.
            let (path, doomed) = {
                let mut disk = disk().lock();
                let Some(path) = disk.next_victim(self.config.max_local_bytes) else {
                    return;
                };
                let doomed = partial(&path, "evicted");
                if let Err(e) = std::fs::rename(&path, &doomed) {
                    if path.exists() {
                        tracing::warn!("{} cannot be removed: {e}", path.display());
                    }
                    continue;
                }
                (path, doomed)
            };
            (self.evicted)(&path);
            if let Err(e) = std::fs::remove_dir_all(&doomed) {
                tracing::warn!("{} cannot be removed: {e}", doomed.display());
            }
        }
    }
}

impl ChunkBackend for S3Backend {
    fn local(&self, chunk_id: &str) -> Option<LocalChunk> {
        let path = self.inner.config.local_chunk_path(chunk_id);
        let mut disk = disk().lock();
        // Something else may have removed the directory.
        if path.exists() {
            return disk.use_chunk(&path);
        }
        disk.chunks.remove(&path);
        None
    }

    fn resolve(&self, chunk_id: &str) -> Result<LocalChunk, String> {
        let path = self.inner.config.local_chunk_path(chunk_id);
        let lock = download_lock(&path);
        let _downloading = lock.lock();
        if let Some(chunk) = self.local(chunk_id) {
            return Ok(chunk);
        }
        if path.exists() {
            // Here, but not announced yet.
            self.on_chunk_created(chunk_id, &path);
            return self
                .local(chunk_id)
                .ok_or_else(|| format!("{chunk_id} disappeared"));
        }

        let (tar, unpacked) = (partial(&path, "tar"), partial(&path, "download"));
        let _ = std::fs::remove_dir_all(&unpacked);
        let result = {
            let (inner, id, tar) = (Arc::clone(&self.inner), chunk_id.to_string(), tar.clone());
            self.wait(async move { inner.download_with_retries(&id, &tar).await })
        }
        .and_then(|()| {
            let file = File::open(&tar).map_err(text)?;
            tar::Archive::new(std::io::BufReader::new(file))
                .unpack(&unpacked)
                .map_err(|e| format!("{chunk_id} cannot be unpacked: {e}"))
        });
        let _ = std::fs::remove_file(&tar);
        if let Err(e) = result {
            let _ = std::fs::remove_dir_all(&unpacked);
            return Err(e);
        }
        let bytes = dir_size(&unpacked);
        let chunk = {
            let mut disk = disk().lock();
            std::fs::rename(&unpacked, &path).map_err(text)?;
            disk.insert(&path, bytes, true);
            disk.use_chunk(&path)
        };
        tracing::info!("☁️  Downloaded {chunk_id}");
        self.inner.make_room();
        chunk.ok_or_else(|| format!("{chunk_id} disappeared"))
    }

    fn on_chunk_created(&self, chunk_id: &str, local_path: &Path) {
        let bytes = dir_size(local_path);
        disk().lock().insert(local_path, bytes, false);
        let inner = Arc::clone(&self.inner);
        let (chunk_id, dir) = (chunk_id.to_string(), local_path.to_path_buf());
        self.runtime.spawn(async move {
            inner.keep_uploading(&chunk_id, &dir).await;
            let _ = tokio::task::spawn_blocking(move || inner.make_room()).await;
        });
    }

    fn forget(&self, chunk_ids: &[String]) {
        let mut disk = disk().lock();
        for id in chunk_ids {
            disk.chunks.remove(&self.inner.config.local_chunk_path(id));
        }
        drop(disk);
        let (inner, ids) = (Arc::clone(&self.inner), chunk_ids.to_vec());
        self.runtime.spawn(async move {
            for id in &ids {
                inner.delete(id).await;
            }
        });
    }

    fn name(&self) -> &'static str {
        "s3"
    }
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|e| e.to_string())?
}

fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// `chunk_1.hyp` → `chunk_1.hyp.<what>.part`
fn partial(path: &Path, what: &str) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{what}{PARTIAL}"));
    path.with_file_name(name)
}

fn pack(dir: &Path, tar: &Path) -> Result<(), String> {
    let file = BufWriter::new(File::create(tar).map_err(text)?);
    let mut archive = tar::Builder::new(file);
    archive
        .append_dir_all(".", dir)
        .and_then(|()| archive.into_inner())
        .and_then(|mut file| file.flush())
        .map_err(|e| format!("{} cannot be packed: {e}", dir.display()))
}

fn dir_size(path: &Path) -> u64 {
    std::fs::read_dir(path)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| entry.metadata().ok().map(|meta| (entry, meta)))
        .map(|(entry, meta)| {
            if meta.is_dir() {
                dir_size(&entry.path())
            } else {
                meta.len()
            }
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use object_store::memory::InMemory;

    fn backend(dir: &Path, store: &Arc<InMemory>, budget: u64) -> S3Backend {
        let config = TieringConfig {
            backend: "s3".into(),
            bucket: "test".into(),
            region: String::new(),
            endpoint: None,
            access_key: None,
            secret_key: None,
            prefix: "p".into(),
            max_local_bytes: budget,
            max_retries: 2,
            upload_concurrency: 2,
            data_dir: dir.to_path_buf(),
        };
        S3Backend::with_store(config, Arc::clone(store) as _, |_| {})
    }

    fn write_chunk(dir: &Path, id: &str) -> PathBuf {
        let path = dir.join(id);
        std::fs::create_dir_all(path.join("sub")).unwrap();
        std::fs::write(path.join("index.snap"), vec![7u8; 1000]).unwrap();
        std::fs::write(path.join("sub/data"), id).unwrap();
        path
    }

    async fn until(what: impl Fn() -> bool) {
        for _ in 0..500 {
            if what() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("it did not happen");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn chunks_leave_the_disk_and_come_back() {
        let dir = tempfile::tempdir().unwrap();
        let store = Arc::new(InMemory::new());
        // Room for one of them, but this test process shares the list with the others.
        let s3 = Arc::new(backend(dir.path(), &store, 1500));
        let a = write_chunk(dir.path(), "chunk_a.hyp");
        s3.on_chunk_created("chunk_a.hyp", &a);
        let b = write_chunk(dir.path(), "chunk_b.hyp");
        s3.on_chunk_created("chunk_b.hyp", &b);
        until(|| !a.exists() || !b.exists()).await;

        for id in ["chunk_a.hyp", "chunk_b.hyp"] {
            let s3 = Arc::clone(&s3);
            tokio::task::spawn_blocking(move || {
                let chunk = s3.resolve(id).unwrap();
                assert_eq!(std::fs::read_to_string(chunk.join("sub/data")).unwrap(), id);
                assert!(chunk.exists(), "a chunk in use must stay");
            })
            .await
            .unwrap();
        }
        let left = std::fs::read_dir(dir.path()).unwrap().flatten();
        assert!(left
            .into_iter()
            .all(|e| !e.file_name().to_string_lossy().ends_with(PARTIAL)));

        s3.forget(&["chunk_a.hyp".into(), "chunk_b.hyp".into()]);
        let keys = ["p/chunk_a.hyp", "p/chunk_b.hyp"].map(Key::from);
        for key in keys {
            for _ in 0..500 {
                if store.head(&key).await.is_err() {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
            assert!(store.head(&key).await.is_err(), "{key} is still there");
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_chunk_that_is_nowhere_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let s3 = backend(dir.path(), &Arc::new(InMemory::new()), 1 << 30);
        let missing = tokio::task::spawn_blocking(move || s3.resolve("chunk_x.hyp").err());
        assert!(missing.await.unwrap().unwrap().contains("chunk_x.hyp"));
        assert!(!dir.path().join("chunk_x.hyp").exists());
    }
}
