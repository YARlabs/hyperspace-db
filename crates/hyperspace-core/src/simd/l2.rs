//! Squared Euclidean distance over `f32` vectors.

use crate::simd::{backend, read_f32, SimdBackend};

/// Portable reference kernel (4 independent accumulators). `bytes.len() >= n * 4`, `b.len() >= n`.
pub(crate) fn l2_sq_scalar(bytes: &[u8], b: &[f32]) -> f32 {
    let n = b.len();
    let (chunks, rem) = bytes[..n * 4].as_chunks::<16>();
    let mut acc = [0.0f32; 4];
    for (c, bc) in chunks.iter().zip(b.as_chunks::<4>().0) {
        for l in 0..4 {
            let a = f32::from_le_bytes([c[l * 4], c[l * 4 + 1], c[l * 4 + 2], c[l * 4 + 3]]);
            let d = a - bc[l];
            acc[l] += d * d;
        }
    }
    let mut sum = (acc[0] + acc[1]) + (acc[2] + acc[3]);
    let done = chunks.len() * 4;
    for i in 0..(rem.len() / 4) {
        let d = read_f32(&bytes[done * 4..], i) - b[done + i];
        sum += d * d;
    }
    sum
}

#[cfg(all(target_arch = "x86_64", target_endian = "little"))]
#[target_feature(enable = "avx512f")]
pub(crate) unsafe fn l2_sq_avx512(bytes: &[u8], b: &[f32]) -> f32 {
    use std::arch::x86_64::{
        _mm512_add_ps, _mm512_fmadd_ps, _mm512_loadu_ps, _mm512_reduce_add_ps, _mm512_setzero_ps,
        _mm512_sub_ps,
    };
    let n = b.len();
    let ap = bytes.as_ptr().cast::<f32>();
    let bp = b.as_ptr();
    let mut acc0 = _mm512_setzero_ps();
    let mut acc1 = _mm512_setzero_ps();
    let mut acc2 = _mm512_setzero_ps();
    let mut acc3 = _mm512_setzero_ps();
    let mut i = 0usize;
    while i + 64 <= n {
        let d0 = _mm512_sub_ps(
            _mm512_loadu_ps(ap.byte_add(i * 4)),
            _mm512_loadu_ps(bp.add(i)),
        );
        let d1 = _mm512_sub_ps(
            _mm512_loadu_ps(ap.byte_add((i + 16) * 4)),
            _mm512_loadu_ps(bp.add(i + 16)),
        );
        let d2 = _mm512_sub_ps(
            _mm512_loadu_ps(ap.byte_add((i + 32) * 4)),
            _mm512_loadu_ps(bp.add(i + 32)),
        );
        let d3 = _mm512_sub_ps(
            _mm512_loadu_ps(ap.byte_add((i + 48) * 4)),
            _mm512_loadu_ps(bp.add(i + 48)),
        );
        acc0 = _mm512_fmadd_ps(d0, d0, acc0);
        acc1 = _mm512_fmadd_ps(d1, d1, acc1);
        acc2 = _mm512_fmadd_ps(d2, d2, acc2);
        acc3 = _mm512_fmadd_ps(d3, d3, acc3);
        i += 64;
    }
    while i + 16 <= n {
        let d = _mm512_sub_ps(
            _mm512_loadu_ps(ap.byte_add(i * 4)),
            _mm512_loadu_ps(bp.add(i)),
        );
        acc0 = _mm512_fmadd_ps(d, d, acc0);
        i += 16;
    }
    let sum01 = _mm512_add_ps(acc0, acc1);
    let sum23 = _mm512_add_ps(acc2, acc3);
    let mut sum = _mm512_reduce_add_ps(_mm512_add_ps(sum01, sum23));
    while i < n {
        let d = read_f32(bytes, i) - b[i];
        sum += d * d;
        i += 1;
    }
    sum
}

