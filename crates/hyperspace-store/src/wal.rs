#![allow(clippy::cast_possible_truncation)]
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use crc32fast::Hasher;
use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{self, BufWriter, Cursor, Read, Write};
use std::path::{Path, PathBuf};

const WAL_V3_MAGIC: u8 = 0xFF;

/// Group commit coordinator shared by a [`Wal`] and its waiters.
///
/// Writers append under the WAL lock and only `write(2)` to the OS there; durability is
/// obtained afterwards, *outside* the lock, via [`CommitTicket::wait`]. The first waiter
/// becomes the leader and issues one `fdatasync` covering every record written so far;
/// concurrent waiters are released by that same fsync (classic group commit), so N
/// concurrent strict writers cost ~1 fsync instead of N serialized ones.
#[derive(Debug)]
pub struct GroupCommit {
    file: parking_lot::Mutex<File>,
    written: std::sync::atomic::AtomicU64,
    state: parking_lot::Mutex<GroupState>,
    cv: parking_lot::Condvar,
}

#[derive(Debug, Default)]
struct GroupState {
    synced: u64,
    syncing: bool,
    /// Set by the first failed fsync. The kernel may drop the dirty pages of a failed
    /// fsync, so a later "successful" one proves nothing: the log stays failed.
    failed: bool,
}

fn poisoned() -> io::Error {
    io::Error::other("WAL is in a failed state after an fsync error; restart the server")
}

/// Makes a create / rename inside `dir` durable.
pub fn sync_dir(dir: &Path) -> io::Result<()> {
    #[cfg(unix)]
    File::open(dir)?.sync_all()?;
    #[cfg(not(unix))]
    let _ = dir;
    Ok(())
}

impl GroupCommit {
    fn new(file: File) -> Self {
        Self {
            file: parking_lot::Mutex::new(file),
            written: std::sync::atomic::AtomicU64::new(0),
            state: parking_lot::Mutex::new(GroupState::default()),
            cv: parking_lot::Condvar::new(),
        }
    }

    /// Blocks until every record with sequence `<= target` is on stable storage.
    pub fn sync_through(&self, target: u64) -> io::Result<()> {
        let mut st = self.state.lock();
        loop {
            if st.synced >= target {
                return Ok(());
            }
            if st.failed {
                return Err(poisoned());
            }
            if st.syncing {
                self.cv.wait(&mut st);
                continue;
            }
            st.syncing = true;
            let upto = self.written.load(std::sync::atomic::Ordering::Acquire);
            drop(st);
            let res = self.file.lock().sync_data();
            st = self.state.lock();
            st.syncing = false;
            if res.is_ok() {
                st.synced = st.synced.max(upto);
            } else {
                st.failed = true;
            }
            self.cv.notify_all();
            res?;
        }
    }

    fn failed(&self) -> bool {
        self.state.lock().failed
    }

    fn pending(&self) -> bool {
        self.state.lock().synced < self.written.load(std::sync::atomic::Ordering::Acquire)
    }
}

/// Proof that a record reached the OS; [`Self::wait`] makes it durable (group fsync).
#[derive(Debug, Clone)]
pub struct CommitTicket {
    group: std::sync::Arc<GroupCommit>,
    seq: u64,
}

impl CommitTicket {
    /// Blocks until the record is durable. Call outside the WAL lock (e.g. `spawn_blocking`).
    pub fn wait(&self) -> io::Result<()> {
        self.group.sync_through(self.seq)
    }
}

/// Durability mode for Write-Ahead Log.
///
/// In every mode a record is handed to the OS before the append returns, so an
/// acknowledged write survives a crash of the process. The modes differ in when it
/// survives a crash of the machine.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WalSyncMode {
    /// Fsync before the write is acknowledged.
    Strict,
    /// The OS decides when to write back (a power loss may cost the last seconds).
    Async,
    /// Background fsync every `HYPERSPACE_WAL_BATCH_INTERVAL` ms (default 100).
    Batch,
}

/// What [`Wal::replay`] found in a segment.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ReplayReport {
    /// Valid records passed to the callback.
    pub records: u64,
    /// Damaged regions skipped because valid records follow them.
    pub corrupt_regions: u64,
    /// Bytes of a torn tail (an append cut short by a crash).
    pub torn_tail_bytes: u64,
}

/// Write-Ahead Log implementation for durability.
/// Appends operations to a log file with CRC32 checksums.
#[derive(Debug)]
pub struct Wal {
    file: BufWriter<File>,
    mode: WalSyncMode,
    path: std::path::PathBuf,
    current_size: u64,
    size_limit: u64,
    pending_entries: u64,
    /// Reusable scratch buffer for zero-alloc serialization
    scratch_buf: Vec<u8>,
    /// Group-commit state (fsync off the WAL lock, coalesced across writers).
    group: std::sync::Arc<GroupCommit>,
    /// Monotonic count of records handed to the OS (survives rotation).
    seq: u64,
    /// When set, `Strict` appends skip the inline fsync; the caller waits on a ticket.
    defer_sync: bool,
    /// Number of the newest frozen segment; new ones are always larger.
    last_frozen: u64,
}

