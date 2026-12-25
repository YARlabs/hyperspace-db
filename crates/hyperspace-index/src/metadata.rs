//! Metadata of points: the forward map, inverted indexes and filters.

use crate::interner::{InternedMetaEntry, KeyInterner};
use crate::{HnswIndex, NodeId};
use dashmap::DashMap;
use hyperspace_core::{FilterExpr, Metric};
use parking_lot::RwLock;
use roaring::RoaringBitmap;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;

/// Metadata key prefix for typed values (`{"v": ...}` JSON payloads).
pub(crate) const TYPED_META_PREFIX: &str = "__hs_typed__";

/// Maps an `f64` onto a `u64` whose unsigned ordering equals the numeric ordering
/// (sign bit flipped for non-negatives, all bits inverted for negatives; `-0.0 == 0.0`).
#[inline]
#[must_use]
pub fn ordered_f64_key(v: f64) -> u64 {
    let v = if v == 0.0 { 0.0 } else { v };
    let bits = v.to_bits();
    if bits >> 63 == 1 {
        !bits
    } else {
        bits | (1u64 << 63)
    }
}

#[derive(Debug)]
pub struct MetadataIndex {
    pub inverted: DashMap<String, RoaringBitmap>,
    pub prefix_index: DashMap<String, crossbeam_skiplist::SkipSet<String>>,
    /// Numeric range index: field -> (order-preserving `f64` key -> ids).
    /// Keys come from [`ordered_f64_key`]; rebuilt from `forward` on snapshot load.
    pub numeric: DashMap<String, crossbeam_skiplist::SkipMap<u64, RwLock<RoaringBitmap>>>,
    pub deleted: RwLock<RoaringBitmap>,
    pub has_deletions: AtomicBool,
    pub key_interner: Arc<KeyInterner>,
    pub forward: DashMap<u32, InternedMetaEntry>,
    pub token_df: DashMap<String, u32>,
    pub doc_token_len: boxcar::Vec<AtomicU32>,
    pub term_doc_freq: DashMap<String, Vec<(u32, u16)>>,
    pub total_token_len: AtomicU64,
    pub has_lexical_index: AtomicBool,
}

impl MetadataIndex {
    /// Interns keys from `meta` and stores a compact `(u32, String)` list under `id`.
    pub fn insert_forward(&self, id: u32, meta: std::collections::HashMap<String, String>) {
        let mut entry = InternedMetaEntry::with_capacity(meta.len());
        for (k, v) in meta {
            let kid = self.key_interner.intern(&k);
            entry.push((kid, v));
        }
        self.forward.insert(id, entry);
    }

    /// Reconstructs a `HashMap<String, String>` for `id` by resolving interned key IDs.
    #[must_use]
    pub fn get_forward_hashmap(
        &self,
        id: u32,
    ) -> Option<std::collections::HashMap<String, String>> {
        self.forward.get(&id).map(|entry| {
            let mut map = std::collections::HashMap::with_capacity(entry.len());
            for (kid, val) in entry.iter() {
                if let Some(key) = self.key_interner.resolve(*kid) {
                    map.insert(key.to_string(), val.clone());
                }
            }
            map
        })
    }

    /// Approximate heap memory used by `forward` + `key_interner` in bytes.
    #[must_use]
    pub fn forward_memory_bytes(&self) -> usize {
        let mut bytes = self.key_interner.memory_bytes();
        for item in &self.forward {
            let entry = item.value();
            bytes += std::mem::size_of::<u32>() + std::mem::size_of::<InternedMetaEntry>();
            if entry.spilled() {
                bytes += entry.capacity() * std::mem::size_of::<(u32, String)>();
            }
            for (_, v) in entry {
                bytes += v.capacity();
            }
        }
        bytes
    }
}