#[cfg(all(target_arch = "x86_64", target_endian = "little"))]
#[target_feature(enable = "avx2,fma")]
pub(crate) unsafe fn l2_sq_avx2(bytes: &[u8], b: &[f32]) -> f32 {
    use std::arch::x86_64::{
        __m256, _mm256_add_ps, _mm256_castps256_ps128, _mm256_extractf128_ps, _mm256_fmadd_ps,
        _mm256_loadu_ps, _mm256_setzero_ps, _mm256_sub_ps, _mm_add_ps, _mm_add_ss, _mm_cvtss_f32,
        _mm_movehl_ps, _mm_shuffle_ps,
    };
    let n = b.len();
    let ap = bytes.as_ptr().cast::<f32>();
    let bp = b.as_ptr();
    let mut acc0: __m256 = _mm256_setzero_ps();
    let mut acc1: __m256 = _mm256_setzero_ps();
    let mut acc2: __m256 = _mm256_setzero_ps();
    let mut acc3: __m256 = _mm256_setzero_ps();
    let mut i = 0usize;
    while i + 32 <= n {
        let d0 = _mm256_sub_ps(
            _mm256_loadu_ps(ap.byte_add(i * 4)),
            _mm256_loadu_ps(bp.add(i)),
        );
        let d1 = _mm256_sub_ps(
            _mm256_loadu_ps(ap.byte_add((i + 8) * 4)),
            _mm256_loadu_ps(bp.add(i + 8)),
        );
        let d2 = _mm256_sub_ps(
            _mm256_loadu_ps(ap.byte_add((i + 16) * 4)),
            _mm256_loadu_ps(bp.add(i + 16)),
        );
        let d3 = _mm256_sub_ps(
            _mm256_loadu_ps(ap.byte_add((i + 24) * 4)),
            _mm256_loadu_ps(bp.add(i + 24)),
        );
        acc0 = _mm256_fmadd_ps(d0, d0, acc0);
        acc1 = _mm256_fmadd_ps(d1, d1, acc1);
        acc2 = _mm256_fmadd_ps(d2, d2, acc2);
        acc3 = _mm256_fmadd_ps(d3, d3, acc3);
        i += 32;
    }
    while i + 8 <= n {
        let d = _mm256_sub_ps(
            _mm256_loadu_ps(ap.byte_add(i * 4)),
            _mm256_loadu_ps(bp.add(i)),
        );
        acc0 = _mm256_fmadd_ps(d, d, acc0);
        i += 8;
    }
    let acc = _mm256_add_ps(_mm256_add_ps(acc0, acc1), _mm256_add_ps(acc2, acc3));
    let lo = _mm256_castps256_ps128(acc);
    let hi = _mm256_extractf128_ps(acc, 1);
    let s4 = _mm_add_ps(lo, hi);
    let s2 = _mm_add_ps(s4, _mm_movehl_ps(s4, s4));
    let s1 = _mm_add_ss(s2, _mm_shuffle_ps(s2, s2, 0b01));
    let mut sum = _mm_cvtss_f32(s1);
    while i < n {
        let d = read_f32(bytes, i) - b[i];
        sum += d * d;
        i += 1;
    }
    sum
}