/// Represents an operation stored in the WAL.
#[derive(Debug)]
pub enum WalEntry {
    Insert {
        id: u32,
        vector: Vec<f64>,
        metadata: HashMap<String, String>,
        logical_clock: u64,
    },
    Insert64 {
        id: u64,
        vector: Vec<f64>,
        metadata: HashMap<String, String>,
        logical_clock: u64,
    },
    Delete {
        id: u64,
        logical_clock: u64,
    },
    UpdatePayload {
        id: u64,
        metadata: HashMap<String, String>,
        logical_clock: u64,
    },
}

impl Wal {
    pub fn new(path: &std::path::Path, mode: WalSyncMode) -> io::Result<Self> {
        let file = OpenOptions::new().create(true).append(true).open(path)?;
        let metadata = file.metadata()?;
        let current_size = metadata.len();
        // Default 512 MB segment size (Quick Win #2: increased from 75 MB for better performance)
        // Can be overridden via set_size_limit() based on HS_WAL_SEGMENT_SIZE_MB env var
        // Batch mode fsync interval from env var (default 100ms)
        let batch_fsync_interval_ms = std::env::var("HYPERSPACE_WAL_BATCH_INTERVAL")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(100);
        let group = std::sync::Arc::new(GroupCommit::new(file.try_clone()?));
        if mode == WalSyncMode::Batch {
            Self::spawn_batch_syncer(&group, batch_fsync_interval_ms);
        }
        Ok(Self {
            file: BufWriter::with_capacity(128 * 1024, file),
            mode,
            path: path.to_owned(),
            current_size,
            size_limit: 512 * 1024 * 1024,
            pending_entries: 0,
            scratch_buf: Vec::with_capacity(4096),
            group,
            seq: 0,
            defer_sync: false,
            last_frozen: 0,
        })
    }

    /// Batch mode: a background thread fsyncs flushed records every interval, so no
    /// writer ever pays an fsync while holding the WAL lock. Exits with the WAL.
    fn spawn_batch_syncer(group: &std::sync::Arc<GroupCommit>, interval_ms: u64) {
        let weak = std::sync::Arc::downgrade(group);
        let interval = std::time::Duration::from_millis(interval_ms.max(1));
        let _ = std::thread::Builder::new()
            .name("hs-wal-sync".into())
            .spawn(move || loop {
                std::thread::sleep(interval);
                let Some(g) = weak.upgrade() else { break };
                if g.pending() {
                    let target = g.written.load(std::sync::atomic::Ordering::Acquire);
                    let _ = g.sync_through(target);
                }
            });
    }

    /// Hands buffered records to the OS and returns a ticket for their durability.
    pub fn commit_ticket(&mut self) -> io::Result<CommitTicket> {
        if self.group.failed() {
            return Err(poisoned());
        }
        self.file.flush()?;
        self.group
            .written
            .store(self.seq, std::sync::atomic::Ordering::Release);
        Ok(CommitTicket {
            group: std::sync::Arc::clone(&self.group),
            seq: self.seq,
        })
    }

    /// `true` when every append must be durable before acknowledging (`Strict` mode).
    pub fn is_strict(&self) -> bool {
        self.mode == WalSyncMode::Strict
    }

    /// Like [`Self::append`] but never fsyncs under the caller's lock: returns a ticket to
    /// wait on (outside the lock) when the mode is `Strict` or `durable` is requested.
    pub fn append_with_ticket(
        &mut self,
        id: u32,
        vector: &[f64],
        metadata: &HashMap<String, String>,
        logical_clock: u64,
        durable: bool,
    ) -> io::Result<Option<CommitTicket>> {
        self.defer_sync = true;
        let res = self.append(id, vector, metadata, logical_clock);
        self.defer_sync = false;
        res?;
        if durable || self.is_strict() {
            self.commit_ticket().map(Some)
        } else {
            Ok(None)
        }
    }

    /// Batch counterpart of [`Self::append_with_ticket`].
    pub fn append_batch_with_ticket(
        &mut self,
        entries: &[(&[f64], u32, &HashMap<String, String>)],
        logical_clock: u64,
        durable: bool,
    ) -> io::Result<Option<CommitTicket>> {
        self.defer_sync = true;
        let res = self.append_batch_borrowed(entries, logical_clock);
        self.defer_sync = false;
        res?;
        if durable || self.is_strict() {
            self.commit_ticket().map(Some)
        } else {
            Ok(None)
        }
    }

    /// Runs an append without the `Strict` fsync; the caller waits on
    /// [`Self::commit_ticket`] after releasing its lock.
    fn deferred(&mut self, append: impl FnOnce(&mut Self) -> io::Result<()>) -> io::Result<()> {
        self.defer_sync = true;
        let res = append(self);
        self.defer_sync = false;
        res
    }

    /// [`Self::append_batch_borrowed`] without waiting for the disk.
    pub fn append_batch_deferred(
        &mut self,
        entries: &[(&[f64], u32, &HashMap<String, String>)],
        logical_clock: u64,
    ) -> io::Result<()> {
        self.deferred(|w| w.append_batch_borrowed(entries, logical_clock))
    }

