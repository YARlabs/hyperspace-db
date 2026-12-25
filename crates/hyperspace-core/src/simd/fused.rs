//! Metrics that need the norms and a distance: one pass over the vectors.

use crate::simd::l2::{
    l2_sq_f32_bytes, l2_sq_f32_bytes_adsampling, l2_sq_f32_bytes_pair_adsampling,
    EXACT_EARLY_ABANDON,
};
use crate::simd::{backend, read_f32, SimdBackend};

/// Zero-copy Lorentz hyperboloid distance proxy directly between two little-endian `f32` byte slices.
#[inline]
pub fn lorentz_f32_bytes_pair_thresh(
    bytes_a: &[u8],
    bytes_b: &[u8],
    threshold: Option<f64>,
) -> f64 {
    let n = (bytes_a.len() / 4).min(bytes_b.len() / 4);
    if n == 0 {
        return 1.0;
    }
    let u0 = f64::from(read_f32(bytes_a, 0));
    let v0 = f64::from(read_f32(bytes_b, 0));
    let dt = u0 - v0;
    let dt_sq = dt * dt;
    let sp_thresh = threshold.and_then(|thr| {
        if thr.is_finite() && thr > 1.0 {
            let max_sp = (thr - 1.0) * 2.0 + dt_sq;
            if max_sp < f64::from(f32::MAX) {
                Some(max_sp as f32)
            } else {
                None
            }
        } else {
            None
        }
    });
    let sp = if n > 1 {
        f64::from(l2_sq_f32_bytes_pair_adsampling(
            &bytes_a[4..n * 4],
            &bytes_b[4..n * 4],
            sp_thresh,
            0.0,
        ))
    } else {
        0.0
    };
    1.0 + ((sp - dt_sq) * 0.5).max(0.0)
}

/// Zero-copy **squared** 801D Hybrid (`H^33 x R^768`) distance `d_lor² + ‖Δe‖²` between two
/// little-endian `f32` byte slices. `threshold_sq` is in squared units. No `sqrt`, and no
/// `ln`/`sqrt` for near-field Lorentz heads (see [`crate::acosh_sq_from_cosh`]).
#[inline]
pub fn hybrid_sq_f32_bytes_pair(bytes_a: &[u8], bytes_b: &[u8], threshold_sq: Option<f64>) -> f64 {
    let n = (bytes_a.len() / 4).min(bytes_b.len() / 4);
    if n < 33 {
        return 0.0;
    }
    let cosh_lor = lorentz_f32_bytes_pair_thresh(&bytes_a[..132], &bytes_b[..132], None);
    let d_lor_sq = crate::acosh_sq_from_cosh(cosh_lor);
    if let Some(t) = threshold_sq {
        if d_lor_sq > t {
            return d_lor_sq;
        }
    }
    let euc_thresh = threshold_sq.and_then(|t| {
        let rem = t - d_lor_sq;
        (rem.is_finite() && rem >= 0.0 && rem < f64::from(f32::MAX)).then_some(rem as f32)
    });
    let d_euc = if n > 33 {
        f64::from(l2_sq_f32_bytes_pair_adsampling(
            &bytes_a[132..n * 4],
            &bytes_b[132..n * 4],
            euc_thresh,
            EXACT_EARLY_ABANDON,
        ))
    } else {
        0.0
    };
    d_lor_sq + d_euc.max(0.0)
}

#[cfg(all(target_arch = "x86_64", target_endian = "little"))]
#[target_feature(enable = "avx512f")]
pub(crate) unsafe fn norms_and_l2_avx512(bytes: &[u8], b: &[f32]) -> (f32, f32, f32) {
    use std::arch::x86_64::{
        _mm512_fmadd_ps, _mm512_loadu_ps, _mm512_reduce_add_ps, _mm512_setzero_ps, _mm512_sub_ps,
    };
    let n = b.len();
    let ap = bytes.as_ptr().cast::<f32>();
    let bp = b.as_ptr();
    let mut acc_d = _mm512_setzero_ps();
    let mut acc_a = _mm512_setzero_ps();
    let mut acc_b = _mm512_setzero_ps();
    let mut i = 0usize;
    while i + 16 <= n {
        let va = _mm512_loadu_ps(ap.byte_add(i * 4));
        let vb = _mm512_loadu_ps(bp.add(i));
        let vd = _mm512_sub_ps(va, vb);
        acc_d = _mm512_fmadd_ps(vd, vd, acc_d);
        acc_a = _mm512_fmadd_ps(va, va, acc_a);
        acc_b = _mm512_fmadd_ps(vb, vb, acc_b);
        i += 16;
    }
    let mut d_sq = _mm512_reduce_add_ps(acc_d);
    let mut na_sq = _mm512_reduce_add_ps(acc_a);
    let mut nb_sq = _mm512_reduce_add_ps(acc_b);
    while i < n {
        let a = read_f32(bytes, i);
        let bv = b[i];
        let d = a - bv;
        d_sq += d * d;
        na_sq += a * a;
        nb_sq += bv * bv;
        i += 1;
    }
    (d_sq, na_sq, nb_sq)
}

