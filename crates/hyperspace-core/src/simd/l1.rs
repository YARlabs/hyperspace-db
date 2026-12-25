//! Manhattan and Chebyshev distances over `f32` vectors.

use crate::simd::{backend, read_f32, SimdBackend};

pub(crate) fn l1_scalar(bytes: &[u8], b: &[f32]) -> f32 {
    let n = b.len();
    let (chunks, rem) = bytes[..n * 4].as_chunks::<16>();
    let mut acc = [0.0f32; 4];
    for (c, bc) in chunks.iter().zip(b.as_chunks::<4>().0) {
        for l in 0..4 {
            let a = f32::from_le_bytes([c[l * 4], c[l * 4 + 1], c[l * 4 + 2], c[l * 4 + 3]]);
            acc[l] += (a - bc[l]).abs();
        }
    }
    let mut sum = (acc[0] + acc[1]) + (acc[2] + acc[3]);
    let done = chunks.len() * 4;
    for i in 0..(rem.len() / 4) {
        sum += (read_f32(&bytes[done * 4..], i) - b[done + i]).abs();
    }
    sum
}

#[cfg(all(target_arch = "aarch64", target_endian = "little"))]
#[target_feature(enable = "neon")]
pub(crate) unsafe fn l1_neon(bytes: &[u8], b: &[f32]) -> f32 {
    use std::arch::aarch64::{vabdq_f32, vaddq_f32, vaddvq_f32, vdupq_n_f32, vld1q_f32};
    let n = b.len();
    let ap = bytes.as_ptr().cast::<f32>();
    let bp = b.as_ptr();
    let mut acc0 = vdupq_n_f32(0.0);
    let mut acc1 = vdupq_n_f32(0.0);
    let mut i = 0usize;
    while i + 8 <= n {
        acc0 = vaddq_f32(
            acc0,
            vabdq_f32(vld1q_f32(ap.byte_add(i * 4)), vld1q_f32(bp.add(i))),
        );
        acc1 = vaddq_f32(
            acc1,
            vabdq_f32(
                vld1q_f32(ap.byte_add((i + 4) * 4)),
                vld1q_f32(bp.add(i + 4)),
            ),
        );
        i += 8;
    }
    if i + 4 <= n {
        acc0 = vaddq_f32(
            acc0,
            vabdq_f32(vld1q_f32(ap.byte_add(i * 4)), vld1q_f32(bp.add(i))),
        );
        i += 4;
    }
    let mut sum = vaddvq_f32(vaddq_f32(acc0, acc1));
    while i < n {
        sum += (read_f32(bytes, i) - b[i]).abs();
        i += 1;
    }
    sum
}

#[cfg(all(target_arch = "x86_64", target_endian = "little"))]
#[target_feature(enable = "avx2")]
pub(crate) unsafe fn l1_avx2(bytes: &[u8], b: &[f32]) -> f32 {
    use std::arch::x86_64::{
        __m256, _mm256_add_ps, _mm256_andnot_ps, _mm256_castps256_ps128, _mm256_extractf128_ps,
        _mm256_loadu_ps, _mm256_set1_ps, _mm256_setzero_ps, _mm256_sub_ps, _mm_add_ps, _mm_add_ss,
        _mm_cvtss_f32, _mm_movehl_ps, _mm_shuffle_ps,
    };
    let n = b.len();
    let ap = bytes.as_ptr().cast::<f32>();
    let bp = b.as_ptr();
    let sign_mask = _mm256_set1_ps(-0.0f32);
    let mut acc0: __m256 = _mm256_setzero_ps();
    let mut acc1: __m256 = _mm256_setzero_ps();
    let mut i = 0usize;
    while i + 16 <= n {
        let d0 = _mm256_sub_ps(
            _mm256_loadu_ps(ap.byte_add(i * 4)),
            _mm256_loadu_ps(bp.add(i)),
        );
        let d1 = _mm256_sub_ps(
            _mm256_loadu_ps(ap.byte_add((i + 8) * 4)),
            _mm256_loadu_ps(bp.add(i + 8)),
        );
        acc0 = _mm256_add_ps(acc0, _mm256_andnot_ps(sign_mask, d0));
        acc1 = _mm256_add_ps(acc1, _mm256_andnot_ps(sign_mask, d1));
        i += 16;
    }
    if i + 8 <= n {
        let d = _mm256_sub_ps(
            _mm256_loadu_ps(ap.byte_add(i * 4)),
            _mm256_loadu_ps(bp.add(i)),
        );
        acc0 = _mm256_add_ps(acc0, _mm256_andnot_ps(sign_mask, d));
        i += 8;
    }
    let acc = _mm256_add_ps(acc0, acc1);
    let lo = _mm256_castps256_ps128(acc);
    let hi = _mm256_extractf128_ps(acc, 1);
    let s4 = _mm_add_ps(lo, hi);
    let s2 = _mm_add_ps(s4, _mm_movehl_ps(s4, s4));
    let s1 = _mm_add_ss(s2, _mm_shuffle_ps(s2, s2, 0b01));
    let mut sum = _mm_cvtss_f32(s1);
    while i < n {
        sum += (read_f32(bytes, i) - b[i]).abs();
        i += 1;
    }
    sum
}

