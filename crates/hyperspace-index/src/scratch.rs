//! Heap entries and reusable per-thread buffers of a search.

use crate::NodeId;
use std::cell::RefCell;
use std::cmp::Ordering as CmpOrdering;
use std::collections::BinaryHeap;

#[inline(always)]
pub(crate) fn prefetch_l1<T>(ptr: *const T) {
    #[cfg(target_arch = "x86_64")]
    unsafe {
        core::arch::x86_64::_mm_prefetch(ptr.cast::<i8>(), core::arch::x86_64::_MM_HINT_T0);
    }
    #[cfg(target_arch = "aarch64")]
    unsafe {
        core::arch::asm!("prfm pldl1keep, [{0}]", in(reg) ptr, options(nostack, readonly));
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        let _ = ptr;
    }
}

/// Prefetches the leading cache lines of a stored vector (up to 256 bytes / 4 lines).
/// A 768-D `f32` vector spans 48 lines; touching the first few lets the hardware
/// streamer pick up the rest, instead of stalling on the first line only.
#[inline(always)]
pub(crate) fn prefetch_bytes(bytes: &[u8]) {
    const LINE: usize = 64;
    const MAX_LINES: usize = 4;
    let ptr = bytes.as_ptr();
    let lines = bytes.len().div_ceil(LINE).clamp(1, MAX_LINES);
    for i in 0..lines {
        prefetch_l1(ptr.wrapping_add(i * LINE));
    }
}

#[derive(Default)]
pub(crate) struct VisitedScratch {
    pub(crate) epochs: Vec<u16>,
    pub(crate) epoch: u16,
    pub(crate) candidates_l0: BinaryHeap<Candidate>,
    pub(crate) results_l0: BinaryHeap<std::cmp::Reverse<Candidate>>,
    pub(crate) candidates_layer: BinaryHeap<Candidate>,
    pub(crate) results_layer: BinaryHeap<std::cmp::Reverse<Candidate>>,
    pub(crate) query_f32: Vec<f32>,
}

impl VisitedScratch {
    #[inline]
    pub(crate) fn prepare(&mut self, len: usize) {
        if self.epochs.len() < len {
            self.epochs.resize(len, 0);
        }
        self.epoch = self.epoch.wrapping_add(1);
        if self.epoch == 0 {
            self.epochs.fill(0);
            self.epoch = 1;
        }
    }

    #[inline(always)]
    pub(crate) fn mark_visited(&mut self, id: u32) -> bool {
        let idx = id as usize;
        if idx < self.epochs.len() {
            let slot = &mut self.epochs[idx];
            if *slot == self.epoch {
                false
            } else {
                *slot = self.epoch;
                true
            }
        } else {
            false
        }
    }
}

#[derive(Default)]
pub(crate) struct SelectScratch {
    pub(crate) result_coords: Vec<f32>,
    pub(crate) result_alphas: Vec<f64>,
    pub(crate) pruned: Vec<NodeId>,
}

thread_local! {
    pub(crate) static VISITED_SCRATCH: RefCell<VisitedScratch> = RefCell::new(VisitedScratch::default());
    pub(crate) static QUERY_F32_SCRATCH: RefCell<Vec<f32>> = const { RefCell::new(Vec::new()) };
    pub(crate) static QUERY_F64_SCRATCH: RefCell<Vec<f64>> = const { RefCell::new(Vec::new()) };
    pub(crate) static SELECT_SCRATCH: RefCell<SelectScratch> = RefCell::new(SelectScratch::default());
    pub(crate) static BYTES_SCRATCH: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Maps an `f32` onto a `u32` whose unsigned ordering equals the numeric ordering
/// (works for negative distances such as `1 - dot` on unnormalized vectors).
#[inline(always)]
pub(crate) fn ordered_f32_key(d: f32) -> u32 {
    let bits = d.to_bits();
    if bits & 0x8000_0000 == 0 {
        bits | 0x8000_0000
    } else {
        !bits
    }
}

/// 8-byte packed nearest-neighbor candidate `{ id: u32, distance: f32 }`.
///
/// Heap comparisons use a single `u64` compare of `(ordered_f32_key(distance) << 32) | id`,
/// which is correct for negative distances as well. Distances may be stored with a
/// `bias` subtracted (see [`HnswIndex::dist_bias`]): hyperbolic metrics produce
/// `cosh(d) ≈ 1 + d²/2`, and storing `cosh(d) - 1` keeps full `f32` relative precision
/// for close neighbors instead of collapsing them onto `1.0f32`.
#[repr(C, align(8))]
#[derive(Debug, Copy, Clone, PartialEq)]
pub(crate) struct Candidate {
    pub(crate) id: NodeId,
    pub(crate) distance: f32,
}

impl Candidate {
    #[inline(always)]
    pub(crate) fn biased(id: NodeId, distance: f64, bias: f64) -> Self {
        let d32 = (distance - bias) as f32;
        Self {
            id,
            distance: if d32.is_nan() { f32::MAX } else { d32 },
        }
    }

    #[cfg(test)]
    #[inline(always)]
    pub(crate) fn new(id: NodeId, distance: f64) -> Self {
        Self::biased(id, distance, 0.0)
    }

    #[inline(always)]
    pub(crate) fn id(self) -> NodeId {
        self.id
    }

    /// Returns the distance with `bias` added back.
    #[inline(always)]
    pub(crate) fn unbiased(self, bias: f64) -> f64 {
        f64::from(self.distance) + bias
    }

    #[inline(always)]
    pub(crate) fn as_u64(self) -> u64 {
        (u64::from(ordered_f32_key(self.distance)) << 32) | u64::from(self.id)
    }
}

impl Eq for Candidate {}

impl Ord for Candidate {
    #[inline(always)]
    fn cmp(&self, other: &Self) -> CmpOrdering {
        other.as_u64().cmp(&self.as_u64())
    }
}

impl PartialOrd for Candidate {
    #[inline(always)]
    fn partial_cmp(&self, other: &Self) -> Option<CmpOrdering> {
        Some(self.cmp(other))
    }
}

#[repr(C, align(8))]
#[derive(Debug, Copy, Clone, PartialEq)]
pub(crate) struct MaxCandidate {
    pub(crate) id: NodeId,
    pub(crate) distance: f32,
}

impl MaxCandidate {
    #[inline(always)]
    pub(crate) fn biased(id: NodeId, distance: f64, bias: f64) -> Self {
        let d32 = (distance - bias) as f32;
        Self {
            id,
            distance: if d32.is_nan() { f32::MAX } else { d32 },
        }
    }

    #[inline(always)]
    pub(crate) fn id(self) -> NodeId {
        self.id
    }

    #[inline(always)]
    pub(crate) fn unbiased(self, bias: f64) -> f64 {
        f64::from(self.distance) + bias
    }

    #[inline(always)]
    pub(crate) fn as_u64(self) -> u64 {
        (u64::from(ordered_f32_key(self.distance)) << 32) | u64::from(self.id)
    }
}

impl Eq for MaxCandidate {}

impl Ord for MaxCandidate {
    #[inline(always)]
    fn cmp(&self, other: &Self) -> CmpOrdering {
        self.as_u64().cmp(&other.as_u64())
    }
}

impl PartialOrd for MaxCandidate {
    #[inline(always)]
    fn partial_cmp(&self, other: &Self) -> Option<CmpOrdering> {
        Some(self.cmp(other))
    }
}
