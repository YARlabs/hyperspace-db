//! Exact `f32` copies of the vectors of a quantized collection (since 4.2.5).
//!
//! Rerank, online calibration and `RebuildIndex` need the original vectors, which the
//! quantized index no longer holds. Before 4.2.5 they were written to the payload store
//! under the *internal* id, the same key space user payloads use with *user* ids, so the
//! two could overwrite each other, and every rerank candidate cost a `pread` plus a zstd
//! decode. This store keeps them in a fixed-stride memory map instead: slot `id` holds
//! `dim` little-endian `f32`s followed by a `u32` presence flag, reads are a bounds check
//! and a copy out of the page cache, and absent slots (never written, deleted, or holes
//! left by sparse ids) read as `None`.

pub use hyperspace_store::available_ram_bytes;
use hyperspace_store::{DirectVectorStore, VectorStore};
use parking_lot::Mutex;
use std::borrow::Cow;
use std::path::Path;

/// Slots per memory-mapped segment of [`VectorStore`] (`chunk_N.hyp`).
const SEGMENT_SLOTS: usize = 1 << 16;
const PRESENT: u32 = 0x4558_4143; // "EXAC"

/// Storage mode for [`ExactVectorStore`], configured via `HS_EXACT_STORE_MODE`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactStoreMode {
    /// Automatically choose `Mmap` when estimated exact vectors fit in RAM (<= 45% of
    /// available RAM), otherwise `Direct` (NVMe `O_DIRECT` / `F_NOCACHE`).
    Auto,
    Mmap,
    Direct,
}

impl ExactStoreMode {
    #[must_use]
    pub fn from_env() -> Self {
        match std::env::var("HS_EXACT_STORE_MODE")
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase()
            .as_str()
        {
            "mmap" => Self::Mmap,
            "direct" | "nvme" => Self::Direct,
            _ => Self::Auto,
        }
    }
}

/// Returns `true` when `estimated_bytes` fits comfortably in RAM (<= 45% of available RAM).
#[must_use]
pub fn fits_in_ram(estimated_bytes: u64) -> bool {
    let Some(avail) = available_ram_bytes() else {
        return true;
    };
    estimated_bytes <= (avail / 100) * 45
}

enum ExactBackend {
    Mmap(VectorStore),
    Direct(DirectVectorStore),
}

pub struct ExactVectorStore {
    backend: ExactBackend,
    dim: usize,
    /// Serializes segment growth (writes into existing segments are already safe).
    grow: Mutex<()>,
}

impl ExactVectorStore {
    /// Subdirectory of a collection (or shard) data directory holding the store.
    pub const DIR: &'static str = "exact_f32";

    /// Opens (or creates) the store under `data_dir/exact_f32`.
    #[must_use]
    pub fn open(data_dir: &Path, dim: usize) -> Self {
        Self::open_with_hint(data_dir, dim, 0)
    }

    /// Opens (or creates) the store under `data_dir/exact_f32`, choosing `Direct` NVMe
    /// storage when `HS_EXACT_STORE_MODE=direct` or when `Auto` detects that
    /// `expected_vectors * slot_size(dim)` exceeds 45% of available RAM.
    #[must_use]
    pub fn open_with_hint(data_dir: &Path, dim: usize, expected_vectors: usize) -> Self {
        let dir = data_dir.join(Self::DIR);
        let slot_sz = Self::slot_size(dim);
        let mode = ExactStoreMode::from_env();
        let existing_direct = dir.join("v4_chunk_0.hyp").exists();
        let estimated_bytes = (expected_vectors as u64).saturating_mul(slot_sz as u64);

        let use_direct = existing_direct
            || match mode {
                ExactStoreMode::Direct => true,
                ExactStoreMode::Mmap => false,
                ExactStoreMode::Auto => estimated_bytes > 0 && !fits_in_ram(estimated_bytes),
            };

        let backend = if use_direct {
            match DirectVectorStore::new(&dir, slot_sz) {
                Ok(ds) => ExactBackend::Direct(ds),
                Err(_) => Self::open_mmap_backend(&dir, slot_sz),
            }
        } else {
            Self::open_mmap_backend(&dir, slot_sz)
        };

        Self {
            backend,
            dim,
            grow: Mutex::new(()),
        }
    }

    /// Opens the store explicitly backed by `DirectVectorStore` (NVMe `O_DIRECT` / `F_NOCACHE`).
    pub fn open_direct(data_dir: &Path, dim: usize) -> std::io::Result<Self> {
        let dir = data_dir.join(Self::DIR);
        let ds = DirectVectorStore::new(&dir, Self::slot_size(dim))?;
        Ok(Self {
            backend: ExactBackend::Direct(ds),
            dim,
            grow: Mutex::new(()),
        })
    }

    fn open_mmap_backend(dir: &Path, slot_sz: usize) -> ExactBackend {
        let store = VectorStore::new(dir, slot_sz);
        // The mmap store tracks an append cursor that is not persisted; keep it at the end
        // of the mapped segments so growth appends whole new segments.
        store.set_count(store.segment_count() * SEGMENT_SLOTS);
        ExactBackend::Mmap(store)
    }

