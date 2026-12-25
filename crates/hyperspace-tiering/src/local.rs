//! `LocalBackend`: all chunks stay on the local disk.

use std::path::{Path, PathBuf};

use crate::backend::{ChunkBackend, LocalChunk};

pub struct LocalBackend {
    data_dir: PathBuf,
}

impl LocalBackend {
    #[must_use]
    pub fn new(data_dir: PathBuf) -> Self {
        Self { data_dir }
    }
}

impl ChunkBackend for LocalBackend {
    fn local(&self, chunk_id: &str) -> Option<LocalChunk> {
        let path = self.data_dir.join(chunk_id);
        path.exists().then_some(LocalChunk { path, _pin: None })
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