    /// [`Self::append_delete`] without waiting for the disk.
    pub fn append_delete_deferred(&mut self, id: u64, logical_clock: u64) -> io::Result<()> {
        self.deferred(|w| w.append_delete(id, logical_clock))
    }

    /// [`Self::append_update_payload`] without waiting for the disk.
    pub fn append_update_payload_deferred(
        &mut self,
        id: u64,
        metadata: &HashMap<String, String>,
        logical_clock: u64,
    ) -> io::Result<()> {
        self.deferred(|w| w.append_update_payload(id, metadata, logical_clock))
    }

    pub fn set_size_limit(&mut self, limit_bytes: u64) {
        self.size_limit = limit_bytes;
    }

    pub fn is_full(&self) -> bool {
        self.current_size >= self.size_limit
    }

    pub fn size(&self) -> u64 {
        self.current_size
    }

    pub fn pending_entries(&self) -> u64 {
        self.pending_entries
    }

    /// Frozen segments of the log at `path` as `(number, path)`, oldest first.
    pub fn frozen_segments(path: &Path) -> Vec<(u64, PathBuf)> {
        let (Some(dir), Some(stem)) = (path.parent(), path.file_stem().and_then(|s| s.to_str()))
        else {
            return Vec::new();
        };
        let prefix = format!("{stem}.frozen.");
        let mut out: Vec<(u64, PathBuf)> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let name = e.file_name();
                let seq = name.to_str()?.strip_prefix(&prefix)?.parse().ok()?;
                Some((seq, e.path()))
            })
            .collect();
        out.sort_unstable();
        out
    }

    /// Guarantees that future segments are numbered above `seq` (the last checkpoint, whose
    /// segments may already be deleted).
    pub fn set_min_segment(&mut self, seq: u64) {
        self.last_frozen = self.last_frozen.max(seq);
    }

    /// Number of the newest frozen segment created by (or known to) this log.
    pub fn last_segment(&self) -> u64 {
        self.last_frozen
    }

    pub fn rotate(&mut self) -> io::Result<std::path::PathBuf> {
        self.file.flush()?;
        self.file.get_ref().sync_all()?;

        // Segment numbers are strictly increasing (milliseconds, bumped on a tie): replay
        // order and checkpoints depend on them.
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as u64);
        let last = Self::frozen_segments(&self.path)
            .last()
            .map_or(0, |(seq, _)| *seq);
        let seq = now.max(last + 1).max(self.last_frozen + 1);
        let frozen_path = self.path.with_extension(format!("frozen.{seq}"));
        std::fs::rename(&self.path, &frozen_path)?;
        self.last_frozen = seq;

        let file = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(&self.path)?;
        if let Some(parent) = self.path.parent() {
            sync_dir(parent)?;
        }
        // The old segment was fully synced above; point the group at the new file.
        *self.group.file.lock() = file.try_clone()?;
        {
            let mut st = self.group.state.lock();
            st.synced = st.synced.max(self.seq);
        }
        self.group
            .written
            .store(self.seq, std::sync::atomic::Ordering::Release);
        self.file = BufWriter::with_capacity(128 * 1024, file);
        self.current_size = 0;
        self.pending_entries = 0;
        Ok(frozen_path)
    }

    fn serialize_entry_into(
        buf: &mut Vec<u8>,
        id: u32,
        vector: &[f64],
        metadata: &HashMap<String, String>,
        logical_clock: u64,
    ) -> io::Result<()> {
        buf.clear();
        let estimated_size = 1 + 4 + 8 + 4 + vector.len() * 8 + metadata.len() * 32;
        buf.reserve(estimated_size);
        // Internal Format: OpCode 3 (Insert V3 with clock)
        buf.write_u8(3)?;
        buf.write_u32::<LittleEndian>(id)?;
        buf.write_u64::<LittleEndian>(logical_clock)?;

        // Vector
        buf.write_u32::<LittleEndian>(vector.len() as u32)?;
        #[cfg(target_endian = "little")]
        {
            let bytes = unsafe {
                std::slice::from_raw_parts(vector.as_ptr().cast::<u8>(), vector.len() * 8)
            };
            buf.write_all(bytes)?;
        }
        #[cfg(not(target_endian = "little"))]
        {
            for &val in vector {
                buf.write_f64::<LittleEndian>(val)?;
            }
        }

        // Metadata
        buf.write_u32::<LittleEndian>(metadata.len() as u32)?;
        for (k, v) in metadata {
            let k_bytes = k.as_bytes();
            buf.write_u32::<LittleEndian>(k_bytes.len() as u32)?;
            buf.write_all(k_bytes)?;

            let v_bytes = v.as_bytes();
            buf.write_u32::<LittleEndian>(v_bytes.len() as u32)?;
            buf.write_all(v_bytes)?;
        }
        Ok(())
    }

    fn write_scratch_packet(&mut self) -> io::Result<()> {
        let len = self.scratch_buf.len() as u32;
        let mut hasher = Hasher::new();
        hasher.update(&self.scratch_buf);
        let crc = hasher.finalize();

        // Header: [Magic: 1][Length: 4][CRC: 4]
        self.file.write_u8(WAL_V3_MAGIC)?;
        self.file.write_u32::<LittleEndian>(len)?;
        self.file.write_u32::<LittleEndian>(crc)?;

        // Payload
        self.file.write_all(&self.scratch_buf)?;

        // 9 bytes header + payload length
        self.current_size += 9 + self.scratch_buf.len() as u64;
        self.pending_entries += 1;
        self.seq += 1;

        Ok(())
    }

    #[inline]
    fn apply_sync_policy(&mut self) -> io::Result<()> {
        // Every mode hands the record to the OS before the write is acknowledged. `Batch`
        // records are then fsynced by the background syncer.
        let ticket = self.commit_ticket()?;
        if self.mode == WalSyncMode::Strict && !self.defer_sync {
            ticket.wait()?;
        }
        Ok(())
    }

    pub fn append(
        &mut self,
        id: u32,
        vector: &[f64],
        metadata: &HashMap<String, String>,
        logical_clock: u64,
    ) -> io::Result<()> {
        Self::serialize_entry_into(&mut self.scratch_buf, id, vector, metadata, logical_clock)?;
        self.write_scratch_packet()?;
        self.apply_sync_policy()
    }

    fn serialize_entry_u64_into(
        buf: &mut Vec<u8>,
        id: u64,
        vector: &[f64],
        metadata: &HashMap<String, String>,
        logical_clock: u64,
    ) -> io::Result<()> {
        buf.clear();
        let estimated_size = 1 + 8 + 8 + 4 + vector.len() * 8 + metadata.len() * 32;
        buf.reserve(estimated_size);
        // Internal Format: OpCode 4 (Insert V4 with u64 ID and clock)
        buf.write_u8(4)?;
        buf.write_u64::<LittleEndian>(id)?;
        buf.write_u64::<LittleEndian>(logical_clock)?;

        // Vector
        buf.write_u32::<LittleEndian>(vector.len() as u32)?;
        #[cfg(target_endian = "little")]
        {
            let bytes = unsafe {
                std::slice::from_raw_parts(vector.as_ptr().cast::<u8>(), vector.len() * 8)
            };
            buf.write_all(bytes)?;
        }
        #[cfg(not(target_endian = "little"))]
        {
            for &val in vector {
                buf.write_f64::<LittleEndian>(val)?;
            }
        }

        // Metadata
        buf.write_u32::<LittleEndian>(metadata.len() as u32)?;
        for (k, v) in metadata {
            let k_bytes = k.as_bytes();
            buf.write_u32::<LittleEndian>(k_bytes.len() as u32)?;
            buf.write_all(k_bytes)?;

            let v_bytes = v.as_bytes();
            buf.write_u32::<LittleEndian>(v_bytes.len() as u32)?;
            buf.write_all(v_bytes)?;
        }
        Ok(())
    }

    fn serialize_delete_entry_into(
        buf: &mut Vec<u8>,
        id: u64,
        logical_clock: u64,
    ) -> io::Result<()> {
        buf.clear();
        buf.reserve(17);
        // Internal Format: OpCode 5 (Delete V4 with u64 ID and clock)
        buf.write_u8(5)?;
        buf.write_u64::<LittleEndian>(id)?;
        buf.write_u64::<LittleEndian>(logical_clock)?;
        Ok(())
    }

    pub fn append_delete(&mut self, id: u64, logical_clock: u64) -> io::Result<()> {
        Self::serialize_delete_entry_into(&mut self.scratch_buf, id, logical_clock)?;
        self.write_scratch_packet()?;
        self.apply_sync_policy()
    }

    fn serialize_update_payload_entry_into(
        buf: &mut Vec<u8>,
        id: u64,
        metadata: &HashMap<String, String>,
        logical_clock: u64,
    ) -> io::Result<()> {
        buf.clear();
        let estimated_size = 1 + 8 + 8 + 4 + metadata.len() * 32;
        buf.reserve(estimated_size);
        // Internal Format: OpCode 6 (UpdatePayload with u64 ID, clock, and metadata)
        buf.write_u8(6)?;
        buf.write_u64::<LittleEndian>(id)?;
        buf.write_u64::<LittleEndian>(logical_clock)?;

        // Metadata
        buf.write_u32::<LittleEndian>(metadata.len() as u32)?;
        for (k, v) in metadata {
            let k_bytes = k.as_bytes();
            buf.write_u32::<LittleEndian>(k_bytes.len() as u32)?;
            buf.write_all(k_bytes)?;

            let v_bytes = v.as_bytes();
            buf.write_u32::<LittleEndian>(v_bytes.len() as u32)?;
            buf.write_all(v_bytes)?;
        }
        Ok(())
    }

    pub fn append_update_payload(
        &mut self,
        id: u64,
        metadata: &HashMap<String, String>,
        logical_clock: u64,
    ) -> io::Result<()> {
        Self::serialize_update_payload_entry_into(
            &mut self.scratch_buf,
            id,
            metadata,
            logical_clock,
        )?;
        self.write_scratch_packet()?;
        self.apply_sync_policy()
    }

    pub fn append_batch(
        &mut self,
        entries: &[(Vec<f64>, u32, HashMap<String, String>)],
        logical_clock: u64,
    ) -> io::Result<()> {
        for (vector, id, metadata) in entries {
            Self::serialize_entry_into(
                &mut self.scratch_buf,
                *id,
                vector,
                metadata,
                logical_clock,
            )?;
            self.write_scratch_packet()?;
        }
        self.apply_sync_policy()
    }

    pub fn append_batch_borrowed(
        &mut self,
        entries: &[(&[f64], u32, &HashMap<String, String>)],
        logical_clock: u64,
    ) -> io::Result<()> {
        for (vector, id, metadata) in entries {
            Self::serialize_entry_into(
                &mut self.scratch_buf,
                *id,
                vector,
                metadata,
                logical_clock,
            )?;
            self.write_scratch_packet()?;
        }
        self.apply_sync_policy()
    }

    pub fn append_u64(
        &mut self,
        id: u64,
        vector: &[f64],
        metadata: &HashMap<String, String>,
        logical_clock: u64,
    ) -> io::Result<()> {
        Self::serialize_entry_u64_into(&mut self.scratch_buf, id, vector, metadata, logical_clock)?;
        self.write_scratch_packet()?;
        self.apply_sync_policy()
    }

    pub fn append_batch_u64(
        &mut self,
        entries: &[(Vec<f64>, u64, HashMap<String, String>)],
        logical_clock: u64,
    ) -> io::Result<()> {
        for (vector, id, metadata) in entries {
            Self::serialize_entry_u64_into(
                &mut self.scratch_buf,
                *id,
                vector,
                metadata,
                logical_clock,
            )?;
            self.write_scratch_packet()?;
        }
        self.apply_sync_policy()
    }

    pub fn append_batch_u64_borrowed(
        &mut self,
        entries: &[(&[f64], u64, &HashMap<String, String>)],
        logical_clock: u64,
    ) -> io::Result<()> {
        for (vector, id, metadata) in entries {
            Self::serialize_entry_u64_into(
                &mut self.scratch_buf,
                *id,
                vector,
                metadata,
                logical_clock,
            )?;
            self.write_scratch_packet()?;
        }
        self.apply_sync_policy()
    }

    /// Force sync all changes to disk immediately.
    pub fn sync(&mut self) -> io::Result<()> {
        self.commit_ticket()?.wait()
    }
}