#[cfg(all(target_arch = "aarch64", target_endian = "little"))]
#[target_feature(enable = "neon")]
pub(crate) unsafe fn l2_sq_neon(bytes: &[u8], b: &[f32]) -> f32 {
    use std::arch::aarch64::{vaddq_f32, vaddvq_f32, vdupq_n_f32, vfmaq_f32, vld1q_f32, vsubq_f32};
    let n = b.len();
    let ap = bytes.as_ptr().cast::<f32>();
    let bp = b.as_ptr();
    let mut acc0 = vdupq_n_f32(0.0);
    let mut acc1 = vdupq_n_f32(0.0);
    let mut acc2 = vdupq_n_f32(0.0);
    let mut acc3 = vdupq_n_f32(0.0);
    let mut i = 0usize;
    while i + 16 <= n {
        let d0 = vsubq_f32(vld1q_f32(ap.byte_add(i * 4)), vld1q_f32(bp.add(i)));
        let d1 = vsubq_f32(
            vld1q_f32(ap.byte_add((i + 4) * 4)),
            vld1q_f32(bp.add(i + 4)),
        );
        let d2 = vsubq_f32(
            vld1q_f32(ap.byte_add((i + 8) * 4)),
            vld1q_f32(bp.add(i + 8)),
        );
        let d3 = vsubq_f32(
            vld1q_f32(ap.byte_add((i + 12) * 4)),
            vld1q_f32(bp.add(i + 12)),
        );
        acc0 = vfmaq_f32(acc0, d0, d0);
        acc1 = vfmaq_f32(acc1, d1, d1);
        acc2 = vfmaq_f32(acc2, d2, d2);
        acc3 = vfmaq_f32(acc3, d3, d3);
        i += 16;
    }
    while i + 4 <= n {
        let d = vsubq_f32(vld1q_f32(ap.byte_add(i * 4)), vld1q_f32(bp.add(i)));
        acc0 = vfmaq_f32(acc0, d, d);
        i += 4;
    }
    let mut sum = vaddvq_f32(vaddq_f32(vaddq_f32(acc0, acc1), vaddq_f32(acc2, acc3)));
    while i < n {
        let d = read_f32(bytes, i) - b[i];
        sum += d * d;
        i += 1;
    }
    sum
}

/// Dispatches one contiguous range to the selected backend.
#[inline]
pub(crate) fn l2_sq_dispatch(backend: SimdBackend, bytes: &[u8], b: &[f32]) -> f32 {
    debug_assert!(bytes.len() >= b.len() * 4);
    match backend {
        // SAFETY: the backend is only ever selected after the matching CPU feature was
        // detected at runtime, and `bytes.len() >= b.len() * 4` is guaranteed by callers.
        #[cfg(all(target_arch = "x86_64", target_endian = "little"))]
        SimdBackend::Avx512 => unsafe { l2_sq_avx512(bytes, b) },
        #[cfg(all(target_arch = "x86_64", target_endian = "little"))]
        SimdBackend::Avx2 => unsafe { l2_sq_avx2(bytes, b) },
        #[cfg(all(target_arch = "aarch64", target_endian = "little"))]
        SimdBackend::Neon => unsafe { l2_sq_neon(bytes, b) },
        _ => l2_sq_scalar(bytes, b),
    }
}

/// `eps0` for the ADSampling kernels on **unrotated** storage: only the exact lower-bound
/// test (`partial_sum > threshold`) is applied. The statistical `0.65·t` / `0.92·t`
/// checkpoints assume energy is spread uniformly over dimensions, which only holds after
/// a random orthogonal rotation; on raw (e.g. Matryoshka/MRL) embeddings, where leading
/// dimensions carry most of the variance, they discard true neighbors.
pub const EXACT_EARLY_ABANDON: f32 = 0.0;

/// Computes the ADSampling statistical hypothesis threshold at prefix length `visited` out of `total`:
/// `threshold * (visited / total) * (1 + eps0 / sqrt(visited))^2`.
#[inline(always)]
pub fn adsampling_threshold(threshold: f32, visited: usize, total: usize, eps0: f32) -> f32 {
    if visited >= total || total == 0 {
        return threshold;
    }
    let ratio = (visited as f32) / (total as f32);
    let slack = 1.0 + eps0 / (visited as f32).sqrt();
    threshold * ratio * slack * slack
}