    #[must_use]
    pub fn is_direct(&self) -> bool {
        matches!(self.backend, ExactBackend::Direct(_))
    }

    #[inline]
    fn slot_size(dim: usize) -> usize {
        dim * 4 + 4
    }

    /// Writes every stored vector to stable storage.
    pub fn sync(&self) -> std::io::Result<()> {
        match &self.backend {
            ExactBackend::Mmap(store) => store.sync(),
            ExactBackend::Direct(ds) => ds.sync(),
        }
    }

    #[must_use]
    pub fn dimension(&self) -> usize {
        self.dim
    }

    fn ensure_slot(&self, id: u32) -> Result<(), String> {
        let ExactBackend::Mmap(ref store) = self.backend else {
            return Ok(());
        };
        let needed = id as usize / SEGMENT_SLOTS + 1;
        if store.segment_count() >= needed {
            return Ok(());
        }
        let _g = self.grow.lock();
        let empty = vec![0u8; Self::slot_size(self.dim)];
        while store.segment_count() < needed {
            // Appending at the cursor (= first slot past the mapped segments) maps one
            // more segment; the slot is written as absent.
            store.set_count(store.segment_count() * SEGMENT_SLOTS);
            store.append(&empty)?;
        }
        store.set_count(store.segment_count() * SEGMENT_SLOTS);
        Ok(())
    }

    /// Stores the exact vector of internal id `id` (shorter inputs are zero-padded).
    pub fn put(&self, id: u32, v: &[f32]) -> Result<(), String> {
        self.ensure_slot(id)?;
        let mut slot = vec![0u8; Self::slot_size(self.dim)];
        for (dst, x) in slot
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(v.iter().take(self.dim))
        {
            dst.copy_from_slice(&x.to_le_bytes());
        }
        slot[self.dim * 4..].copy_from_slice(&PRESENT.to_le_bytes());
        match &self.backend {
            ExactBackend::Mmap(store) => store.update(id, &slot),
            ExactBackend::Direct(ds) => ds.put_at(id, &slot),
        }
    }

    /// Marks `id` absent (deleted vector).
    pub fn remove(&self, id: u32) {
        let empty = vec![0u8; Self::slot_size(self.dim)];
        match &self.backend {
            ExactBackend::Mmap(store) => {
                if (id as usize) < store.segment_count() * SEGMENT_SLOTS {
                    let _ = store.update(id, &empty);
                }
            }
            ExactBackend::Direct(ds) => {
                if (id as usize) < ds.segment_count() * DirectVectorStore::vectors_per_segment() {
                    let _ = ds.put_at(id, &empty);
                }
            }
        }
    }

