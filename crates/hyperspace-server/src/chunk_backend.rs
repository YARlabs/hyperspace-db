//! # ChunkBackend — Storage Backend Bridge (Task 1.3)
//!
//! Re-exports [ChunkBackend] trait from either:
//! - Local-only impl (default) — zero cloud deps.
//! - `hyperspace-tiering` crate (when `s3-tiering` feature is enabled).

#![allow(dead_code)]

use std::path::PathBuf;
use std::sync::Arc;

// ─── Without s3-tiering feature ────────────────────────────────────────────

#[cfg(not(feature = "s3-tiering"))]
mod inner {
    use super::{Arc, PathBuf};
    use std::path::Path;

    /// The local directory of a chunk.
    pub type LocalChunk = PathBuf;

    /// `hyperspace_tiering::ChunkBackend` for a server without cloud storage.
    pub trait ChunkBackend: Send + Sync {
        fn local(&self, chunk_id: &str) -> Option<LocalChunk>;
        fn resolve(&self, chunk_id: &str) -> Result<LocalChunk, String>;
        fn on_chunk_created(&self, chunk_id: &str, local_path: &Path);
        fn forget(&self, chunk_ids: &[String]);
        fn name(&self) -> &'static str;
    }

    pub struct LocalBackend {
        data_dir: PathBuf,
    }

    impl LocalBackend {
        pub fn new(data_dir: PathBuf) -> Self {
            Self { data_dir }
        }
    }

    impl ChunkBackend for LocalBackend {
        fn local(&self, chunk_id: &str) -> Option<LocalChunk> {
            Some(self.data_dir.join(chunk_id)).filter(|path| path.exists())
        }
        fn resolve(&self, chunk_id: &str) -> Result<LocalChunk, String> {
            self.local(chunk_id)
                .ok_or_else(|| format!("Chunk not found locally: {chunk_id}"))
        }
        fn on_chunk_created(&self, _chunk_id: &str, _local_path: &Path) {}
        fn forget(&self, _chunk_ids: &[String]) {}
        fn name(&self) -> &'static str {
            "local"
        }
    }

    pub fn create_backend(data_dir: PathBuf) -> Arc<dyn ChunkBackend> {
        let backend_str = std::env::var("HS_STORAGE_BACKEND")
            .unwrap_or_else(|_| "local".to_string())
            .to_lowercase();
        if backend_str == "s3" {
            tracing::warn!(
                "⚠️  HS_STORAGE_BACKEND=s3 requested, but `s3-tiering` feature is not compiled."
            );
            tracing::error!("    Rebuild with: cargo build --features s3-tiering");
            tracing::error!("    Falling back to LocalBackend.");
        }
        tracing::info!("💾 Storage Backend: Local (all chunks on NVMe/SSD)");
        Arc::new(LocalBackend::new(data_dir))
    }
}

// ─── With s3-tiering feature ───────────────────────────────────────────────

#[cfg(feature = "s3-tiering")]
mod inner {
    use super::{Arc, PathBuf};

    // Re-export everything from the tiering crate.
    pub use hyperspace_tiering::config::TieringConfig;
    pub use hyperspace_tiering::{
        create_backend as tiering_create_backend, ChunkBackend, LocalChunk,
    };

    #[allow(clippy::needless_pass_by_value)]
    pub fn create_backend(data_dir: PathBuf) -> Arc<dyn ChunkBackend> {
        let mut config = TieringConfig::from_env(data_dir.clone());

        // Namespace S3 keys by <collection>/<shard> (path relative to HS_DATA_DIR).
        // Without this every shard/collection/tenant shares `prefix/chunk_N.hyp`
        // and overwrites each other's objects in the bucket.
        let root = std::env::var("HS_DATA_DIR").unwrap_or_else(|_| "data_v4".to_string());
        let namespace = data_dir
            .strip_prefix(&root)
            .ok()
            .map(|p| p.to_string_lossy().trim_matches('/').to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| {
                let comps: Vec<String> = data_dir
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy().to_string())
                    .collect();
                comps[comps.len().saturating_sub(2)..].join("/")
            });
        if config.backend == "s3" && !namespace.is_empty() {
            config.prefix = if config.prefix.is_empty() {
                namespace
            } else {
                format!("{}/{}", config.prefix.trim_end_matches('/'), namespace)
            };
        }
        tiering_create_backend(config, crate::chunk_searcher::invalidate_chunk_cache)
    }
}

// ─── Public API ────────────────────────────────────────────────────────────

#[allow(unused_imports)]
pub use inner::*;

/// Whether chunks may be in the cloud only.
pub(crate) fn is_tiered() -> bool {
    cfg!(feature = "s3-tiering")
        && std::env::var("HS_STORAGE_BACKEND").is_ok_and(|b| b.eq_ignore_ascii_case("s3"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_backend_is_local_by_default() {
        let backend = create_backend(std::env::temp_dir());
        assert_eq!(backend.name(), "local");
    }
}