/// Squared L2 distance with explicit ADSampling progressive statistical early-abandon.
/// Uses at most 2 checkpoints (50% and 75% of dimension, aligned to 32 floats) with
/// precomputed constant bounds (`0.65 * t` at 50%, `0.92 * t` at 75% when `eps0 > 0.0`)
/// to eliminate per-64-float dispatch, horizontal reduction, and `sqrt` overhead.
#[inline]
pub fn l2_sq_f32_bytes_adsampling(
    bytes: &[u8],
    b: &[f32],
    threshold: Option<f32>,
    eps0: f32,
) -> f32 {
    let n = (bytes.len() / 4).min(b.len());
    let (bytes, b) = (&bytes[..n * 4], &b[..n]);
    let backend = backend();
    let Some(t) = threshold else {
        return l2_sq_dispatch(backend, bytes, b);
    };
    if n < 128 || !t.is_finite() {
        return l2_sq_dispatch(backend, bytes, b);
    }
    let c1 = (n / 2) & !31;
    let mut sum = l2_sq_dispatch(backend, &bytes[..c1 * 4], &b[..c1]);
    if n >= 256 {
        let bound1 = if eps0 > 0.0 { t * 0.65 } else { t };
        if sum > bound1 {
            return sum.max(t + 1e-4);
        }
        let c2 = ((n * 3) / 4) & !31;
        if c2 > c1 {
            sum += l2_sq_dispatch(backend, &bytes[c1 * 4..c2 * 4], &b[c1..c2]);
            let bound2 = if eps0 > 0.0 { t * 0.92 } else { t };
            if sum > bound2 {
                return sum.max(t + 1e-4);
            }
            sum += l2_sq_dispatch(backend, &bytes[c2 * 4..], &b[c2..]);
            return sum;
        }
    } else if sum > t {
        return sum;
    }
    sum += l2_sq_dispatch(backend, &bytes[c1 * 4..], &b[c1..]);
    sum
}

#[inline]
pub(crate) fn l2_sq_pair_scalar(bytes_a: &[u8], bytes_b: &[u8]) -> f32 {
    let n = (bytes_a.len() / 4).min(bytes_b.len() / 4);
    let (ca, _) = bytes_a[..n * 4].as_chunks::<16>();
    let (cb, _) = bytes_b[..n * 4].as_chunks::<16>();
    let mut acc = [0.0f32; 4];
    for (a, b) in ca.iter().zip(cb.iter()) {
        for l in 0..4 {
            let va = f32::from_le_bytes([a[l * 4], a[l * 4 + 1], a[l * 4 + 2], a[l * 4 + 3]]);
            let vb = f32::from_le_bytes([b[l * 4], b[l * 4 + 1], b[l * 4 + 2], b[l * 4 + 3]]);
            let d = va - vb;
            acc[l] += d * d;
        }
    }
    let mut sum = (acc[0] + acc[1]) + (acc[2] + acc[3]);
    let done = ca.len() * 4;
    for i in done..n {
        let d = read_f32(bytes_a, i) - read_f32(bytes_b, i);
        sum += d * d;
    }
    sum
}

#[cfg(all(target_arch = "aarch64", target_endian = "little"))]
#[target_feature(enable = "neon")]
pub(crate) unsafe fn l2_sq_pair_neon(bytes_a: &[u8], bytes_b: &[u8]) -> f32 {
    use std::arch::aarch64::{vaddq_f32, vaddvq_f32, vdupq_n_f32, vfmaq_f32, vld1q_f32, vsubq_f32};
    let n = (bytes_a.len() / 4).min(bytes_b.len() / 4);
    let ap = bytes_a.as_ptr().cast::<f32>();
    let bp = bytes_b.as_ptr().cast::<f32>();
    let mut acc0 = vdupq_n_f32(0.0);
    let mut acc1 = vdupq_n_f32(0.0);
    let mut acc2 = vdupq_n_f32(0.0);
    let mut acc3 = vdupq_n_f32(0.0);
    let mut i = 0usize;
    while i + 16 <= n {
        let d0 = vsubq_f32(vld1q_f32(ap.byte_add(i * 4)), vld1q_f32(bp.byte_add(i * 4)));
        let d1 = vsubq_f32(
            vld1q_f32(ap.byte_add((i + 4) * 4)),
            vld1q_f32(bp.byte_add((i + 4) * 4)),
        );
        let d2 = vsubq_f32(
            vld1q_f32(ap.byte_add((i + 8) * 4)),
            vld1q_f32(bp.byte_add((i + 8) * 4)),
        );
        let d3 = vsubq_f32(
            vld1q_f32(ap.byte_add((i + 12) * 4)),
            vld1q_f32(bp.byte_add((i + 12) * 4)),
        );
        acc0 = vfmaq_f32(acc0, d0, d0);
        acc1 = vfmaq_f32(acc1, d1, d1);
        acc2 = vfmaq_f32(acc2, d2, d2);
        acc3 = vfmaq_f32(acc3, d3, d3);
        i += 16;
    }
    while i + 4 <= n {
        let d = vsubq_f32(vld1q_f32(ap.byte_add(i * 4)), vld1q_f32(bp.byte_add(i * 4)));
        acc0 = vfmaq_f32(acc0, d, d);
        i += 4;
    }
    let mut sum = vaddvq_f32(vaddq_f32(vaddq_f32(acc0, acc1), vaddq_f32(acc2, acc3)));
    while i < n {
        let d = read_f32(bytes_a, i) - read_f32(bytes_b, i);
        sum += d * d;
        i += 1;
    }
    sum
}

