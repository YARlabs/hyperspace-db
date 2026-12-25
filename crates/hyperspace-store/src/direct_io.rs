use arc_swap::ArcSwap;
use parking_lot::Mutex;
use std::alloc::{alloc_zeroed, dealloc, Layout};
use std::fs::{File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[cfg(unix)]
use std::os::unix::io::AsRawFd;

/// Standard NVMe / Direct I/O hardware alignment boundary (4096 bytes).
pub const DIRECT_IO_ALIGNMENT: usize = 4096;

/// RAM that can be used without swapping, in bytes: free plus reclaimable memory of the
/// machine, capped by what the container (cgroup) still allows. `None` when unknown.
#[must_use]
pub fn available_ram_bytes() -> Option<u64> {
    let machine = machine_available_ram();
    match (machine, cgroup_available_ram()) {
        (Some(m), Some(c)) => Some(m.min(c)),
        (m, c) => m.or(c),
    }
}

/// Memory limit of the container (cgroup v2, then v1); `None` when unlimited.
#[must_use]
pub fn cgroup_memory_limit() -> Option<u64> {
    let read = |p: &str| std::fs::read_to_string(p).ok()?.trim().parse::<u64>().ok();
    read("/sys/fs/cgroup/memory.max")
        .or_else(|| read("/sys/fs/cgroup/memory/memory.limit_in_bytes"))
        // v1 reports "unlimited" as a huge page-aligned number.
        .filter(|&limit| limit < 1 << 60)
}

fn cgroup_available_ram() -> Option<u64> {
    let limit = cgroup_memory_limit()?;
    let read = |p: &str| std::fs::read_to_string(p).ok()?.trim().parse::<u64>().ok();
    let used = read("/sys/fs/cgroup/memory.current")
        .or_else(|| read("/sys/fs/cgroup/memory/memory.usage_in_bytes"))?;
    Some(limit.saturating_sub(used))
}

#[cfg(target_os = "macos")]
fn sysctl_u64(name: &std::ffi::CStr) -> Option<u64> {
    let mut value: u64 = 0;
    let mut len = std::mem::size_of::<u64>();
    // SAFETY: `value` is 8 bytes and `len` says so; the kernel writes at most `len` bytes
    // (4 for the 32-bit counters, which zero-extends on little-endian Macs).
    let rc = unsafe {
        libc::sysctlbyname(
            name.as_ptr(),
            (&raw mut value).cast::<libc::c_void>(),
            &raw mut len,
            std::ptr::null_mut(),
            0,
        )
    };
    (rc == 0).then_some(value)
}

#[cfg(target_os = "macos")]
fn machine_available_ram() -> Option<u64> {
    let total = sysctl_u64(c"hw.memsize").filter(|&t| t > 0)?;
    let page = sysctl_u64(c"hw.pagesize")?;
    let free = sysctl_u64(c"vm.page_free_count")?;
    // File-backed and purgeable pages are reclaimed without swapping.
    let cached = sysctl_u64(c"vm.page_pageable_external_count").unwrap_or(0);
    let purgeable = sysctl_u64(c"vm.page_purgeable_count").unwrap_or(0);
    Some(((free + cached + purgeable) * page).min(total))
}

#[cfg(target_os = "linux")]
fn machine_available_ram() -> Option<u64> {
    let info = std::fs::read_to_string("/proc/meminfo").ok()?;
    let line = info.lines().find_map(|l| l.strip_prefix("MemAvailable:"))?;
    let kb = line.split_whitespace().next()?.parse::<u64>().ok()?;
    Some(kb * 1024)
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn machine_available_ram() -> Option<u64> {
    None
}

/// A heap-allocated byte buffer aligned to the Direct I/O boundary (4096 bytes).
pub struct AlignedBuffer {
    ptr: *mut u8,
    layout: Layout,
    len: usize,
}

unsafe impl Send for AlignedBuffer {}
unsafe impl Sync for AlignedBuffer {}

impl AlignedBuffer {
    /// Creates a new zeroed buffer aligned to 4096 bytes with the specified capacity.
    /// The size is rounded up to the nearest multiple of `DIRECT_IO_ALIGNMENT`.
    pub fn new(min_size: usize) -> Self {
        let aligned_size = (min_size + DIRECT_IO_ALIGNMENT - 1) & !(DIRECT_IO_ALIGNMENT - 1);
        let layout =
            Layout::from_size_align(aligned_size.max(DIRECT_IO_ALIGNMENT), DIRECT_IO_ALIGNMENT)
                .expect("Invalid layout for AlignedBuffer");
        let ptr = unsafe { alloc_zeroed(layout) };
        if ptr.is_null() {
            std::alloc::handle_alloc_error(layout);
        }
        Self {
            ptr,
            layout,
            len: aligned_size,
        }
    }

    /// Creates an aligned buffer initialized with the provided data slice.
    pub fn from_slice(data: &[u8]) -> Self {
        let buf = Self::new(data.len());
        unsafe {
            std::ptr::copy_nonoverlapping(data.as_ptr(), buf.ptr, data.len());
        }
        buf
    }

    #[inline]
    pub fn as_slice(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.ptr, self.len) }
    }

    #[inline]
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        unsafe { std::slice::from_raw_parts_mut(self.ptr, self.len) }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.len
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[inline]
    pub fn as_ptr(&self) -> *const u8 {
        self.ptr
    }

    #[inline]
    pub fn as_mut_ptr(&mut self) -> *mut u8 {
        self.ptr
    }
}

