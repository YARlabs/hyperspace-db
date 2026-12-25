//! Runtime-dispatched SIMD kernels for the HNSW hot path.
//!
//! The portable `as_chunks::<4>()` kernels rely on LLVM auto-vectorisation and are limited to
//! the baseline ISA the binary was compiled for (SSE2 on generic `x86_64` builds). The kernels
//! in this module are compiled with explicit `#[target_feature]` and selected **once at
//! runtime** via CPU feature detection:
//!
//! | Arch      | Preferred        | Fallback chain                    |
//! |-----------|------------------|-----------------------------------|
//! | `x86_64`  | AVX-512F (16xf32)| AVX2 + FMA (8xf32) -> scalar      |
//! | `aarch64` | NEON (4xf32 FMA) | scalar                            |
//! | other     | scalar (4 accumulators)                              |
//!
//! Set `HS_SIMD=scalar|avx2|avx512|neon` to force a backend (useful for A/B benchmarking and
//! for hosts where AVX-512 down-clocking is undesirable). A forced backend that the CPU does
//! not support is ignored.
//!
//! All kernels read vector data as little-endian `f32` straight from a byte slice with
//! unaligned loads, so they can run directly on mmap / RAM storage without any copy.

// Pointers are only dereferenced via unaligned vector loads (`loadu` / `vld1q`).
#![allow(clippy::cast_ptr_alignment)]

mod dot;
mod ex_code;
mod fused;
mod l1;
mod l2;
mod sq8;
mod wide;

pub use dot::*;
pub use ex_code::*;
pub use fused::*;
pub use l1::*;
pub use l2::*;
pub use sq8::*;
pub use wide::*;

use std::sync::atomic::{AtomicU8, Ordering};

/// Instruction-set backend selected for the f32 kernels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimdBackend {
    Scalar,
    Avx2,
    Avx512,
    Neon,
}

impl SimdBackend {
    pub fn name(self) -> &'static str {
        match self {
            Self::Scalar => "scalar",
            Self::Avx2 => "avx2+fma",
            Self::Avx512 => "avx512f",
            Self::Neon => "neon",
        }
    }

    const fn to_u8(self) -> u8 {
        match self {
            Self::Scalar => 1,
            Self::Avx2 => 2,
            Self::Avx512 => 3,
            Self::Neon => 4,
        }
    }

    const fn from_u8(v: u8) -> Self {
        match v {
            2 => Self::Avx2,
            3 => Self::Avx512,
            4 => Self::Neon,
            _ => Self::Scalar,
        }
    }
}

static BACKEND: AtomicU8 = AtomicU8::new(0);

fn supported(backend: SimdBackend) -> bool {
    match backend {
        SimdBackend::Scalar => true,
        #[cfg(target_arch = "x86_64")]
        SimdBackend::Avx2 => is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma"),
        #[cfg(target_arch = "x86_64")]
        SimdBackend::Avx512 => is_x86_feature_detected!("avx512f"),
        #[cfg(target_arch = "aarch64")]
        SimdBackend::Neon => std::arch::is_aarch64_feature_detected!("neon"),
        #[allow(unreachable_patterns)]
        _ => false,
    }
}

fn detect() -> SimdBackend {
    if let Ok(forced) = std::env::var("HS_SIMD") {
        let want = match forced.trim().to_ascii_lowercase().as_str() {
            "scalar" | "off" | "none" => Some(SimdBackend::Scalar),
            "avx2" => Some(SimdBackend::Avx2),
            "avx512" | "avx512f" => Some(SimdBackend::Avx512),
            "neon" => Some(SimdBackend::Neon),
            _ => None,
        };
        if let Some(b) = want {
            if supported(b) {
                return b;
            }
        }
    }
    for candidate in [SimdBackend::Avx512, SimdBackend::Avx2, SimdBackend::Neon] {
        if supported(candidate) {
            return candidate;
        }
    }
    SimdBackend::Scalar
}

/// Returns the (cached) backend used by the f32 kernels.
#[inline]
pub fn backend() -> SimdBackend {
    let cached = BACKEND.load(Ordering::Relaxed);
    if cached != 0 {
        return SimdBackend::from_u8(cached);
    }
    let b = detect();
    BACKEND.store(b.to_u8(), Ordering::Relaxed);
    b
}

#[inline(always)]
fn read_f32(bytes: &[u8], i: usize) -> f32 {
    let o = i * 4;
    f32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]])
}

#[cfg(test)]
mod tests;