#[cfg(all(target_arch = "x86_64", target_endian = "little"))]
#[target_feature(enable = "avx2,fma")]
pub(crate) unsafe fn l2_sq_pair_avx2(bytes_a: &[u8], bytes_b: &[u8]) -> f32 {
    use std::arch::x86_64::{
        __m256, _mm256_add_ps, _mm256_castps256_ps128, _mm256_extractf128_ps, _mm256_fmadd_ps,
        _mm256_loadu_ps, _mm256_setzero_ps, _mm256_sub_ps, _mm_add_ps, _mm_add_ss, _mm_cvtss_f32,
        _mm_movehl_ps, _mm_shuffle_ps,
    };
    let n = (bytes_a.len() / 4).min(bytes_b.len() / 4);
    let ap = bytes_a.as_ptr().cast::<f32>();
    let bp = bytes_b.as_ptr().cast::<f32>();
    let mut acc0: __m256 = _mm256_setzero_ps();
    let mut acc1: __m256 = _mm256_setzero_ps();
    let mut acc2: __m256 = _mm256_setzero_ps();
    let mut acc3: __m256 = _mm256_setzero_ps();
    let mut i = 0usize;
    while i + 32 <= n {
        let d0 = _mm256_sub_ps(
            _mm256_loadu_ps(ap.byte_add(i * 4)),
            _mm256_loadu_ps(bp.byte_add(i * 4)),
        );
        let d1 = _mm256_sub_ps(
            _mm256_loadu_ps(ap.byte_add((i + 8) * 4)),
            _mm256_loadu_ps(bp.byte_add((i + 8) * 4)),
        );
        let d2 = _mm256_sub_ps(
            _mm256_loadu_ps(ap.byte_add((i + 16) * 4)),
            _mm256_loadu_ps(bp.byte_add((i + 16) * 4)),
        );
        let d3 = _mm256_sub_ps(
            _mm256_loadu_ps(ap.byte_add((i + 24) * 4)),
            _mm256_loadu_ps(bp.byte_add((i + 24) * 4)),
        );
        acc0 = _mm256_fmadd_ps(d0, d0, acc0);
        acc1 = _mm256_fmadd_ps(d1, d1, acc1);
        acc2 = _mm256_fmadd_ps(d2, d2, acc2);
        acc3 = _mm256_fmadd_ps(d3, d3, acc3);
        i += 32;
    }
    while i + 8 <= n {
        let d = _mm256_sub_ps(
            _mm256_loadu_ps(ap.byte_add(i * 4)),
            _mm256_loadu_ps(bp.byte_add(i * 4)),
        );
        acc0 = _mm256_fmadd_ps(d, d, acc0);
        i += 8;
    }
    let acc = _mm256_add_ps(_mm256_add_ps(acc0, acc1), _mm256_add_ps(acc2, acc3));
    let lo = _mm256_castps256_ps128(acc);
    let hi = _mm256_extractf128_ps(acc, 1);
    let s4 = _mm_add_ps(lo, hi);
    let s2 = _mm_add_ps(s4, _mm_movehl_ps(s4, s4));
    let s1 = _mm_add_ss(s2, _mm_shuffle_ps(s2, s2, 0b01));
    let mut sum = _mm_cvtss_f32(s1);
    while i < n {
        let d = read_f32(bytes_a, i) - read_f32(bytes_b, i);
        sum += d * d;
        i += 1;
    }
    sum
}