#[inline]
pub(crate) fn l1_dispatch(backend: SimdBackend, bytes: &[u8], b: &[f32]) -> f32 {
    debug_assert!(bytes.len() >= b.len() * 4);
    match backend {
        #[cfg(all(target_arch = "x86_64", target_endian = "little"))]
        SimdBackend::Avx512 | SimdBackend::Avx2 => unsafe { l1_avx2(bytes, b) },
        #[cfg(all(target_arch = "aarch64", target_endian = "little"))]
        SimdBackend::Neon => unsafe { l1_neon(bytes, b) },
        _ => l1_scalar(bytes, b),
    }
}

/// Manhattan (L1) distance between little-endian `f32` bytes and a float query slice.
#[inline]
pub fn l1_f32_bytes(bytes: &[u8], b: &[f32], threshold: Option<f32>) -> f32 {
    let n = (bytes.len() / 4).min(b.len());
    let (bytes, b) = (&bytes[..n * 4], &b[..n]);
    let backend = backend();
    let Some(t) = threshold else {
        return l1_dispatch(backend, bytes, b);
    };
    if n < 128 {
        return l1_dispatch(backend, bytes, b);
    }
    let c1 = (n / 2) & !31;
    let mut sum = l1_dispatch(backend, &bytes[..c1 * 4], &b[..c1]);
    if sum > t {
        return sum;
    }
    if n >= 256 {
        let c2 = ((n * 3) / 4) & !31;
        if c2 > c1 {
            sum += l1_dispatch(backend, &bytes[c1 * 4..c2 * 4], &b[c1..c2]);
            if sum > t {
                return sum;
            }
            sum += l1_dispatch(backend, &bytes[c2 * 4..], &b[c2..]);
            return sum;
        }
    }
    sum += l1_dispatch(backend, &bytes[c1 * 4..], &b[c1..]);
    sum
}

/// Chebyshev (L-infinity) distance between little-endian `f32` bytes and a float query slice.
#[inline]
pub fn linf_f32_bytes(bytes: &[u8], b: &[f32], threshold: Option<f32>) -> f32 {
    let n = (bytes.len() / 4).min(b.len());
    let mut max_diff = 0.0f32;
    let t = threshold.unwrap_or(f32::INFINITY);
    let (chunks, rem) = bytes[..n * 4].as_chunks::<16>();
    for (c, bc) in chunks.iter().zip(b[..n].as_chunks::<4>().0) {
        let d0 = (f32::from_le_bytes([c[0], c[1], c[2], c[3]]) - bc[0]).abs();
        let d1 = (f32::from_le_bytes([c[4], c[5], c[6], c[7]]) - bc[1]).abs();
        let d2 = (f32::from_le_bytes([c[8], c[9], c[10], c[11]]) - bc[2]).abs();
        let d3 = (f32::from_le_bytes([c[12], c[13], c[14], c[15]]) - bc[3]).abs();
        max_diff = max_diff.max(d0.max(d1).max(d2.max(d3)));
        if max_diff > t {
            return max_diff;
        }
    }
    let done = chunks.len() * 4;
    for i in 0..(rem.len() / 4) {
        let d = (read_f32(&bytes[done * 4..], i) - b[done + i]).abs();
        if d > max_diff {
            max_diff = d;
        }
    }
    max_diff
}