impl Drop for Wal {
    fn drop(&mut self) {
        let _ = self.file.flush();
    }
}

impl Wal {
    /// Reads every valid record of a segment in order.
    ///
    /// A torn tail (nothing valid after the damage) is cut off so that new appends follow
    /// the last good record. Damage in the middle is skipped, never truncated: the records
    /// behind it were acknowledged. The damaged segment is then copied to
    /// `<segment>.corrupt` for inspection.
    pub fn replay<F>(path: &Path, callback: F) -> io::Result<ReplayReport>
    where
        F: FnMut(WalEntry),
    {
        let (report, valid_len) = Self::scan(path, callback)?;
        if report.torn_tail_bytes > 0 {
            tracing::warn!(
                "🔥 Healing WAL {}: cutting a torn tail of {} bytes.",
                path.display(),
                report.torn_tail_bytes
            );
            let file = OpenOptions::new().write(true).open(path)?;
            file.set_len(valid_len)?;
            file.sync_all()?;
        }
        if report.corrupt_regions > 0 {
            let mut copy = path.as_os_str().to_owned();
            copy.push(".corrupt");
            let copy = PathBuf::from(copy);
            tracing::warn!(
                "🔥 WAL {} has {} damaged region(s); later records were recovered, a copy is kept in {}.",
                path.display(),
                report.corrupt_regions,
                copy.display()
            );
            if !copy.exists() {
                std::fs::copy(path, &copy)?;
            }
        }
        Ok(report)
    }