impl Drop for AlignedBuffer {
    fn drop(&mut self) {
        unsafe {
            dealloc(self.ptr, self.layout);
        }
    }
}

impl std::ops::Deref for AlignedBuffer {
    type Target = [u8];
    fn deref(&self) -> &Self::Target {
        self.as_slice()
    }
}

impl std::ops::DerefMut for AlignedBuffer {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.as_mut_slice()
    }
}

impl Clone for AlignedBuffer {
    fn clone(&self) -> Self {
        let new_buf = Self::new(self.len);
        unsafe {
            std::ptr::copy_nonoverlapping(self.ptr, new_buf.ptr, self.len);
        }
        new_buf
    }
}

/// Direct I/O File wrapper supporting zero OS page cache pollution.
pub struct DirectFile {
    file: File,
    path: PathBuf,
    is_direct: bool,
}

impl DirectFile {
    /// Opens or creates a file with Direct I/O enabled where supported.
    pub fn open(path: &Path, read: bool, write: bool, create: bool) -> io::Result<Self> {
        let mut options = OpenOptions::new();
        options.read(read).write(write).create(create);

        #[cfg(all(target_os = "linux", not(target_arch = "wasm32")))]
        {
            use std::os::unix::fs::OpenOptionsExt;
            // On Linux, try opening with O_DIRECT flag
            let direct_enabled =
                std::env::var("HS_DIRECT_IO").unwrap_or_else(|_| "1".to_string()) != "0";
            if direct_enabled {
                options.custom_flags(libc::O_DIRECT);
            }
        }

        #[cfg(target_os = "linux")]
        let (file, is_direct) = match options.open(path) {
            Ok(f) => {
                let direct_enabled =
                    std::env::var("HS_DIRECT_IO").unwrap_or_else(|_| "1".to_string()) != "0";
                (f, direct_enabled)
            }
            Err(_e) => {
                // If O_DIRECT failed (e.g. tmpfs or filesystem without O_DIRECT support), fallback to standard OpenOptions
                let f = OpenOptions::new()
                    .read(read)
                    .write(write)
                    .create(create)
                    .open(path)?;
                (f, false)
            }
        };

        #[cfg(not(target_os = "linux"))]
        let file = options.open(path)?;
        #[cfg(target_os = "macos")]
        let mut is_direct = false;
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        let is_direct = false;

        #[cfg(all(target_os = "macos", unix))]
        {
            let direct_enabled =
                std::env::var("HS_DIRECT_IO").unwrap_or_else(|_| "1".to_string()) != "0";
            if direct_enabled {
                // F_NOCACHE disables OS page cache buffering on macOS
                let fd = file.as_raw_fd();
                let res = unsafe { libc::fcntl(fd, libc::F_NOCACHE, 1) };
                if res != -1 {
                    is_direct = true;
                }
            }
        }

        Ok(Self {
            file,
            path: path.to_path_buf(),
            is_direct,
        })
    }

    #[inline]
    pub fn is_direct(&self) -> bool {
        self.is_direct
    }

