//! Lock-free, thread-safe string key interner for [`MetadataIndex::forward`].
//!
//! Replaces per-document `HashMap<String, String>` key allocations with compact `u32`
//! key IDs backed by a collection-wide dictionary (`DashMap<Arc<str>, u32>` +
//! `boxcar::Vec<Arc<str>>` for O(1) lock-free ID-to-key resolution).

use dashmap::DashMap;
use parking_lot::Mutex;
use smallvec::SmallVec;
use std::sync::Arc;

/// Compact per-document forward metadata entry: `(interned_key_id, value)`.
/// Up to 8 fields live inline without a separate heap allocation.
pub type InternedMetaEntry = SmallVec<[(u32, String); 8]>;

/// Thread-safe bidirectional key interner (`&str <-> u32`).
#[derive(Debug, Default)]
pub struct KeyInterner {
    to_id: DashMap<Arc<str>, u32>,
    to_key: boxcar::Vec<Arc<str>>,
    insert_lock: Mutex<()>,
}

impl KeyInterner {
    /// Creates an empty [`KeyInterner`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Interns `key` and returns its stable `u32` ID.
    ///
    /// Fast path is lock-free (`DashMap::get` without allocating an `Arc<str>`).
    /// Cold path (brand-new key) serializes under `insert_lock` so `to_id` and
    /// `to_key` never assign duplicate IDs for the same key.
    #[inline]
    pub fn intern(&self, key: &str) -> u32 {
        if let Some(id) = self.to_id.get(key) {
            return *id;
        }
        let _guard = self.insert_lock.lock();
        if let Some(id) = self.to_id.get(key) {
            return *id;
        }
        let arc: Arc<str> = Arc::from(key);
        let id = self.to_key.push(Arc::clone(&arc)) as u32;
        self.to_id.insert(arc, id);
        id
    }

    /// Returns the `u32` ID of `key` if it has already been interned, without allocating.
    #[inline]
    #[must_use]
    pub fn get_id(&self, key: &str) -> Option<u32> {
        self.to_id.get(key).map(|r| *r)
    }

    /// Resolves an interned `id` back to its key string slice in O(1) without locking.
    #[inline]
    #[must_use]
    pub fn resolve(&self, id: u32) -> Option<&str> {
        self.to_key.get(id as usize).map(|s| &**s)
    }

    /// Number of distinct interned keys.
    #[inline]
    #[must_use]
    pub fn len(&self) -> usize {
        self.to_key.count()
    }

    /// Returns `true` if no keys have been interned yet.
    #[inline]
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.to_key.count() == 0
    }

    /// Approximate heap memory used by the interner dictionary in bytes.
    #[must_use]
    pub fn memory_bytes(&self) -> usize {
        let mut bytes = std::mem::size_of::<Self>();
        for (_, s) in &self.to_key {
            // Arc inner allocation (~16B counters + string bytes) + DashMap entry estimate
            bytes += 16 + s.len() + 32;
        }
        bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc as StdArc;

    #[test]
    fn intern_and_resolve_roundtrip() {
        let interner = KeyInterner::new();
        let a1 = interner.intern("tenant_id");
        let b1 = interner.intern("category");
        let a2 = interner.intern("tenant_id");

        assert_eq!(a1, a2);
        assert_ne!(a1, b1);
        assert_eq!(interner.len(), 2);
        assert_eq!(interner.resolve(a1), Some("tenant_id"));
        assert_eq!(interner.resolve(b1), Some("category"));
        assert_eq!(interner.get_id("category"), Some(b1));
        assert_eq!(interner.get_id("missing"), None);
        assert_eq!(interner.resolve(999), None);
    }

    #[test]
    fn concurrent_interning_assigns_unique_consistent_ids() {
        let interner = StdArc::new(KeyInterner::new());
        let mut handles = Vec::new();
        for _ in 0..8 {
            let int = StdArc::clone(&interner);
            handles.push(std::thread::spawn(move || {
                let mut ids = Vec::new();
                for k in 0..50 {
                    ids.push(int.intern(&format!("field_{k}")));
                }
                ids
            }));
        }
        let first = handles.remove(0).join().unwrap();
        for h in handles {
            assert_eq!(h.join().unwrap(), first);
        }
        assert_eq!(interner.len(), 50);
    }
}