    /// Read-only pass over a segment: the report and the length up to the last valid record.
    fn scan<F>(path: &Path, mut callback: F) -> io::Result<(ReplayReport, u64)>
    where
        F: FnMut(WalEntry),
    {
        let mut report = ReplayReport::default();
        if !path.exists() {
            return Ok((report, 0));
        }
        let file = File::open(path)?;
        if file.metadata()?.len() == 0 {
            return Ok((report, 0));
        }
        // SAFETY: segments are only appended to (or cut by `replay`) by the process that
        // owns the collection, which does not do either while it replays them.
        let map = unsafe { memmap2::Mmap::map(&file)? };
        let data: &[u8] = &map;
        let mut pos = 0usize;
        while pos < data.len() {
            if let Some((entry, next)) = Self::record_at(data, pos) {
                callback(entry);
                report.records += 1;
                pos = next;
                continue;
            }
            // Intact but unreadable (written by a newer version): step over it, keep it.
            if let Some((_, next)) = Self::checked_payload(data, pos) {
                tracing::warn!(
                    "⚠️ WAL {}: unknown record at byte {pos} skipped.",
                    path.display()
                );
                report.corrupt_regions += 1;
                pos = next;
                continue;
            }
            // Damaged: find the next checksummed record, if there is one.
            let next = (pos + 1..data.len())
                .filter(|&i| data[i] == WAL_V3_MAGIC)
                .find(|&i| Self::checked_payload(data, i).is_some());
            let Some(next) = next else {
                report.torn_tail_bytes = (data.len() - pos) as u64;
                break;
            };
            tracing::warn!(
                "⚠️ WAL corruption in {} at bytes {pos}..{next}; skipping it.",
                path.display()
            );
            report.corrupt_regions += 1;
            pos = next;
        }
        Ok((report, pos as u64))
    }