    #[inline]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Reads aligned bytes from the specified file offset directly into an `AlignedBuffer`.
    pub fn read_aligned_at(&self, offset: u64, buf: &mut AlignedBuffer) -> io::Result<()> {
        #[cfg(all(target_os = "linux", not(target_arch = "wasm32")))]
        {
            if let Err(e) = crate::pos_io::read_exact_at(&self.file, buf.as_mut_slice(), offset) {
                if e.raw_os_error() == Some(libc::EINVAL) {
                    let fd = self.file.as_raw_fd();
                    let flags = unsafe { libc::fcntl(fd, libc::F_GETFL) };
                    if flags != -1 {
                        let _ = unsafe { libc::fcntl(fd, libc::F_SETFL, flags & !libc::O_DIRECT) };
                    }
                    return crate::pos_io::read_exact_at(&self.file, buf.as_mut_slice(), offset);
                }
                return Err(e);
            }
            Ok(())
        }
        #[cfg(not(target_os = "linux"))]
        {
            crate::pos_io::read_exact_at(&self.file, buf.as_mut_slice(), offset)
        }
    }

    /// Writes an aligned slice to the specified file offset.
    pub fn write_aligned_at(&self, offset: u64, buf: &[u8]) -> io::Result<()> {
        #[cfg(all(target_os = "linux", not(target_arch = "wasm32")))]
        {
            if let Err(e) = crate::pos_io::write_all_at(&self.file, buf, offset) {
                if e.raw_os_error() == Some(libc::EINVAL) {
                    let fd = self.file.as_raw_fd();
                    let flags = unsafe { libc::fcntl(fd, libc::F_GETFL) };
                    if flags != -1 {
                        let _ = unsafe { libc::fcntl(fd, libc::F_SETFL, flags & !libc::O_DIRECT) };
                    }
                    return crate::pos_io::write_all_at(&self.file, buf, offset);
                }
                return Err(e);
            }
            Ok(())
        }
        #[cfg(not(target_os = "linux"))]
        {
            crate::pos_io::write_all_at(&self.file, buf, offset)
        }
    }

    pub fn set_len(&self, size: u64) -> io::Result<()> {
        self.file.set_len(size)
    }

    pub fn len(&self) -> io::Result<u64> {
        self.file.metadata().map(|m| m.len())
    }

    pub fn sync_all(&self) -> io::Result<()> {
        self.file.sync_all()
    }
}

#[allow(clippy::needless_pass_by_value)] // used as a `map_err` callback
fn read_failed(e: io::Error) -> String {
    format!("Direct I/O batch read failed: {e}")
}

/// Chunk segment for Direct I/O vector storage.
struct DirectSegment {
    file: DirectFile,
    #[allow(dead_code)]
    chunk_id: usize,
    #[allow(dead_code)]
    capacity: usize,
}

/// Direct I/O & Thread-Per-Core Vector Storage Engine (v4.0.0).
/// Stores vectors in 4096-byte aligned segments (`v4_chunk_N.hyp`),
/// bypassing kernel page cache locks and TLB shootdowns.
pub struct DirectVectorStore {
    base_path: PathBuf,
    element_size: usize,
    stride: usize,
    count: AtomicUsize,
    segments: ArcSwap<Vec<Arc<DirectSegment>>>,
    append_lock: Mutex<()>,
    direct_io_enabled: bool,
}

impl DirectVectorStore {
    const VECTORS_PER_SEGMENT: usize = 32768; // 32K vectors per segment chunk
    const BATCH_BUF_BYTES: usize = 64 * 1024;

    pub fn new(base_path: &Path, element_size: usize) -> io::Result<Self> {
        if !base_path.exists() {
            std::fs::create_dir_all(base_path)?;
        }

        // Each vector slot is aligned to at least 64 bytes (cache-line)
        let stride = (element_size + 63) & !63;

        let mut segments = Vec::new();
        let mut i = 0;
        loop {
            let path = base_path.join(format!("v4_chunk_{i}.hyp"));
            if !path.exists() {
                if i == 0 {
                    let seg = Self::create_segment(&path, i, stride)?;
                    segments.push(Arc::new(seg));
                }
                break;
            }
            let seg = Self::open_segment(&path, i, stride)?;
            segments.push(Arc::new(seg));
            i += 1;
        }

        let direct_io_enabled = segments.first().map(|s| s.file.is_direct()).unwrap_or(true);

        Ok(Self {
            base_path: base_path.to_path_buf(),
            element_size,
            stride,
            count: AtomicUsize::new(0),
            segments: ArcSwap::from_pointee(segments),
            append_lock: Mutex::new(()),
            direct_io_enabled,
        })
    }