#[cfg(all(target_arch = "x86_64", target_endian = "little"))]
#[target_feature(enable = "avx2,fma")]
pub(crate) unsafe fn norms_and_l2_avx2(bytes: &[u8], b: &[f32]) -> (f32, f32, f32) {
    use std::arch::x86_64::{
        __m256, _mm256_castps256_ps128, _mm256_extractf128_ps, _mm256_fmadd_ps, _mm256_loadu_ps,
        _mm256_setzero_ps, _mm256_sub_ps, _mm_add_ps, _mm_add_ss, _mm_cvtss_f32, _mm_movehl_ps,
        _mm_shuffle_ps,
    };
    let n = b.len();
    let ap = bytes.as_ptr().cast::<f32>();
    let bp = b.as_ptr();
    let mut acc_d = _mm256_setzero_ps();
    let mut acc_a = _mm256_setzero_ps();
    let mut acc_b = _mm256_setzero_ps();
    let mut i = 0usize;
    while i + 8 <= n {
        let va = _mm256_loadu_ps(ap.byte_add(i * 4));
        let vb = _mm256_loadu_ps(bp.add(i));
        let vd = _mm256_sub_ps(va, vb);
        acc_d = _mm256_fmadd_ps(vd, vd, acc_d);
        acc_a = _mm256_fmadd_ps(va, va, acc_a);
        acc_b = _mm256_fmadd_ps(vb, vb, acc_b);
        i += 8;
    }
    let hsum = |v: __m256| -> f32 {
        let low = _mm256_castps256_ps128(v);
        let high = _mm256_extractf128_ps(v, 1);
        let sum128 = _mm_add_ps(low, high);
        let shuf = _mm_movehl_ps(sum128, sum128);
        let sums = _mm_add_ps(sum128, shuf);
        let shuf2 = _mm_shuffle_ps(sums, sums, 1);
        _mm_cvtss_f32(_mm_add_ss(sums, shuf2))
    };
    let mut d_sq = hsum(acc_d);
    let mut na_sq = hsum(acc_a);
    let mut nb_sq = hsum(acc_b);
    while i < n {
        let a = read_f32(bytes, i);
        let bv = b[i];
        let d = a - bv;
        d_sq += d * d;
        na_sq += a * a;
        nb_sq += bv * bv;
        i += 1;
    }
    (d_sq, na_sq, nb_sq)
}