    /// The checksummed payload of the V3 record at `pos` and the offset behind it.
    fn checked_payload(data: &[u8], pos: usize) -> Option<(&[u8], usize)> {
        let header = data.get(pos..pos + 9)?;
        if header[0] != WAL_V3_MAGIC {
            return None;
        }
        let len = u32::from_le_bytes(header[1..5].try_into().ok()?) as usize;
        let crc = u32::from_le_bytes(header[5..9].try_into().ok()?);
        let start = pos + 9;
        // An all-zero header is no record; the smallest payload is an opcode.
        if len == 0 {
            return None;
        }
        let payload = data.get(start..start.checked_add(len)?)?;
        let mut hasher = Hasher::new();
        hasher.update(payload);
        (hasher.finalize() == crc).then_some((payload, start + len))
    }

    fn record_at(data: &[u8], pos: usize) -> Option<(WalEntry, usize)> {
        if data[pos] == WAL_V3_MAGIC {
            let (payload, next) = Self::checked_payload(data, pos)?;
            let entry = Self::parse_entry(&mut Cursor::new(payload)).ok()?;
            return Some((entry, next));
        }
        // Legacy V1 / V2 record: opcode, no length and no checksum.
        let mut rest = &data[pos + 1..];
        let (entry, read) = Self::parse_legacy_entry(data[pos], &mut rest).ok()?;
        Some((entry, pos + 1 + read))
    }