impl Default for MetadataIndex {
    fn default() -> Self {
        Self {
            inverted: DashMap::new(),
            prefix_index: DashMap::new(),
            numeric: DashMap::new(),
            deleted: RwLock::new(RoaringBitmap::new()),
            has_deletions: AtomicBool::new(false),
            key_interner: Arc::new(KeyInterner::new()),
            forward: DashMap::new(),
            token_df: DashMap::new(),
            doc_token_len: boxcar::Vec::new(),
            term_doc_freq: DashMap::new(),
            total_token_len: AtomicU64::new(0),
            has_lexical_index: AtomicBool::new(false),
        }
    }
}

impl<M: Metric> HnswIndex<M> {
    /// Extracts the numeric range-index entry for a metadata `(key, value)` pair.
    /// Plain values are parsed as `f64`; typed values (`__hs_typed__<key>` = `{"v": ...}`)
    /// are indexed under `<key>`. Parsing happens once at write time, never at query time.
    pub(crate) fn numeric_entry<'a>(key: &'a str, val: &str) -> Option<(&'a str, f64)> {
        let (field, num) = if let Some(field) = key.strip_prefix(TYPED_META_PREFIX) {
            let parsed = serde_json::from_str::<serde_json::Value>(val).ok()?;
            (field, parsed.get("v")?.as_f64()?)
        } else {
            (key, val.trim().parse::<f64>().ok()?)
        };
        num.is_finite().then_some((field, num))
    }

    pub(crate) fn numeric_insert(&self, field: &str, num: f64, id: NodeId) {
        let key = ordered_f64_key(num);
        let tree = self.metadata.numeric.entry(field.to_string()).or_default();
        tree.get_or_insert_with(key, || RwLock::new(RoaringBitmap::new()))
            .value()
            .write()
            .insert(id);
    }

    pub(crate) fn numeric_remove(&self, field: &str, num: f64, id: NodeId) {
        if let Some(tree) = self.metadata.numeric.get(field) {
            if let Some(entry) = tree.get(&ordered_f64_key(num)) {
                entry.value().write().remove(id);
            }
        }
    }

    /// Rebuilds the numeric range index from the forward metadata store.
    pub(crate) fn rebuild_numeric_index(&self) {
        self.metadata.numeric.clear();
        for item in &self.metadata.forward {
            let id = *item.key();
            for (kid, v) in item.value() {
                if let Some(k) = self.metadata.key_interner.resolve(*kid) {
                    if let Some((field, num)) = Self::numeric_entry(k, v) {
                        self.numeric_insert(field, num, id);
                    }
                }
            }
        }
    }

    #[inline]
    pub fn has_nonempty_metadata(&self) -> bool {
        self.has_nonempty_metadata.load(Ordering::Relaxed)
    }

    pub(crate) fn build_allowed_bitmap(
        &self,
        filter: &std::collections::HashMap<String, String>,
        complex_filters: &[FilterExpr],
    ) -> Option<RoaringBitmap> {
        fn apply_mask(bitmap: &mut Option<RoaringBitmap>, mask: &RoaringBitmap) {
            if let Some(ref mut bm) = bitmap {
                *bm &= mask;
            } else {
                *bitmap = Some(mask.clone());
            }
        }

        // PERF: Only clone the deleted bitmap when geometric filters are present.
        // Geometric filters do an O(self.dimension) scan and hold no lock during it (snapshot approach).
        // For plain metadata/range filters we keep the read guard alive (cheap shared ptr).
        // Cloning on every unfiltered search was a regression from the previous fix.
        let has_geometric = complex_filters.iter().any(|f| {
            matches!(
                f,
                FilterExpr::InBall { .. }
                    | FilterExpr::InBox { .. }
                    | FilterExpr::InCone { .. }
                    | FilterExpr::And(_)
                    | FilterExpr::Or(_)
                    | FilterExpr::Not(_)
            )
        });
        // If geometric: snapshot + release lock immediately to unblock concurrent deletes.
        // If not: hold the read guard for the duration (zero-copy, just an atomic ref-count).
        let (deleted_owned, deleted_guard) = if has_geometric {
            (Some(self.metadata.deleted.read().clone()), None)
        } else {
            (None, Some(self.metadata.deleted.read()))
        };
        let deleted = if let Some(ref owned) = deleted_owned {
            owned
        } else {
            deleted_guard.as_deref().unwrap()
        };

        let mut bitmap: Option<RoaringBitmap> = None;

        if !filter.is_empty() {
            for (key, val) in filter {
                let tag = format!("{key}:{val}");
                if let Some(tag_bitmap) = self.metadata.inverted.get(&tag) {
                    apply_mask(&mut bitmap, &tag_bitmap);
                } else {
                    return Some(RoaringBitmap::new());
                }
            }
        }

        for expr in complex_filters {
            match expr {
                FilterExpr::Match { key, value } => {
                    let tag = format!("{key}:{value}");
                    if let Some(tag_bitmap) = self.metadata.inverted.get(&tag) {
                        apply_mask(&mut bitmap, &tag_bitmap);
                    } else {
                        return Some(RoaringBitmap::new());
                    }
                }
                FilterExpr::Prefix { key, prefix } => {
                    let mut prefix_union = RoaringBitmap::new();
                    if let Some(set) = self.metadata.prefix_index.get(key) {
                        for val in set.range(prefix.clone()..) {
                            if !val.value().starts_with(prefix) {
                                break;
                            }
                            let tag = format!("{key}:{}", val.value());
                            if let Some(tag_bitmap) = self.metadata.inverted.get(&tag) {
                                prefix_union |= &*tag_bitmap;
                            }
                        }
                    }
                    if prefix_union.is_empty() {
                        return Some(RoaringBitmap::new());
                    }
                    apply_mask(&mut bitmap, &prefix_union);
                }
                FilterExpr::Range { key, gte, lte } => {
                    // Exact f64 range scan over the order-preserving numeric index:
                    // O(log N + |matches|), no per-document parsing at query time.
                    let mut range_union = RoaringBitmap::new();
                    if let Some(tree) = self.metadata.numeric.get(key) {
                        let start = gte.filter(|x| !x.is_nan()).map_or(0, ordered_f64_key);
                        let end = lte
                            .filter(|x| !x.is_nan())
                            .map_or(u64::MAX, ordered_f64_key);
                        if start <= end {
                            for entry in tree.range(start..=end) {
                                range_union |= &*entry.value().read();
                            }
                        }
                    }
                    if range_union.is_empty() {
                        return Some(RoaringBitmap::new());
                    }
                    apply_mask(&mut bitmap, &range_union);
                }
                FilterExpr::InBox {
                    min_bounds,
                    max_bounds,
                } => {
                    self.ensure_spatial_index();
                    let count = self.count_nodes() as u32;
                    let region = hyperspace_core::region::BoxRegion::new(
                        min_bounds.clone(),
                        max_bounds.clone(),
                    );
                    let candidate_bm = self.spatial_index.query_candidates_box(
                        min_bounds,
                        max_bounds,
                        bitmap.as_ref(),
                        deleted,
                        count,
                    );
                    let mut box_match = RoaringBitmap::new();
                    let mut scratch = Vec::with_capacity(self.dimension);
                    for i in candidate_bm {
                        if self.with_vector_coords(i, &mut scratch, |coords| {
                            region.contains_coords(coords)
                        }) {
                            box_match.insert(i);
                        }
                    }
                    if box_match.is_empty() {
                        return Some(RoaringBitmap::new());
                    }
                    apply_mask(&mut bitmap, &box_match);
                }
                FilterExpr::InCone {
                    axes,
                    apertures,
                    cen,
                } => {
                    let count = self.count_nodes() as u32;
                    let region = hyperspace_core::region::ConeRegion::new(
                        axes.clone(),
                        apertures.clone(),
                        *cen,
                    );
                    let mut cone_match = RoaringBitmap::new();
                    let mut scratch = Vec::with_capacity(self.dimension);
                    if let Some(ref bm) = bitmap {
                        for i in bm {
                            if !deleted.contains(i)
                                && self.with_vector_coords(i, &mut scratch, |coords| {
                                    region.contains_coords(coords)
                                })
                            {
                                cone_match.insert(i);
                            }
                        }
                    } else {
                        for i in 0..count {
                            if !deleted.contains(i)
                                && self.with_vector_coords(i, &mut scratch, |coords| {
                                    region.contains_coords(coords)
                                })
                            {
                                cone_match.insert(i);
                            }
                        }
                    }
                    if cone_match.is_empty() {
                        return Some(RoaringBitmap::new());
                    }
                    apply_mask(&mut bitmap, &cone_match);
                }
                FilterExpr::InBall { center, radius } => {
                    self.ensure_spatial_index();
                    let count = self.count_nodes() as u32;
                    let region = hyperspace_core::region::BallRegion::new(center.clone(), *radius);
                    let candidate_bm = self.spatial_index.query_candidates_ball(
                        center,
                        *radius,
                        bitmap.as_ref(),
                        deleted,
                        count,
                    );
                    let mut ball_match = RoaringBitmap::new();
                    let mut scratch = Vec::with_capacity(self.dimension);
                    for i in candidate_bm {
                        if self.with_vector_coords(i, &mut scratch, |coords| {
                            region.contains_coords(coords)
                        }) {
                            ball_match.insert(i);
                        }
                    }
                    if ball_match.is_empty() {
                        return Some(RoaringBitmap::new());
                    }
                    apply_mask(&mut bitmap, &ball_match);
                }
                FilterExpr::And(conditions) => {
                    // Evaluate each sub-condition independently and AND (intersect) the bitmaps.
                    let empty_exact = std::collections::HashMap::new();
                    for cond in conditions {
                        if let Some(sub_bm) =
                            self.build_allowed_bitmap(&empty_exact, std::slice::from_ref(cond))
                        {
                            apply_mask(&mut bitmap, &sub_bm);
                        } else {
                            return Some(RoaringBitmap::new());
                        }
                    }
                }
                FilterExpr::Or(conditions) => {
                    // Evaluate each sub-condition independently and OR (union) the bitmaps.
                    let empty_exact = std::collections::HashMap::new();
                    let mut union = RoaringBitmap::new();
                    for cond in conditions {
                        if let Some(sub_bm) =
                            self.build_allowed_bitmap(&empty_exact, std::slice::from_ref(cond))
                        {
                            union |= sub_bm;
                        }
                    }
                    if union.is_empty() {
                        return Some(RoaringBitmap::new());
                    }
                    apply_mask(&mut bitmap, &union);
                }
                FilterExpr::Not(cond) => {
                    // NOT = all active nodes MINUS nodes matching the inner condition.
                    let count = self.count_nodes() as u32;
                    let mut all_active = RoaringBitmap::new();
                    all_active.insert_range(0..count);
                    all_active -= deleted;
                    let empty_exact = std::collections::HashMap::new();
                    let excluded = self
                        .build_allowed_bitmap(&empty_exact, std::slice::from_ref(cond))
                        .unwrap_or_default();
                    let not_bm = all_active - excluded;
                    if not_bm.is_empty() {
                        return Some(RoaringBitmap::new());
                    }
                    apply_mask(&mut bitmap, &not_bm);
                }
            }
        }

        match bitmap {
            Some(mut bm) => {
                bm -= deleted;
                Some(bm)
            }
            None => None,
        }
    }

    /// Drops the forward entry of `id` and every inverted / numeric posting made from it.
    pub(crate) fn remove_metadata_entries(&self, id: NodeId) {
        if let Some((_, old_meta)) = self.metadata.forward.remove(&id) {
            for (kid, v) in old_meta {
                if let Some(k) = self.metadata.key_interner.resolve(kid) {
                    if let Some((field, num)) = Self::numeric_entry(k, &v) {
                        self.numeric_remove(field, num, id);
                    }
                    let tag = format!("{k}:{v}");
                    if let Some(mut bm) = self.metadata.inverted.get_mut(&tag) {
                        bm.remove(id);
                    }
                }
            }
        }
    }

    /// Indexes metadata for a node (inverted tags, numeric ranges, lexical stats, forward store).
    pub fn index_metadata(&self, id: NodeId, meta: std::collections::HashMap<String, String>) {
        if !meta.is_empty() {
            self.has_nonempty_metadata.store(true, Ordering::Relaxed);
        }
        // An upsert replaces the metadata: postings of the previous version would keep
        // matching filters the new version does not satisfy.
        self.remove_metadata_entries(id);

        // 1. Index Metadata
        for (key, val) in &meta {
            // A. Inverted Index (Text)
            let tag = format!("{key}:{val}");
            self.metadata.inverted.entry(tag).or_default().insert(id);

            self.metadata
                .prefix_index
                .entry(key.clone())
                .or_default()
                .insert(val.clone());

            // B. Numeric range index (order-preserving f64 keys)
            if let Some((field, num)) = Self::numeric_entry(key, val) {
                self.numeric_insert(field, num, id);
            }
        }

        // Store full metadata for lookup (Data Explorer)
        if self.metadata.has_lexical_index.load(Ordering::Relaxed) {
            self.upsert_doc_lexical_stats(id, &meta);
        }
        self.metadata.insert_forward(id, meta);
    }

    pub fn metadata_by_id(&self, id: NodeId) -> std::collections::HashMap<String, String> {
        self.metadata.get_forward_hashmap(id).unwrap_or_default()
    }

    /// Merge a metadata patch into an existing node without modifying the vector or graph.
    /// Returns `Err` if `id` does not exist.
    pub fn update_payload_metadata(
        &self,
        id: NodeId,
        patch: &std::collections::HashMap<String, String>,
    ) -> Result<(), String> {
        if !patch.is_empty() {
            self.has_nonempty_metadata.store(true, Ordering::Relaxed);
        }
        if let Some(mut entry) = self.metadata.forward.get_mut(&id) {
            for (key, new_val) in patch {
                let kid = self.metadata.key_interner.intern(key);
                // If key existed with a different value, clean up old inverted/numeric entries
                if let Some((_, old_val)) = entry.iter().find(|(k, _)| *k == kid) {
                    if old_val != new_val {
                        let old_tag = format!("{key}:{old_val}");
                        if let Some(mut bm) = self.metadata.inverted.get_mut(&old_tag) {
                            bm.remove(id);
                        }
                        if let Some((field, old_num)) = Self::numeric_entry(key, old_val) {
                            self.numeric_remove(field, old_num, id);
                        }
                    }
                }

                // Index new value in inverted index
                let tag = format!("{key}:{new_val}");
                self.metadata.inverted.entry(tag).or_default().insert(id);

                self.metadata
                    .prefix_index
                    .entry(key.clone())
                    .or_default()
                    .insert(new_val.clone());

                // Index new value in numeric index if parseable
                if let Some((field, num)) = Self::numeric_entry(key, new_val) {
                    self.numeric_insert(field, num, id);
                }

                if let Some((_, slot)) = entry.iter_mut().find(|(k, _)| *k == kid) {
                    slot.clone_from(new_val);
                } else {
                    entry.push((kid, new_val.clone()));
                }
            }

            let need_lexical = self.metadata.has_lexical_index.load(Ordering::Relaxed);
            drop(entry);

            if need_lexical {
                if let Some(updated_meta) = self.metadata.get_forward_hashmap(id) {
                    self.upsert_doc_lexical_stats(id, &updated_meta);
                }
            }
            Ok(())
        } else {
            Err(format!("Node {id} not found"))
        }
    }
}