    fn create_segment(path: &Path, chunk_id: usize, stride: usize) -> io::Result<DirectSegment> {
        let file = DirectFile::open(path, true, true, true)?;
        let total_bytes = (Self::VECTORS_PER_SEGMENT * stride) as u64;
        // Pre-allocate segment aligned to 4096 bytes
        let aligned_total =
            (total_bytes + DIRECT_IO_ALIGNMENT as u64 - 1) & !(DIRECT_IO_ALIGNMENT as u64 - 1);
        file.set_len(aligned_total)?;

        Ok(DirectSegment {
            file,
            chunk_id,
            capacity: Self::VECTORS_PER_SEGMENT,
        })
    }

    fn open_segment(path: &Path, chunk_id: usize, _stride: usize) -> io::Result<DirectSegment> {
        let file = DirectFile::open(path, true, true, false)?;
        Ok(DirectSegment {
            file,
            chunk_id,
            capacity: Self::VECTORS_PER_SEGMENT,
        })
    }

    #[inline]
    pub fn count(&self) -> usize {
        self.count.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn segment_count(&self) -> usize {
        self.segments.load().len()
    }

    /// Fsyncs every segment.
    pub fn sync(&self) -> io::Result<()> {
        for segment in self.segments.load().iter() {
            segment.file.sync_all()?;
        }
        Ok(())
    }

    #[inline]
    pub const fn vectors_per_segment() -> usize {
        Self::VECTORS_PER_SEGMENT
    }

    #[inline]
    pub fn is_direct_io(&self) -> bool {
        self.direct_io_enabled
    }

    /// Appends a vector to Direct I/O storage.
    pub fn append(&self, vector_bytes: &[u8]) -> Result<u32, String> {
        if vector_bytes.len() != self.element_size {
            return Err(format!(
                "Vector size mismatch: {} vs {}",
                vector_bytes.len(),
                self.element_size
            ));
        }

        let id = self.count.fetch_add(1, Ordering::SeqCst);
        let segment_idx = id / Self::VECTORS_PER_SEGMENT;
        let local_idx = id % Self::VECTORS_PER_SEGMENT;

        self.ensure_segment(segment_idx)?;

        let _guard = self.append_lock.lock();

        let segs = self.segments.load();
        let segment = &segs[segment_idx];

        let offset = (local_idx * self.stride) as u64;

        // Position of the 4KB block containing this vector
        let block_offset = offset & !(DIRECT_IO_ALIGNMENT as u64 - 1);
        let in_block_offset = (offset - block_offset) as usize;
        let span = in_block_offset + self.element_size;
        let blocks_len = span.div_ceil(DIRECT_IO_ALIGNMENT) * DIRECT_IO_ALIGNMENT;

        let mut aligned_buf = AlignedBuffer::new(blocks_len);
        // Pre-read existing block contents if partially populated
        // The block holds neighbouring vectors: never write it back after a failed read.
        segment
            .file
            .read_aligned_at(block_offset, &mut aligned_buf)
            .map_err(|e| format!("Direct I/O read failed at offset {block_offset}: {e}"))?;

        aligned_buf[in_block_offset..in_block_offset + self.element_size]
            .copy_from_slice(vector_bytes);

        // Direct write with hardware 4096-byte block alignment
        segment
            .file
            .write_aligned_at(block_offset, &aligned_buf)
            .map_err(|e| format!("Direct I/O write failed at offset {block_offset}: {e}"))?;

        Ok(id as u32)
    }

    /// Writes a vector at an arbitrary `id` (growing segments on demand if needed).
    pub fn put_at(&self, id: u32, vector_bytes: &[u8]) -> Result<(), String> {
        if vector_bytes.len() != self.element_size {
            return Err(format!(
                "Vector size mismatch: {} vs {}",
                vector_bytes.len(),
                self.element_size
            ));
        }
        let id_val = id as usize;
        let segment_idx = id_val / Self::VECTORS_PER_SEGMENT;
        let local_idx = id_val % Self::VECTORS_PER_SEGMENT;

        self.ensure_segment(segment_idx)?;
        let _guard = self.append_lock.lock();

        let segs = self.segments.load();
        let segment = &segs[segment_idx];
        let offset = (local_idx * self.stride) as u64;
        let block_offset = offset & !(DIRECT_IO_ALIGNMENT as u64 - 1);
        let in_block_offset = (offset - block_offset) as usize;
        let span = in_block_offset + self.element_size;
        let blocks_len = span.div_ceil(DIRECT_IO_ALIGNMENT) * DIRECT_IO_ALIGNMENT;

        let mut aligned_buf = AlignedBuffer::new(blocks_len);
        // The block holds neighbouring vectors: never write it back after a failed read.
        segment
            .file
            .read_aligned_at(block_offset, &mut aligned_buf)
            .map_err(|e| format!("Direct I/O read failed at offset {block_offset}: {e}"))?;
        aligned_buf[in_block_offset..in_block_offset + self.element_size]
            .copy_from_slice(vector_bytes);

        segment
            .file
            .write_aligned_at(block_offset, &aligned_buf)
            .map_err(|e| format!("Direct I/O write failed at offset {block_offset}: {e}"))?;

        self.count.fetch_max(id_val + 1, Ordering::AcqRel);
        Ok(())
    }

    /// Appends a batch of vectors using 64 KiB aligned block writes (eliminating per-vector
    /// 4 KiB read-modify-write overhead). Returns the starting `u32` ID.
    pub fn append_batch(&self, vectors: &[&[u8]]) -> Result<u32, String> {
        if vectors.is_empty() {
            return Ok(self.count.load(Ordering::Relaxed) as u32);
        }
        for v in vectors {
            if v.len() != self.element_size {
                return Err(format!(
                    "Vector size mismatch: {} vs {}",
                    v.len(),
                    self.element_size
                ));
            }
        }

        let first_id = self.count.fetch_add(vectors.len(), Ordering::SeqCst);
        let last_seg = (first_id + vectors.len() - 1) / Self::VECTORS_PER_SEGMENT;
        self.ensure_segment(last_seg)?;

        let _guard = self.append_lock.lock();
        let segs = self.segments.load();
        let mut buf = AlignedBuffer::new(Self::BATCH_BUF_BYTES);
        let mut blk_buf = AlignedBuffer::new(DIRECT_IO_ALIGNMENT);

        let mut cursor = 0usize;
        while cursor < vectors.len() {
            let gid = first_id + cursor;
            let seg_idx = gid / Self::VECTORS_PER_SEGMENT;
            let local_start = gid % Self::VECTORS_PER_SEGMENT;
            let seg_avail = Self::VECTORS_PER_SEGMENT - local_start;
            let take = (vectors.len() - cursor).min(seg_avail);
            let segment = &segs[seg_idx];

            let mut seg_pos = 0usize;
            while seg_pos < take {
                let start_off = ((local_start + seg_pos) * self.stride) as u64;
                let win_start = start_off & !(DIRECT_IO_ALIGNMENT as u64 - 1);
                let max_win_end = win_start + Self::BATCH_BUF_BYTES as u64;

                let mut batch_end = seg_pos;
                while batch_end < take {
                    let v_end =
                        ((local_start + batch_end) * self.stride + self.element_size) as u64;
                    if v_end > max_win_end {
                        break;
                    }
                    batch_end += 1;
                }
                if batch_end == seg_pos {
                    // Single vector larger than 64 KiB: fallback to per-vector aligned write
                    let v = vectors[cursor + seg_pos];
                    let in_blk = (start_off - win_start) as usize;
                    let blks = (in_blk + self.element_size).div_ceil(DIRECT_IO_ALIGNMENT)
                        * DIRECT_IO_ALIGNMENT;
                    let mut single = AlignedBuffer::new(blks);
                    segment
                        .file
                        .read_aligned_at(win_start, &mut single)
                        .map_err(read_failed)?;
                    single[in_blk..in_blk + self.element_size].copy_from_slice(v);
                    segment
                        .file
                        .write_aligned_at(win_start, &single)
                        .map_err(|e| format!("Direct I/O batch write failed: {e}"))?;
                    seg_pos += 1;
                    continue;
                }

                let end_off =
                    ((local_start + batch_end - 1) * self.stride + self.element_size) as u64;
                let win_end =
                    (end_off + DIRECT_IO_ALIGNMENT as u64 - 1) & !(DIRECT_IO_ALIGNMENT as u64 - 1);
                let win_len = (win_end - win_start) as usize;
                let dst = &mut buf.as_mut_slice()[..win_len];
                dst.fill(0);

                // The first and last blocks may hold vectors outside this batch.
                if start_off > win_start || win_len == DIRECT_IO_ALIGNMENT {
                    segment
                        .file
                        .read_aligned_at(win_start, &mut blk_buf)
                        .map_err(read_failed)?;
                    dst[..DIRECT_IO_ALIGNMENT]
                        .copy_from_slice(&blk_buf.as_slice()[..DIRECT_IO_ALIGNMENT]);
                }
                if end_off < win_end && win_len > DIRECT_IO_ALIGNMENT {
                    let tail_off = win_end - DIRECT_IO_ALIGNMENT as u64;
                    segment
                        .file
                        .read_aligned_at(tail_off, &mut blk_buf)
                        .map_err(read_failed)?;
                    dst[win_len - DIRECT_IO_ALIGNMENT..]
                        .copy_from_slice(&blk_buf.as_slice()[..DIRECT_IO_ALIGNMENT]);
                }

                for k in seg_pos..batch_end {
                    let off = ((local_start + k) * self.stride) as u64 - win_start;
                    let uoff = off as usize;
                    dst[uoff..uoff + self.element_size].copy_from_slice(vectors[cursor + k]);
                }

                segment
                    .file
                    .write_aligned_at(win_start, dst)
                    .map_err(|e| format!("Direct I/O batch write failed: {e}"))?;
                seg_pos = batch_end;
            }
            cursor += take;
        }

        Ok(first_id as u32)
    }

    /// Reads a vector by ID using direct aligned buffer read (reusing thread-local buffer).
    pub fn read_vector(&self, id: u32, out: &mut [u8]) -> Result<(), String> {
        let id_val = id as usize;
        let segment_idx = id_val / Self::VECTORS_PER_SEGMENT;
        let local_idx = id_val % Self::VECTORS_PER_SEGMENT;

        let segs = self.segments.load();
        if segment_idx >= segs.len() {
            return Err(format!("Vector ID {id} out of bounds"));
        }

        let segment = &segs[segment_idx];
        let offset = (local_idx * self.stride) as u64;

        // Position of the 4KB block containing this vector
        let block_offset = offset & !(DIRECT_IO_ALIGNMENT as u64 - 1);
        let in_block_offset = (offset - block_offset) as usize;
        let needed = self.stride + DIRECT_IO_ALIGNMENT;

        std::thread_local! {
            static READ_BUF: std::cell::RefCell<Option<AlignedBuffer>> =
                const { std::cell::RefCell::new(None) };
        }

        READ_BUF.with(|cell| {
            let mut slot = cell.borrow_mut();
            let buf = match slot.as_mut() {
                Some(b) if b.len() >= needed => b,
                _ => {
                    *slot = Some(AlignedBuffer::new(needed));
                    slot.as_mut().unwrap()
                }
            };
            segment
                .file
                .read_aligned_at(block_offset, buf)
                .map_err(|e| format!("Direct I/O read failed at offset {block_offset}: {e}"))?;

            let end = (in_block_offset + self.element_size).min(buf.len());
            out.copy_from_slice(&buf[in_block_offset..end]);
            Ok(())
        })
    }

    /// Reads many vectors at once into `out` (`out.len() == ids.len() * element_size`,
    /// results laid out in `ids` order).
    ///
    /// With the `io-uring` feature on Linux all reads of a segment are submitted to the kernel
    /// in a single batch; otherwise (or on any io_uring failure) this degrades to a loop over
    /// [`Self::read_vector`], so the result is identical on every platform.
    pub fn read_vectors_batch(&self, ids: &[u32], out: &mut [u8]) -> Result<(), String> {
        let es = self.element_size;
        if out.len() != ids.len() * es {
            return Err(format!(
                "Output buffer size mismatch: {} vs {}",
                out.len(),
                ids.len() * es
            ));
        }
        if ids.len() >= 2
            && crate::uring_io::io_uring_active()
            && self.read_vectors_batch_uring(ids, out).is_ok()
        {
            return Ok(());
        }
        if ids.len() >= 8 {
            let threads = (ids.len() / 4).clamp(2, 4);
            let chunk_items = ids.len().div_ceil(threads);
            let first_err: Mutex<Option<String>> = Mutex::new(None);
            std::thread::scope(|s| {
                for (id_chunk, out_chunk) in ids
                    .chunks(chunk_items)
                    .zip(out.chunks_mut(chunk_items * es))
                {
                    s.spawn(|| {
                        for (i, &id) in id_chunk.iter().enumerate() {
                            if let Err(e) =
                                self.read_vector(id, &mut out_chunk[i * es..(i + 1) * es])
                            {
                                let mut g = first_err.lock();
                                if g.is_none() {
                                    *g = Some(e);
                                }
                                return;
                            }
                        }
                    });
                }
            });
            if let Some(err) = first_err.into_inner() {
                return Err(err);
            }
            return Ok(());
        }
        for (i, &id) in ids.iter().enumerate() {
            self.read_vector(id, &mut out[i * es..(i + 1) * es])?;
        }
        Ok(())
    }

    fn read_vectors_batch_uring(&self, ids: &[u32], out: &mut [u8]) -> io::Result<()> {
        use crate::uring_io::{read_raw_batch_at, RawRead};
        use std::collections::BTreeMap;

        let es = self.element_size;
        let segs = self.segments.load();
        // Worst case: vector starts at the last byte of a block and spans one extra block.
        let slot_len =
            (DIRECT_IO_ALIGNMENT + es + DIRECT_IO_ALIGNMENT - 1) & !(DIRECT_IO_ALIGNMENT - 1);
        let mut buf = AlignedBuffer::new(slot_len * ids.len());
        let base = buf.as_mut_ptr();

        // segment -> [(position in `ids`, in-block offset, raw read)]
        let mut per_seg: BTreeMap<usize, Vec<(usize, usize, RawRead)>> = BTreeMap::new();
        for (i, &id) in ids.iter().enumerate() {
            let id_val = id as usize;
            let seg_idx = id_val / Self::VECTORS_PER_SEGMENT;
            if seg_idx >= segs.len() {
                return Err(io::Error::other("vector id out of bounds"));
            }
            let offset = ((id_val % Self::VECTORS_PER_SEGMENT) * self.stride) as u64;
            let block_offset = offset & !(DIRECT_IO_ALIGNMENT as u64 - 1);
            let in_block = (offset - block_offset) as usize;
            let len = (in_block + es + DIRECT_IO_ALIGNMENT - 1) & !(DIRECT_IO_ALIGNMENT - 1);
            per_seg.entry(seg_idx).or_default().push((
                i,
                in_block,
                RawRead {
                    offset: block_offset,
                    // SAFETY: `i * slot_len + len <= buf.len()` because len <= slot_len.
                    ptr: unsafe { base.add(i * slot_len) },
                    len,
                },
            ));
        }

        for (seg_idx, items) in &per_seg {
            let raws: Vec<RawRead> = items
                .iter()
                .map(|(_, _, r)| RawRead {
                    offset: r.offset,
                    ptr: r.ptr,
                    len: r.len,
                })
                .collect();
            // SAFETY: each RawRead targets a disjoint, 4096-aligned slot of `buf`, which
            // outlives the call.
            unsafe { read_raw_batch_at(&segs[*seg_idx].file.file, &raws)? };
        }

        for items in per_seg.values() {
            for (i, in_block, _) in items {
                let src = i * slot_len + in_block;
                out[i * es..(i + 1) * es].copy_from_slice(&buf[src..src + es]);
            }
        }
        Ok(())
    }

    fn ensure_segment(&self, segment_idx: usize) -> Result<(), String> {
        let segs = self.segments.load();
        if segment_idx < segs.len() {
            return Ok(());
        }

        let _guard = self.append_lock.lock();
        let segs = self.segments.load();
        if segment_idx < segs.len() {
            return Ok(());
        }

        let mut new_segs = (**segs).clone();
        for i in new_segs.len()..=segment_idx {
            let path = self.base_path.join(format!("v4_chunk_{i}.hyp"));
            let seg = Self::create_segment(&path, i, self.stride)
                .map_err(|e| format!("Failed to create direct segment {i}: {e}"))?;
            new_segs.push(Arc::new(seg));
        }

        self.segments.store(Arc::new(new_segs));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_aligned_buffer_alignment() {
        let buf = AlignedBuffer::new(100);
        assert_eq!(buf.len() % DIRECT_IO_ALIGNMENT, 0);
        assert_eq!(buf.as_ptr() as usize % DIRECT_IO_ALIGNMENT, 0);

        let data = vec![42u8; 5000];
        let buf_data = AlignedBuffer::from_slice(&data);
        assert_eq!(buf_data.as_ptr() as usize % DIRECT_IO_ALIGNMENT, 0);
        assert_eq!(&buf_data[..5000], &data[..]);
    }

    #[test]
    fn test_direct_vector_store_roundtrip() {
        let dir = tempdir().unwrap();
        let element_size = 128; // e.g. 128-byte quantized vector
        let store = DirectVectorStore::new(dir.path(), element_size).unwrap();

        let v0 = vec![1u8; element_size];
        let v1 = vec![2u8; element_size];
        let v2 = vec![3u8; element_size];

        let id0 = store.append(&v0).unwrap();
        let id1 = store.append(&v1).unwrap();
        let id2 = store.append(&v2).unwrap();

        assert_eq!(id0, 0);
        assert_eq!(id1, 1);
        assert_eq!(id2, 2);

        let mut out = vec![0u8; element_size];
        store.read_vector(0, &mut out).unwrap();
        assert_eq!(out, v0);

        store.read_vector(1, &mut out).unwrap();
        assert_eq!(out, v1);

        store.read_vector(2, &mut out).unwrap();
        assert_eq!(out, v2);
    }

    #[test]
    fn test_read_vectors_batch_matches_single_reads() {
        let dir = tempdir().unwrap();
        // 1000-byte elements -> stride 1024; vectors straddle 4 KiB block boundaries.
        let element_size = 1000;
        let store = DirectVectorStore::new(dir.path(), element_size).unwrap();
        let mut expected = Vec::new();
        for i in 0..40u32 {
            let v: Vec<u8> = (0..element_size)
                .map(|j| ((i as usize * 7 + j) % 253) as u8)
                .collect();
            store.append(&v).unwrap();
            expected.push(v);
        }
        let ids = [39u32, 0, 5, 4, 17, 17, 31];
        let mut out = vec![0u8; ids.len() * element_size];
        store.read_vectors_batch(&ids, &mut out).unwrap();
        for (i, &id) in ids.iter().enumerate() {
            assert_eq!(
                &out[i * element_size..(i + 1) * element_size],
                &expected[id as usize][..]
            );
        }
        let mut bad = vec![0u8; element_size];
        assert!(store.read_vectors_batch(&[1_000_000], &mut bad).is_err());
    }

    #[test]
    fn test_append_batch_put_at_and_parallel_read_batch() {
        let dir = tempdir().unwrap();
        let element_size = 3076; // 768 * 4 + 4
        let store = DirectVectorStore::new(dir.path(), element_size).unwrap();

        let vecs: Vec<Vec<u8>> = (0..64u32)
            .map(|i| {
                (0..element_size)
                    .map(|j| ((i as usize * 13 + j) % 251) as u8)
                    .collect()
            })
            .collect();
        let refs: Vec<&[u8]> = vecs.iter().map(Vec::as_slice).collect();
        let first_id = store.append_batch(&refs).unwrap();
        assert_eq!(first_id, 0);
        assert_eq!(store.count(), 64);

        // Sparse put_at beyond current segment
        let sparse = vec![0xABu8; element_size];
        store.put_at(33_000, &sparse).unwrap();
        assert_eq!(store.segment_count(), 2);

        let ids: Vec<u32> = (0..40u32).rev().collect();
        let mut out = vec![0u8; ids.len() * element_size];
        store.read_vectors_batch(&ids, &mut out).unwrap();
        for (i, &id) in ids.iter().enumerate() {
            assert_eq!(
                &out[i * element_size..(i + 1) * element_size],
                &vecs[id as usize][..]
            );
        }

        let mut sparse_out = vec![0u8; element_size];
        store.read_vector(33_000, &mut sparse_out).unwrap();
        assert_eq!(sparse_out, sparse);
    }
}