/// Computes `(l2_sq(a, b), norm_a_sq, norm_b_sq)` in a single fused memory pass over `bytes` and `b`.
#[inline]
pub fn norms_and_l2_f32_bytes(bytes: &[u8], b: &[f32]) -> (f32, f32, f32) {
    let n = (bytes.len() / 4).min(b.len());
    if n == 0 {
        return (0.0, 0.0, 0.0);
    }
    let bytes = &bytes[..n * 4];
    let b = &b[..n];

    #[cfg(all(target_arch = "aarch64", target_endian = "little"))]
    if backend() == SimdBackend::Neon {
        unsafe {
            use std::arch::aarch64::{vaddvq_f32, vdupq_n_f32, vfmaq_f32, vld1q_f32, vsubq_f32};
            let ap = bytes.as_ptr().cast::<f32>();
            let bp = b.as_ptr();
            let mut acc_d = vdupq_n_f32(0.0);
            let mut acc_a = vdupq_n_f32(0.0);
            let mut acc_b = vdupq_n_f32(0.0);
            let mut i = 0usize;
            while i + 4 <= n {
                let va = vld1q_f32(ap.byte_add(i * 4));
                let vb = vld1q_f32(bp.add(i));
                let vd = vsubq_f32(va, vb);
                acc_d = vfmaq_f32(acc_d, vd, vd);
                acc_a = vfmaq_f32(acc_a, va, va);
                acc_b = vfmaq_f32(acc_b, vb, vb);
                i += 4;
            }
            let mut d_sq = vaddvq_f32(acc_d);
            let mut na_sq = vaddvq_f32(acc_a);
            let mut nb_sq = vaddvq_f32(acc_b);
            while i < n {
                let a = read_f32(bytes, i);
                let bv = b[i];
                let d = a - bv;
                d_sq += d * d;
                na_sq += a * a;
                nb_sq += bv * bv;
                i += 1;
            }
            return (d_sq, na_sq, nb_sq);
        }
    }

    #[cfg(all(target_arch = "x86_64", target_endian = "little"))]
    match backend() {
        SimdBackend::Avx512 => unsafe { return norms_and_l2_avx512(bytes, b) },
        SimdBackend::Avx2 => unsafe { return norms_and_l2_avx2(bytes, b) },
        _ => {}
    }

    let (chunks, rem) = bytes.as_chunks::<16>();
    let mut d_acc = [0.0f32; 4];
    let mut a_acc = [0.0f32; 4];
    let mut b_acc = [0.0f32; 4];
    for (c, bc) in chunks.iter().zip(b.as_chunks::<4>().0) {
        for l in 0..4 {
            let a = f32::from_le_bytes([c[l * 4], c[l * 4 + 1], c[l * 4 + 2], c[l * 4 + 3]]);
            let bv = bc[l];
            let d = a - bv;
            d_acc[l] += d * d;
            a_acc[l] += a * a;
            b_acc[l] += bv * bv;
        }
    }
    let mut d_sq = (d_acc[0] + d_acc[1]) + (d_acc[2] + d_acc[3]);
    let mut na_sq = (a_acc[0] + a_acc[1]) + (a_acc[2] + a_acc[3]);
    let mut nb_sq = (b_acc[0] + b_acc[1]) + (b_acc[2] + b_acc[3]);
    let done = chunks.len() * 4;
    for i in 0..(rem.len() / 4) {
        let a = read_f32(&bytes[done * 4..], i);
        let bv = b[done + i];
        let d = a - bv;
        d_sq += d * d;
        na_sq += a * a;
        nb_sq += bv * bv;
    }
    (d_sq, na_sq, nb_sq)
}

/// Zero-copy Poincaré ball distance directly on little-endian `f32` bytes and a query slice.
/// Eliminates all heap allocations (`Vec<f32>` / `Vec<f64>`) on the HNSW traversal hot path.
#[inline]
pub fn poincare_f32_bytes(bytes: &[u8], b: &[f32]) -> f64 {
    let (diff_sq_f32, u_norm_sq_f32, v_norm_sq_f32) = norms_and_l2_f32_bytes(bytes, b);
    let diff_sq = f64::from(diff_sq_f32);
    let u_norm_sq = f64::from(u_norm_sq_f32);
    let v_norm_sq = f64::from(v_norm_sq_f32);
    let eps = 1e-6;
    let alpha = (1.0 - u_norm_sq).max(eps);
    let beta = (1.0 - v_norm_sq).max(eps);
    let arg = 1.0 + 2.0 * diff_sq / (alpha * beta);
    arg.max(1.0).acosh()
}

/// Zero-copy Lorentz hyperboloid (Minkowski) distance proxy directly on little-endian `f32` bytes.
///
/// Uses the numerically stable difference identity:
/// `cosh(d) = 1 + 0.5 * (||u_spatial - v_spatial||^2 - (u0 - v0)^2)`
/// which avoids catastrophic cancellation `u0 * v0 - <u_spatial, v_spatial>` at large radii `t`,
/// and reuses the hardware-accelerated `l2_sq_f32_bytes` kernel.
#[inline]
pub fn lorentz_f32_bytes(bytes: &[u8], b: &[f32]) -> f64 {
    lorentz_f32_bytes_thresh(bytes, b, None)
}

/// Zero-copy Lorentz hyperboloid distance proxy with optional early-abandon threshold on `cosh(d)`.
#[inline]
pub fn lorentz_f32_bytes_thresh(bytes: &[u8], b: &[f32], threshold: Option<f64>) -> f64 {
    let n = (bytes.len() / 4).min(b.len());
    if n == 0 {
        return 1.0;
    }
    let u0 = f64::from(read_f32(bytes, 0));
    let v0 = f64::from(b[0]);
    let dt = u0 - v0;
    let dt_sq = dt * dt;
    let sp_thresh = threshold.and_then(|thr| {
        if thr.is_finite() && thr > 1.0 {
            let max_sp = (thr - 1.0) * 2.0 + dt_sq;
            if max_sp < f64::from(f32::MAX) {
                Some(max_sp as f32)
            } else {
                None
            }
        } else {
            None
        }
    });
    let sp = if n > 1 {
        f64::from(l2_sq_f32_bytes(&bytes[4..n * 4], &b[1..n], sp_thresh))
    } else {
        0.0
    };
    1.0 + ((sp - dt_sq) * 0.5).max(0.0)
}