#[cfg(all(target_arch = "x86_64", target_endian = "little"))]
#[target_feature(enable = "avx512f")]
pub(crate) unsafe fn l2_sq_pair_avx512(bytes_a: &[u8], bytes_b: &[u8]) -> f32 {
    use std::arch::x86_64::{
        _mm512_add_ps, _mm512_fmadd_ps, _mm512_loadu_ps, _mm512_reduce_add_ps, _mm512_setzero_ps,
        _mm512_sub_ps,
    };
    let n = (bytes_a.len() / 4).min(bytes_b.len() / 4);
    let ap = bytes_a.as_ptr().cast::<f32>();
    let bp = bytes_b.as_ptr().cast::<f32>();
    let mut acc0 = _mm512_setzero_ps();
    let mut acc1 = _mm512_setzero_ps();
    let mut acc2 = _mm512_setzero_ps();
    let mut acc3 = _mm512_setzero_ps();
    let mut i = 0usize;
    while i + 64 <= n {
        let d0 = _mm512_sub_ps(
            _mm512_loadu_ps(ap.byte_add(i * 4)),
            _mm512_loadu_ps(bp.byte_add(i * 4)),
        );
        let d1 = _mm512_sub_ps(
            _mm512_loadu_ps(ap.byte_add((i + 16) * 4)),
            _mm512_loadu_ps(bp.byte_add((i + 16) * 4)),
        );
        let d2 = _mm512_sub_ps(
            _mm512_loadu_ps(ap.byte_add((i + 32) * 4)),
            _mm512_loadu_ps(bp.byte_add((i + 32) * 4)),
        );
        let d3 = _mm512_sub_ps(
            _mm512_loadu_ps(ap.byte_add((i + 48) * 4)),
            _mm512_loadu_ps(bp.byte_add((i + 48) * 4)),
        );
        acc0 = _mm512_fmadd_ps(d0, d0, acc0);
        acc1 = _mm512_fmadd_ps(d1, d1, acc1);
        acc2 = _mm512_fmadd_ps(d2, d2, acc2);
        acc3 = _mm512_fmadd_ps(d3, d3, acc3);
        i += 64;
    }
    while i + 16 <= n {
        let d = _mm512_sub_ps(
            _mm512_loadu_ps(ap.byte_add(i * 4)),
            _mm512_loadu_ps(bp.byte_add(i * 4)),
        );
        acc0 = _mm512_fmadd_ps(d, d, acc0);
        i += 16;
    }
    let mut sum = _mm512_reduce_add_ps(_mm512_add_ps(
        _mm512_add_ps(acc0, acc1),
        _mm512_add_ps(acc2, acc3),
    ));
    while i < n {
        let d = read_f32(bytes_a, i) - read_f32(bytes_b, i);
        sum += d * d;
        i += 1;
    }
    sum
}

#[inline]
pub(crate) fn l2_sq_pair_dispatch(backend: SimdBackend, bytes_a: &[u8], bytes_b: &[u8]) -> f32 {
    match backend {
        #[cfg(all(target_arch = "x86_64", target_endian = "little"))]
        SimdBackend::Avx512 => unsafe { l2_sq_pair_avx512(bytes_a, bytes_b) },
        #[cfg(all(target_arch = "x86_64", target_endian = "little"))]
        SimdBackend::Avx2 => unsafe { l2_sq_pair_avx2(bytes_a, bytes_b) },
        #[cfg(all(target_arch = "aarch64", target_endian = "little"))]
        SimdBackend::Neon => unsafe { l2_sq_pair_neon(bytes_a, bytes_b) },
        _ => l2_sq_pair_scalar(bytes_a, bytes_b),
    }
}

