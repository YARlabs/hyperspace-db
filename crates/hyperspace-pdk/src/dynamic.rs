//! What makes calls between a server and a separately built plugin sound.
//!
//! Both sides pass Rust types to each other. That needs the same compiler, the same PDK and
//! the same layout of the shared types, which [`build_id`] describes, and one heap for both,
//! because values that one side allocates are freed by the other: [`HostAllocator`].

use std::alloc::{GlobalAlloc, Layout, System};
use std::mem::size_of;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

/// The allocation functions of the server.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap {
    alloc: unsafe extern "C" fn(usize, usize) -> *mut u8,
    dealloc: unsafe extern "C" fn(*mut u8, usize, usize),
}

unsafe extern "C" fn host_alloc(size: usize, align: usize) -> *mut u8 {
    // SAFETY: size and alignment come from a valid `Layout` on the other side.
    unsafe { std::alloc::alloc(Layout::from_size_align_unchecked(size, align)) }
}

unsafe extern "C" fn host_dealloc(ptr: *mut u8, size: usize, align: usize) {
    // SAFETY: as above, and `ptr` came from `host_alloc` or an allocation of the server.
    unsafe { std::alloc::dealloc(ptr, Layout::from_size_align_unchecked(size, align)) }
}

/// Global allocator of a plugin (set by `hs_export_plugin!`).
pub struct HostAllocator {
    heap: OnceLock<Heap>,
    /// Something was allocated before the server connected its heap.
    used: AtomicBool,
}

impl HostAllocator {
    #[must_use]
    #[allow(clippy::new_without_default)]
    pub const fn new() -> Self {
        Self {
            heap: OnceLock::new(),
            used: AtomicBool::new(false),
        }
    }

    /// Returns false if the plugin has allocated already: that memory could not be freed any
    /// more. Libraries that run nothing while they are loaded, the rule in Rust, have not.
    pub fn connect(&self, heap: Heap) -> bool {
        if self.used.load(Ordering::Relaxed) {
            return false;
        }
        let _ = self.heap.set(heap);
        true
    }
}

// SAFETY: forwards to the server's allocator, or to the system's in a program without server
// (tests of the plugin). One value never sees both, see `connect`.
unsafe impl GlobalAlloc for HostAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        match self.heap.get() {
            Some(heap) => unsafe { (heap.alloc)(layout.size(), layout.align()) },
            None => {
                self.used.store(true, Ordering::Relaxed);
                unsafe { System.alloc(layout) }
            }
        }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        match self.heap.get() {
            Some(heap) => unsafe { (heap.dealloc)(ptr, layout.size(), layout.align()) },
            None => unsafe { System.dealloc(ptr, layout) },
        }
    }
}

/// Differs between builds that cannot call each other.
#[must_use]
pub fn build_id() -> String {
    format!(
        "PDK {} (sources {}) with {} [{} {} {} {} {}]",
        crate::PDK_VERSION,
        env!("HS_PDK_SOURCES"),
        env!("HS_PDK_RUSTC"),
        // Features of serde_json and hashing change these.
        size_of::<serde_json::Value>(),
        size_of::<crate::PluginManifest>(),
        size_of::<crate::InsertPoint>(),
        size_of::<crate::SearchContext>(),
        size_of::<hyperspace_core::SearchResult>(),
    )
}

/// Writes at most `capacity` bytes of the build id and returns its full length.
///
/// # Safety
/// `buffer` must be valid for writes of `capacity` bytes.
pub unsafe fn write_build_id(buffer: *mut u8, capacity: usize) -> usize {
    let id = build_id();
    // SAFETY: the shorter of both lengths.
    unsafe { std::ptr::copy_nonoverlapping(id.as_ptr(), buffer, id.len().min(capacity)) };
    id.len()
}

/// Gives a freshly opened plugin the server's heap, then compares the build ids.
///
/// # Safety
/// `library` must have been built with `hs_export_plugin!`.
pub(crate) unsafe fn connect(library: &libloading::Library) -> Result<(), String> {
    type Init = unsafe extern "C" fn(Heap) -> bool;
    type BuildId = unsafe extern "C" fn(*mut u8, usize) -> usize;
    let missing = |e| format!("not built with hs_export_plugin! of this PDK: {e}");
    // SAFETY: the types are those in `hs_export_plugin!`, and only C types cross here.
    unsafe {
        let init: libloading::Symbol<Init> = library.get(b"hs_pdk_init\0").map_err(missing)?;
        let build: libloading::Symbol<BuildId> =
            library.get(b"hs_pdk_build_id\0").map_err(missing)?;
        let heap = Heap {
            alloc: host_alloc,
            dealloc: host_dealloc,
        };
        if !init(heap) {
            return Err("the plugin allocated memory before it was initialized".to_string());
        }
        let mut buffer = [0u8; 512];
        let len = build(buffer.as_mut_ptr(), buffer.len()).min(buffer.len());
        let theirs = String::from_utf8_lossy(&buffer[..len]);
        let ours = build_id();
        if theirs != ours {
            return Err(format!(
                "built for another server. Rebuild it with the same compiler and PDK as this \
                 server.\n  plugin: {theirs}\n  server: {ours}"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plugin_uses_the_heap_it_gets_or_refuses_it() {
        let heap = Heap {
            alloc: host_alloc,
            dealloc: host_dealloc,
        };
        let layout = Layout::new::<[u64; 4]>();

        let connected = HostAllocator::new();
        assert!(connected.connect(heap));
        // SAFETY: the layout is not empty, and each block goes back where it came from.
        unsafe {
            let ours = connected.alloc(layout);
            assert!(!ours.is_null());
            // The server frees what the plugin allocated.
            std::alloc::dealloc(ours, layout);

            let early = HostAllocator::new();
            let block = early.alloc(layout);
            assert!(!early.connect(heap));
            early.dealloc(block, layout);
        }
    }

    #[test]
    fn the_build_id_is_cut_to_the_buffer() {
        let id = build_id();
        assert!(id.contains(crate::PDK_VERSION) && id.contains("rustc"));
        let mut small = [0u8; 4];
        // SAFETY: the buffer has the length that is passed.
        let len = unsafe { write_build_id(small.as_mut_ptr(), small.len()) };
        assert_eq!((len, &small[..]), (id.len(), &id.as_bytes()[..4]));
    }
}