/// Zero-copy **squared** 801D Hybrid (`H^33 x R^768`) distance `d_lor² + ‖Δe‖²` on
/// little-endian `f32` bytes and query slice `b`.
///
/// Ranking by the squared product-space distance is equivalent to ranking by the distance,
/// so the final `sqrt` is deferred to result output, and the Lorentz head uses
/// [`crate::acosh_sq_from_cosh`] (no `sqrt`/`ln` in the near field). `threshold_sq` is in
/// squared units; the cross-manifold early-abandon checks it right after the 33D head.
#[inline]
pub fn hybrid_sq_f32_bytes(bytes: &[u8], b: &[f32], threshold_sq: Option<f64>) -> f64 {
    let n = (bytes.len() / 4).min(b.len());
    if n < 33 {
        return 0.0;
    }
    let cosh_lor = lorentz_f32_bytes_thresh(&bytes[..132], &b[..33], None);
    let d_lor_sq = crate::acosh_sq_from_cosh(cosh_lor);
    if let Some(t) = threshold_sq {
        if d_lor_sq > t {
            return d_lor_sq;
        }
    }
    let euc_thresh = threshold_sq.and_then(|t| {
        let rem = t - d_lor_sq;
        (rem.is_finite() && rem >= 0.0 && rem < f64::from(f32::MAX)).then_some(rem as f32)
    });
    let d_euc = if n > 33 {
        f64::from(l2_sq_f32_bytes_adsampling(
            &bytes[132..n * 4],
            &b[33..n],
            euc_thresh,
            EXACT_EARLY_ABANDON,
        ))
    } else {
        0.0
    };
    d_lor_sq + d_euc.max(0.0)
}

/// Computes `sum_i (a_i * scale - b_i)^2` over little-endian `f32` bytes `a` and slice `b`.
/// Used for SIMD-accelerated Klein chord distance on upper HNSW layers.
#[inline]
pub fn scaled_l2_sq_f32_bytes(bytes: &[u8], scale: f32, b: &[f32]) -> f32 {
    let n = (bytes.len() / 4).min(b.len());
    if n == 0 {
        return 0.0;
    }
    let bytes = &bytes[..n * 4];
    let b = &b[..n];

    #[cfg(all(target_arch = "aarch64", target_endian = "little"))]
    if backend() == SimdBackend::Neon {
        unsafe {
            use std::arch::aarch64::{
                vaddq_f32, vaddvq_f32, vdupq_n_f32, vfmaq_f32, vfmsq_f32, vld1q_f32, vnegq_f32,
            };
            let ap = bytes.as_ptr().cast::<f32>();
            let bp = b.as_ptr();
            let vscale = vdupq_n_f32(scale);
            let mut acc0 = vdupq_n_f32(0.0);
            let mut acc1 = vdupq_n_f32(0.0);
            let mut i = 0usize;
            while i + 8 <= n {
                // vfmsq_f32(b, a, scale) = b - a * scale; squared is identical to (a * scale - b)^2
                let d0 = vfmsq_f32(vld1q_f32(bp.add(i)), vld1q_f32(ap.byte_add(i * 4)), vscale);
                let d1 = vfmsq_f32(
                    vld1q_f32(bp.add(i + 4)),
                    vld1q_f32(ap.byte_add((i + 4) * 4)),
                    vscale,
                );
                let _ = vnegq_f32;
                acc0 = vfmaq_f32(acc0, d0, d0);
                acc1 = vfmaq_f32(acc1, d1, d1);
                i += 8;
            }
            let mut sum = vaddvq_f32(vaddq_f32(acc0, acc1));
            while i < n {
                let d = read_f32(bytes, i) * scale - b[i];
                sum += d * d;
                i += 1;
            }
            return sum;
        }
    }

    #[cfg(all(target_arch = "x86_64", target_endian = "little"))]
    if matches!(backend(), SimdBackend::Avx2 | SimdBackend::Avx512) {
        unsafe {
            use std::arch::x86_64::{
                __m256, _mm256_add_ps, _mm256_castps256_ps128, _mm256_extractf128_ps,
                _mm256_fmadd_ps, _mm256_fmsub_ps, _mm256_loadu_ps, _mm256_set1_ps,
                _mm256_setzero_ps, _mm_add_ps, _mm_add_ss, _mm_cvtss_f32, _mm_movehl_ps,
                _mm_shuffle_ps,
            };
            let ap = bytes.as_ptr().cast::<f32>();
            let bp = b.as_ptr();
            let vscale = _mm256_set1_ps(scale);
            let mut acc0: __m256 = _mm256_setzero_ps();
            let mut acc1: __m256 = _mm256_setzero_ps();
            let mut i = 0usize;
            while i + 16 <= n {
                let d0 = _mm256_fmsub_ps(
                    _mm256_loadu_ps(ap.byte_add(i * 4)),
                    vscale,
                    _mm256_loadu_ps(bp.add(i)),
                );
                let d1 = _mm256_fmsub_ps(
                    _mm256_loadu_ps(ap.byte_add((i + 8) * 4)),
                    vscale,
                    _mm256_loadu_ps(bp.add(i + 8)),
                );
                acc0 = _mm256_fmadd_ps(d0, d0, acc0);
                acc1 = _mm256_fmadd_ps(d1, d1, acc1);
                i += 16;
            }
            let acc = _mm256_add_ps(acc0, acc1);
            let lo = _mm256_castps256_ps128(acc);
            let hi = _mm256_extractf128_ps(acc, 1);
            let s4 = _mm_add_ps(lo, hi);
            let s2 = _mm_add_ps(s4, _mm_movehl_ps(s4, s4));
            let s1 = _mm_add_ss(s2, _mm_shuffle_ps(s2, s2, 0b01));
            let mut sum = _mm_cvtss_f32(s1);
            while i < n {
                let d = read_f32(bytes, i) * scale - b[i];
                sum += d * d;
                i += 1;
            }
            return sum;
        }
    }

    let (chunks, rem) = bytes.as_chunks::<16>();
    let mut acc = [0.0f32; 4];
    for (c, bc) in chunks.iter().zip(b.as_chunks::<4>().0) {
        for l in 0..4 {
            let a = f32::from_le_bytes([c[l * 4], c[l * 4 + 1], c[l * 4 + 2], c[l * 4 + 3]]);
            let d = a * scale - bc[l];
            acc[l] += d * d;
        }
    }
    let mut sum = (acc[0] + acc[1]) + (acc[2] + acc[3]);
    let done = chunks.len() * 4;
    for i in 0..(rem.len() / 4) {
        let d = read_f32(&bytes[done * 4..], i) * scale - b[done + i];
        sum += d * d;
    }
    sum
}