    /// Reads a length-prefixed element count, refusing counts the input cannot hold (a
    /// damaged legacy record must not trigger a huge allocation).
    fn bounded_len(count: usize, element: usize, available: usize) -> io::Result<usize> {
        if count.checked_mul(element).is_none_or(|b| b > available) {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "record length exceeds the segment",
            ));
        }
        Ok(count)
    }

    #[allow(clippy::too_many_lines)]
    fn parse_entry(cursor: &mut Cursor<&[u8]>) -> io::Result<WalEntry> {
        let opcode = cursor.read_u8()?;
        match opcode {
            4 => {
                let id = cursor.read_u64::<LittleEndian>()?;
                let logical_clock = cursor.read_u64::<LittleEndian>()?;
                let vec_len = cursor.read_u32::<LittleEndian>()? as usize;
                let vec_len = Self::bounded_len(vec_len, 8, cursor.get_ref().len())?;
                let mut vector = vec![0.0f64; vec_len];
                #[cfg(target_endian = "little")]
                {
                    let bytes = unsafe {
                        std::slice::from_raw_parts_mut(
                            vector.as_mut_ptr().cast::<u8>(),
                            vec_len * 8,
                        )
                    };
                    cursor.read_exact(bytes)?;
                }
                #[cfg(not(target_endian = "little"))]
                {
                    for val in &mut vector {
                        *val = cursor.read_f64::<LittleEndian>()?;
                    }
                }
                let meta_len = cursor.read_u32::<LittleEndian>()?;
                let mut metadata = HashMap::with_capacity(meta_len as usize);
                for _ in 0..meta_len {
                    let k_len = cursor.read_u32::<LittleEndian>()?;
                    let mut k_buf = vec![0u8; k_len as usize];
                    cursor.read_exact(&mut k_buf)?;
                    let key = String::from_utf8(k_buf)
                        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

                    let v_len = cursor.read_u32::<LittleEndian>()?;
                    let mut v_buf = vec![0u8; v_len as usize];
                    cursor.read_exact(&mut v_buf)?;
                    let val = String::from_utf8(v_buf)
                        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                    metadata.insert(key, val);
                }
                Ok(WalEntry::Insert64 {
                    id,
                    vector,
                    metadata,
                    logical_clock,
                })
            }
            3 => {
                let id = cursor.read_u32::<LittleEndian>()?;
                let logical_clock = cursor.read_u64::<LittleEndian>()?;
                let vec_len = cursor.read_u32::<LittleEndian>()? as usize;
                let vec_len = Self::bounded_len(vec_len, 8, cursor.get_ref().len())?;
                let mut vector = vec![0.0f64; vec_len];
                #[cfg(target_endian = "little")]
                {
                    let bytes = unsafe {
                        std::slice::from_raw_parts_mut(
                            vector.as_mut_ptr().cast::<u8>(),
                            vec_len * 8,
                        )
                    };
                    cursor.read_exact(bytes)?;
                }
                #[cfg(not(target_endian = "little"))]
                {
                    for val in &mut vector {
                        *val = cursor.read_f64::<LittleEndian>()?;
                    }
                }
                let meta_len = cursor.read_u32::<LittleEndian>()?;
                let mut metadata = HashMap::with_capacity(meta_len as usize);
                for _ in 0..meta_len {
                    let k_len = cursor.read_u32::<LittleEndian>()?;
                    let mut k_buf = vec![0u8; k_len as usize];
                    cursor.read_exact(&mut k_buf)?;
                    let key = String::from_utf8(k_buf)
                        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

                    let v_len = cursor.read_u32::<LittleEndian>()?;
                    let mut v_buf = vec![0u8; v_len as usize];
                    cursor.read_exact(&mut v_buf)?;
                    let val = String::from_utf8(v_buf)
                        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                    metadata.insert(key, val);
                }
                Ok(WalEntry::Insert {
                    id,
                    vector,
                    metadata,
                    logical_clock,
                })
            }
            2 => {
                let id = cursor.read_u32::<LittleEndian>()?;
                let vec_len = cursor.read_u32::<LittleEndian>()? as usize;
                let vec_len = Self::bounded_len(vec_len, 8, cursor.get_ref().len())?;
                let mut vector = vec![0.0f64; vec_len];
                #[cfg(target_endian = "little")]
                {
                    let bytes = unsafe {
                        std::slice::from_raw_parts_mut(
                            vector.as_mut_ptr().cast::<u8>(),
                            vec_len * 8,
                        )
                    };
                    cursor.read_exact(bytes)?;
                }
                #[cfg(not(target_endian = "little"))]
                {
                    for val in &mut vector {
                        *val = cursor.read_f64::<LittleEndian>()?;
                    }
                }
                let meta_len = cursor.read_u32::<LittleEndian>()?;
                let mut metadata = HashMap::with_capacity(meta_len as usize);
                for _ in 0..meta_len {
                    let k_len = cursor.read_u32::<LittleEndian>()?;
                    let mut k_buf = vec![0u8; k_len as usize];
                    cursor.read_exact(&mut k_buf)?;
                    let key = String::from_utf8(k_buf)
                        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

                    let v_len = cursor.read_u32::<LittleEndian>()?;
                    let mut v_buf = vec![0u8; v_len as usize];
                    cursor.read_exact(&mut v_buf)?;
                    let val = String::from_utf8(v_buf)
                        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                    metadata.insert(key, val);
                }
                // Legacy V2 inside V3 container: default clock 0
                Ok(WalEntry::Insert {
                    id,
                    vector,
                    metadata,
                    logical_clock: 0,
                })
            }
            5 => {
                let id = cursor.read_u64::<LittleEndian>()?;
                let logical_clock = cursor.read_u64::<LittleEndian>()?;
                Ok(WalEntry::Delete { id, logical_clock })
            }
            6 => {
                let id = cursor.read_u64::<LittleEndian>()?;
                let logical_clock = cursor.read_u64::<LittleEndian>()?;
                let meta_len = cursor.read_u32::<LittleEndian>()?;
                let mut metadata = HashMap::with_capacity(meta_len as usize);
                for _ in 0..meta_len {
                    let k_len = cursor.read_u32::<LittleEndian>()?;
                    let mut k_buf = vec![0u8; k_len as usize];
                    cursor.read_exact(&mut k_buf)?;
                    let key = String::from_utf8(k_buf)
                        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

                    let v_len = cursor.read_u32::<LittleEndian>()?;
                    let mut v_buf = vec![0u8; v_len as usize];
                    cursor.read_exact(&mut v_buf)?;
                    let val = String::from_utf8(v_buf)
                        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                    metadata.insert(key, val);
                }
                Ok(WalEntry::UpdatePayload {
                    id,
                    metadata,
                    logical_clock,
                })
            }
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Unknown OpCode in Payload",
            )),
        }
    }

    fn parse_legacy_entry(opcode: u8, reader: &mut &[u8]) -> io::Result<(WalEntry, usize)> {
        // Returns Entry and bytes read (excluding opcode)
        let mut bytes_read = 0;
        match opcode {
            1 => {
                let id = reader.read_u32::<LittleEndian>()?;
                bytes_read += 4;
                let len = reader.read_u32::<LittleEndian>()?;
                bytes_read += 4;
                Self::bounded_len(len as usize, 8, reader.len())?;
                let mut vector = Vec::with_capacity(len as usize);
                for _ in 0..len {
                    vector.push(reader.read_f64::<LittleEndian>()?);
                    bytes_read += 8;
                }
                Ok((
                    WalEntry::Insert {
                        id,
                        vector,
                        metadata: HashMap::new(),
                        logical_clock: 0,
                    },
                    bytes_read,
                ))
            }
            2 => {
                // Standard V2
                let id = reader.read_u32::<LittleEndian>()?;
                bytes_read += 4;

                let vec_len = reader.read_u32::<LittleEndian>()?;
                bytes_read += 4;
                Self::bounded_len(vec_len as usize, 8, reader.len())?;
                let mut vector = Vec::with_capacity(vec_len as usize);
                for _ in 0..vec_len {
                    vector.push(reader.read_f64::<LittleEndian>()?);
                    bytes_read += 8;
                }

                let meta_len = reader.read_u32::<LittleEndian>()?;
                bytes_read += 4;
                Self::bounded_len(meta_len as usize, 8, reader.len())?;
                let mut metadata = HashMap::with_capacity(meta_len as usize);
                for _ in 0..meta_len {
                    let k_len = reader.read_u32::<LittleEndian>()?;
                    bytes_read += 4;
                    Self::bounded_len(k_len as usize, 1, reader.len())?;
                    let mut k_buf = vec![0u8; k_len as usize];
                    reader.read_exact(&mut k_buf)?;
                    bytes_read += k_len as usize;
                    let key = String::from_utf8(k_buf)
                        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

                    let v_len = reader.read_u32::<LittleEndian>()?;
                    bytes_read += 4;
                    Self::bounded_len(v_len as usize, 1, reader.len())?;
                    let mut v_buf = vec![0u8; v_len as usize];
                    reader.read_exact(&mut v_buf)?;
                    bytes_read += v_len as usize;
                    let val = String::from_utf8(v_buf)
                        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                    metadata.insert(key, val);
                }
                Ok((
                    WalEntry::Insert {
                        id,
                        vector,
                        metadata,
                        logical_clock: 0,
                    },
                    bytes_read,
                ))
            }
            5 => {
                let id = reader.read_u64::<LittleEndian>()?;
                bytes_read += 8;
                let logical_clock = reader.read_u64::<LittleEndian>()?;
                bytes_read += 8;
                Ok((WalEntry::Delete { id, logical_clock }, bytes_read))
            }
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Unknown Legacy OpCode",
            )),
        }
    }

    /// Counts the valid records of a segment without modifying it.
    pub fn pending_entries_at_path(path: &Path) -> u64 {
        Self::scan(path, |_| ()).map_or(0, |(r, _)| r.records)
    }
}

