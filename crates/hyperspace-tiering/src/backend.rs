//! `ChunkBackend` trait + factory function.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::config::TieringConfig;
use crate::local::LocalBackend;
use crate::s3::S3Backend;

/// The local directory of a chunk. It stays on the disk while this exists.
pub struct LocalChunk {
    pub(crate) path: PathBuf,
    pub(crate) _pin: Option<Arc<()>>,
}

impl std::ops::Deref for LocalChunk {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.path
    }
}

/// Where the immutable chunks of one shard are.
pub trait ChunkBackend: Send + Sync {
    /// The directory of a chunk, if it is on the local disk. Does not block for long.
    fn local(&self, chunk_id: &str) -> Option<LocalChunk>;

    /// The directory of a chunk; downloads it first if necessary, so it can block.
    ///
    /// # Errors
    /// Returns an error if the chunk is neither here nor in the cloud, or if the download fails.
    fn resolve(&self, chunk_id: &str) -> Result<LocalChunk, String>;

    /// A complete chunk is in `local_path`: it was just written, or found when a shard was opened.
    fn on_chunk_created(&self, chunk_id: &str, local_path: &Path);

    /// The shard needs these chunks no more. Their local directories are the caller's business.
    fn forget(&self, chunk_ids: &[String]);

    /// Returns the backend name for logging/diagnostics.
    fn name(&self) -> &'static str;
}

/// Creates the `ChunkBackend` for the configuration: `HS_STORAGE_BACKEND=local` (default) or `s3`.
/// `evicted` gets the directories that are deleted to stay within the local budget.
#[must_use]
pub fn create_backend(config: TieringConfig, evicted: fn(&Path)) -> Arc<dyn ChunkBackend> {
    if config.is_s3() {
        tracing::info!(
            "☁️  Storage Backend: S3 (bucket: {}, region: {}, endpoint: {}, local budget: {:.1} GB)",
            config.bucket,
            config.region,
            config.endpoint.as_deref().unwrap_or("AWS"),
            config.max_local_bytes as f64 / 1e9,
        );
        Arc::new(S3Backend::new(config, evicted))
    } else {
        tracing::info!("💾 Storage Backend: Local (all chunks on NVMe/SSD)");
        Arc::new(LocalBackend::new(config.data_dir))
    }
}