/// Zero-copy Cosine distance (`1.0 - cos_sim`) directly on little-endian `f32` bytes.
/// Handles both unit-normalized and unnormalized vectors in a single pass.
#[inline]
pub fn cosine_f32_bytes(bytes: &[u8], b: &[f32]) -> f64 {
    let (diff_sq, na_sq, nb_sq) = norms_and_l2_f32_bytes(bytes, b);
    let na = f64::from(na_sq);
    let nb = f64::from(nb_sq);
    if na <= 1e-24 || nb <= 1e-24 {
        return 1.0;
    }
    let dot = 0.5 * (na + nb - f64::from(diff_sq));
    let cos = (dot / (na * nb).sqrt()).clamp(-1.0, 1.0);
    1.0 - cos
}

/// Zero-copy Tanimoto / Jaccard continuous distance directly on little-endian `f32` bytes.
#[inline]
pub fn jaccard_f32_bytes(bytes: &[u8], b: &[f32]) -> f64 {
    let (diff_sq, na_sq, nb_sq) = norms_and_l2_f32_bytes(bytes, b);
    let na = f64::from(na_sq);
    let nb = f64::from(nb_sq);
    let dot = 0.5 * (na + nb - f64::from(diff_sq));
    let denom = na + nb - dot;
    if denom <= 1e-24 {
        return 0.0;
    }
    (1.0 - (dot / denom)).clamp(0.0, 2.0)
}

/// Zero-copy Hamming distance (fraction of differing sign/non-zero coordinates) on `f32` bytes.
#[inline]
pub fn hamming_f32_bytes(bytes: &[u8], b: &[f32]) -> f64 {
    let n = (bytes.len() / 4).min(b.len());
    if n == 0 {
        return 0.0;
    }
    let mut diff = 0usize;
    for i in 0..n {
        let a = read_f32(bytes, i);
        let bv = b[i];
        if (a > 0.0) != (bv > 0.0) || (a == 0.0) != (bv == 0.0) {
            diff += 1;
        }
    }
    diff as f64 / n as f64
}