/// Zero-copy squared L2 distance directly between two little-endian `f32` byte slices (`&[u8]`)
/// with 2-checkpoint ADSampling progressive early-abandon (`50%` and `75%` of dimension).
/// Eliminates all intermediate `Vec<f32>` unpacking and `memcpy` in `select_neighbors` and `prune_connections`.
#[inline]
pub fn l2_sq_f32_bytes_pair_adsampling(
    bytes_a: &[u8],
    bytes_b: &[u8],
    threshold: Option<f32>,
    eps0: f32,
) -> f32 {
    let n = (bytes_a.len() / 4).min(bytes_b.len() / 4);
    let (bytes_a, bytes_b) = (&bytes_a[..n * 4], &bytes_b[..n * 4]);
    let backend = backend();
    let Some(t) = threshold else {
        return l2_sq_pair_dispatch(backend, bytes_a, bytes_b);
    };
    if n < 128 || !t.is_finite() {
        return l2_sq_pair_dispatch(backend, bytes_a, bytes_b);
    }
    let c1 = (n / 2) & !31;
    let mut sum = l2_sq_pair_dispatch(backend, &bytes_a[..c1 * 4], &bytes_b[..c1 * 4]);
    if n >= 256 {
        let bound1 = if eps0 > 0.0 { t * 0.65 } else { t };
        if sum > bound1 {
            return sum.max(t + 1e-4);
        }
        let c2 = ((n * 3) / 4) & !31;
        if c2 > c1 {
            sum += l2_sq_pair_dispatch(backend, &bytes_a[c1 * 4..c2 * 4], &bytes_b[c1 * 4..c2 * 4]);
            let bound2 = if eps0 > 0.0 { t * 0.92 } else { t };
            if sum > bound2 {
                return sum.max(t + 1e-4);
            }
            sum += l2_sq_pair_dispatch(backend, &bytes_a[c2 * 4..], &bytes_b[c2 * 4..]);
            return sum;
        }
    } else if sum > t {
        return sum;
    }
    sum += l2_sq_pair_dispatch(backend, &bytes_a[c1 * 4..], &bytes_b[c1 * 4..]);
    sum
}

/// Squared L2 distance between little-endian `f32` bytes and a float query.
///
/// Processes `min(bytes.len() / 4, b.len())` elements. When `threshold` is given, checks at
/// at most 2 checkpoints (50% and 75% of dimension, aligned to 32 floats) to avoid per-64-float
/// horizontal reduction and dispatch overhead.
#[inline]
pub fn l2_sq_f32_bytes(bytes: &[u8], b: &[f32], threshold: Option<f32>) -> f32 {
    let n = (bytes.len() / 4).min(b.len());
    let (bytes, b) = (&bytes[..n * 4], &b[..n]);
    let backend = backend();
    let Some(t) = threshold else {
        return l2_sq_dispatch(backend, bytes, b);
    };
    if n < 128 {
        return l2_sq_dispatch(backend, bytes, b);
    }
    let c1 = (n / 2) & !31;
    let mut sum = l2_sq_dispatch(backend, &bytes[..c1 * 4], &b[..c1]);
    if sum > t {
        return sum;
    }
    if n >= 256 {
        let c2 = ((n * 3) / 4) & !31;
        if c2 > c1 {
            sum += l2_sq_dispatch(backend, &bytes[c1 * 4..c2 * 4], &b[c1..c2]);
            if sum > t {
                return sum;
            }
            sum += l2_sq_dispatch(backend, &bytes[c2 * 4..], &b[c2..]);
            return sum;
        }
    }
    sum += l2_sq_dispatch(backend, &bytes[c1 * 4..], &b[c1..]);
    sum
}

/// Squared L2 distance between two `f32` slices (`min(len)` elements).
#[inline]
pub fn l2_sq_f32(a: &[f32], b: &[f32]) -> f32 {
    let n = a.len().min(b.len());
    // SAFETY: reinterpreting `&[f32]` as bytes is always valid (no padding, align 1 target).
    let bytes = unsafe { std::slice::from_raw_parts(a.as_ptr().cast::<u8>(), n * 4) };
    #[cfg(target_endian = "little")]
    {
        l2_sq_f32_bytes(bytes, &b[..n], None)
    }
    #[cfg(not(target_endian = "little"))]
    {
        let _ = bytes;
        a[..n]
            .iter()
            .zip(&b[..n])
            .map(|(x, y)| (x - y) * (x - y))
            .sum()
    }
}