    /// Raw `dim * 4` little-endian bytes of `id`, if present.
    #[inline]
    #[must_use]
    pub fn get_bytes(&self, id: u32) -> Option<Cow<'_, [u8]>> {
        let slot_sz = Self::slot_size(self.dim);
        match &self.backend {
            ExactBackend::Mmap(store) => {
                if id as usize >= store.segment_count() * SEGMENT_SLOTS {
                    return None;
                }
                let slot = store.get(id);
                if slot.len() != slot_sz {
                    return None;
                }
                let (body, flag) = slot.split_at(self.dim * 4);
                (u32::from_le_bytes(flag.try_into().ok()?) == PRESENT)
                    .then_some(Cow::Borrowed(body))
            }
            ExactBackend::Direct(ds) => {
                if id as usize >= ds.segment_count() * DirectVectorStore::vectors_per_segment() {
                    return None;
                }
                let mut slot = vec![0u8; slot_sz];
                ds.read_vector(id, &mut slot).ok()?;
                let flag = u32::from_le_bytes(slot[self.dim * 4..].try_into().ok()?);
                if flag != PRESENT {
                    return None;
                }
                slot.truncate(self.dim * 4);
                Some(Cow::Owned(slot))
            }
        }
    }

    /// Exact vector of `id`, if present.
    #[must_use]
    pub fn get(&self, id: u32) -> Option<Vec<f32>> {
        self.get_bytes(id).map(|b| {
            b.as_chunks::<4>()
                .0
                .iter()
                .map(|c| f32::from_le_bytes(*c))
                .collect()
        })
    }

    /// Batch-reads exact vectors for `ids` (using parallel / `io_uring` Direct I/O when active).
    #[must_use]
    pub fn get_batch(&self, ids: &[u32]) -> Vec<Option<Vec<f32>>> {
        match &self.backend {
            ExactBackend::Mmap(_) => ids.iter().map(|&id| self.get(id)).collect(),
            ExactBackend::Direct(ds) => {
                let slot_sz = Self::slot_size(self.dim);
                let mut buf = vec![0u8; ids.len() * slot_sz];
                if ds.read_vectors_batch(ids, &mut buf).is_err() {
                    return ids.iter().map(|&id| self.get(id)).collect();
                }
                buf.chunks_exact(slot_sz)
                    .map(|slot| {
                        let flag = u32::from_le_bytes(slot[self.dim * 4..].try_into().ok()?);
                        if flag != PRESENT {
                            return None;
                        }
                        Some(
                            slot[..self.dim * 4]
                                .as_chunks::<4>()
                                .0
                                .iter()
                                .map(|c| f32::from_le_bytes(*c))
                                .collect(),
                        )
                    })
                    .collect()
            }
        }
    }

    /// Copies the exact vector of `id` into `dst` as `f64` (up to `dst.len()` values).
    #[inline]
    pub fn read_f64(&self, id: u32, dst: &mut [f64]) -> bool {
        let Some(b) = self.get_bytes(id) else {
            return false;
        };
        for (d, c) in dst.iter_mut().zip(b.as_chunks::<4>().0) {
            *d = f64::from(f32::from_le_bytes(*c));
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn put_get_remove_and_reopen() {
        let dir = tempfile::tempdir().unwrap();
        let v: Vec<f32> = (0..24).map(|i| i as f32 * 0.25 - 3.0).collect();
        {
            let s = ExactVectorStore::open(dir.path(), 24);
            assert!(s.get(0).is_none(), "fresh slots are absent");
            s.put(3, &v).unwrap();
            // Sparse ids beyond the first segment grow the map.
            s.put(70_000, &v).unwrap();
            s.put(5, &v[..10]).unwrap();
            assert_eq!(s.get(3).as_deref(), Some(v.as_slice()));
            assert_eq!(s.get(70_000).as_deref(), Some(v.as_slice()));
            assert!(s.get(4).is_none() && s.get(69_999).is_none());
            assert!(s.get(1 << 30).is_none(), "out of range reads are None");
            let five = s.get(5).unwrap();
            assert_eq!(&five[..10], &v[..10]);
            assert!(five[10..].iter().all(|&x| x == 0.0));
            s.remove(3);
            assert!(s.get(3).is_none());
            let mut d = vec![0.0f64; 24];
            assert!(s.read_f64(70_000, &mut d));
            assert!((d[23] - f64::from(v[23])).abs() < 1e-9);
        }
        let s = ExactVectorStore::open(dir.path(), 24);
        assert!(s.get(3).is_none());
        assert_eq!(s.get(70_000).as_deref(), Some(v.as_slice()));
        s.put(70_001, &v).unwrap();
        assert_eq!(s.get(70_001).as_deref(), Some(v.as_slice()));
        assert_eq!(
            s.get(70_000).as_deref(),
            Some(v.as_slice()),
            "reopen + write keeps earlier slots"
        );
    }

    #[test]
    fn concurrent_writers_grow_safely() {
        let dir = tempfile::tempdir().unwrap();
        let s = std::sync::Arc::new(ExactVectorStore::open(dir.path(), 8));
        let hs: Vec<_> = (0..8u32)
            .map(|t| {
                let s = std::sync::Arc::clone(&s);
                std::thread::spawn(move || {
                    for i in 0..2000u32 {
                        let id = i * 97 + t;
                        s.put(id, &[id as f32; 8]).unwrap();
                    }
                })
            })
            .collect();
        for h in hs {
            h.join().unwrap();
        }
        for t in 0..8u32 {
            for i in (0..2000u32).step_by(37) {
                let id = i * 97 + t;
                assert_eq!(s.get(id), Some(vec![id as f32; 8]), "id {id}");
            }
        }
    }

    #[test]
    fn direct_mode_roundtrip_batch_and_ram_check() {
        let avail = available_ram_bytes();
        assert!(avail.is_some());
        assert!(fits_in_ram(1024 * 1024));
        assert!(!fits_in_ram(u64::MAX / 2));

        let dir = tempfile::tempdir().unwrap();
        let v: Vec<f32> = (0..16).map(|i| i as f32 + 1.5).collect();
        {
            let s = ExactVectorStore::open_direct(dir.path(), 16).unwrap();
            assert!(s.is_direct());
            s.put(0, &v).unwrap();
            s.put(12, &v).unwrap();
            s.put(35_000, &v).unwrap();
            assert_eq!(s.get(0).as_deref(), Some(v.as_slice()));
            assert!(s.get(1).is_none());
            assert_eq!(s.get(35_000).as_deref(), Some(v.as_slice()));

            let batch = s.get_batch(&[0, 1, 12, 35_000]);
            assert_eq!(batch[0].as_deref(), Some(v.as_slice()));
            assert!(batch[1].is_none());
            assert_eq!(batch[2].as_deref(), Some(v.as_slice()));
            assert_eq!(batch[3].as_deref(), Some(v.as_slice()));

            s.remove(12);
            assert!(s.get(12).is_none());
        }

        // Reopening via `open` detects `v4_chunk_0.hyp` and stays in Direct mode.
        let s2 = ExactVectorStore::open(dir.path(), 16);
        assert!(s2.is_direct());
        assert_eq!(s2.get(0).as_deref(), Some(v.as_slice()));
        assert!(s2.get(12).is_none());
    }
}