#[cfg(test)]
mod group_commit_tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[test]
    fn concurrent_strict_writers_share_group_fsync() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("wal.log");
        let wal = Arc::new(Mutex::new(Wal::new(&path, WalSyncMode::Strict).unwrap()));
        let threads: Vec<_> = (0..8u32)
            .map(|t| {
                let wal = Arc::clone(&wal);
                std::thread::spawn(move || {
                    for i in 0..25u32 {
                        let ticket = {
                            let mut w = wal.lock().unwrap();
                            w.append_with_ticket(
                                t * 100 + i,
                                &[1.0, 2.0],
                                &HashMap::new(),
                                1,
                                false,
                            )
                            .unwrap()
                        };
                        // Strict mode always yields a ticket; wait outside the lock.
                        ticket.expect("strict ticket").wait().unwrap();
                    }
                })
            })
            .collect();
        for t in threads {
            t.join().unwrap();
        }
        let group = Arc::clone(&wal.lock().unwrap().group);
        assert!(!group.pending(), "all records must be synced");
        drop(wal);
        let mut n = 0;
        Wal::replay(&path, |_| n += 1).unwrap();
        assert_eq!(n, 200);
    }

    /// Acknowledged records are in the OS in every mode, even if the process dies without
    /// running destructors.
    #[test]
    fn acknowledged_records_never_wait_in_user_space() {
        for mode in [WalSyncMode::Async, WalSyncMode::Batch, WalSyncMode::Strict] {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("wal.log");
            let mut w = Wal::new(&path, mode).unwrap();
            w.append(1, &[0.5; 4], &HashMap::new(), 1).unwrap();
            w.append_delete(1, 2).unwrap();
            std::mem::forget(w);
            assert_eq!(Wal::pending_entries_at_path(&path), 2, "{mode:?}");
        }
    }

    #[test]
    fn segments_are_numbered_strictly_increasing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("wal.log");
        let mut w = Wal::new(&path, WalSyncMode::Async).unwrap();
        w.set_min_segment(u64::from(u32::MAX) * 1000);
        for i in 0..20u32 {
            w.append(i, &[0.0], &HashMap::new(), 1).unwrap();
            w.rotate().unwrap();
        }
        let segs = Wal::frozen_segments(&path);
        assert_eq!(segs.len(), 20, "no segment overwrote another");
        assert!(segs[0].0 > u64::from(u32::MAX) * 1000);
        let mut ids = Vec::new();
        for (_, p) in &segs {
            Wal::replay(p, |e| {
                if let WalEntry::Insert { id, .. } = e {
                    ids.push(id);
                }
            })
            .unwrap();
        }
        assert_eq!(ids, (0..20).collect::<Vec<_>>());
    }

    #[test]
    fn async_mode_only_tickets_when_durable_requested() {
        let dir = tempfile::tempdir().unwrap();
        let mut w = Wal::new(&dir.path().join("w.log"), WalSyncMode::Async).unwrap();
        assert!(w
            .append_with_ticket(1, &[0.5], &HashMap::new(), 1, false)
            .unwrap()
            .is_none());
        let t = w
            .append_with_ticket(2, &[0.5], &HashMap::new(), 2, true)
            .unwrap()
            .expect("durable ticket");
        t.wait().unwrap();
    }
}
