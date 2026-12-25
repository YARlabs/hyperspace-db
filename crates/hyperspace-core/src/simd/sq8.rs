//! Kernels over 8-bit scalar-quantized codes.

use crate::simd::{backend, SimdBackend};

pub(crate) const SQ8_SCALE_INV: f32 = 1.0 / 127.0;

pub(crate) fn sq8_l2_sq_scalar(bytes: &[u8], b: &[f32]) -> f32 {
    let n = bytes.len().min(b.len());
    let (chunks_a, rem_a) = bytes[..n].as_chunks::<8>();
    let (chunks_b, rem_b) = b[..n].as_chunks::<8>();
    let mut acc = [0.0f32; 8];
    for (ca, cb) in chunks_a.iter().zip(chunks_b.iter()) {
        for l in 0..8 {
            let a = f32::from(ca[l].cast_signed()) * SQ8_SCALE_INV;
            let d = a - cb[l];
            acc[l] += d * d;
        }
    }
    let mut sum = (acc[0] + acc[1]) + (acc[2] + acc[3]) + (acc[4] + acc[5]) + (acc[6] + acc[7]);
    for (&a_u8, &b_f32) in rem_a.iter().zip(rem_b.iter()) {
        let a = f32::from(a_u8.cast_signed()) * SQ8_SCALE_INV;
        let d = a - b_f32;
        sum += d * d;
    }
    sum
}

#[cfg(all(target_arch = "x86_64", target_endian = "little"))]
#[target_feature(enable = "avx512f")]
pub(crate) unsafe fn sq8_l2_sq_avx512(bytes: &[u8], b: &[f32]) -> f32 {
    use std::arch::x86_64::{
        __m128i, _mm512_cvtepi32_ps, _mm512_cvtepi8_epi32, _mm512_fmadd_ps, _mm512_loadu_ps,
        _mm512_mul_ps, _mm512_reduce_add_ps, _mm512_set1_ps, _mm512_setzero_ps, _mm512_sub_ps,
        _mm_loadu_si128,
    };
    let n = bytes.len().min(b.len());
    let ap = bytes.as_ptr();
    let bp = b.as_ptr();
    let v_scale = _mm512_set1_ps(SQ8_SCALE_INV);
    let mut acc0 = _mm512_setzero_ps();
    let mut acc1 = _mm512_setzero_ps();
    let mut i = 0usize;
    while i + 32 <= n {
        let raw0 = _mm_loadu_si128(ap.add(i).cast::<__m128i>());
        let raw1 = _mm_loadu_si128(ap.add(i + 16).cast::<__m128i>());
        let a0 = _mm512_mul_ps(_mm512_cvtepi32_ps(_mm512_cvtepi8_epi32(raw0)), v_scale);
        let a1 = _mm512_mul_ps(_mm512_cvtepi32_ps(_mm512_cvtepi8_epi32(raw1)), v_scale);
        let d0 = _mm512_sub_ps(a0, _mm512_loadu_ps(bp.add(i)));
        let d1 = _mm512_sub_ps(a1, _mm512_loadu_ps(bp.add(i + 16)));
        acc0 = _mm512_fmadd_ps(d0, d0, acc0);
        acc1 = _mm512_fmadd_ps(d1, d1, acc1);
        i += 32;
    }
    if i + 16 <= n {
        let raw = _mm_loadu_si128(ap.add(i).cast::<__m128i>());
        let a = _mm512_mul_ps(_mm512_cvtepi32_ps(_mm512_cvtepi8_epi32(raw)), v_scale);
        let d = _mm512_sub_ps(a, _mm512_loadu_ps(bp.add(i)));
        acc0 = _mm512_fmadd_ps(d, d, acc0);
        i += 16;
    }
    let mut sum = _mm512_reduce_add_ps(acc0) + _mm512_reduce_add_ps(acc1);
    while i < n {
        let a = (f32::from(bytes[i].cast_signed())) * SQ8_SCALE_INV;
        let d = a - b[i];
        sum += d * d;
        i += 1;
    }
    sum
}

#[cfg(all(target_arch = "x86_64", target_endian = "little"))]
#[target_feature(enable = "avx2,fma")]
pub(crate) unsafe fn sq8_l2_sq_avx2(bytes: &[u8], b: &[f32]) -> f32 {
    use std::arch::x86_64::{
        __m128i, __m256, _mm256_add_ps, _mm256_castps256_ps128, _mm256_cvtepi32_ps,
        _mm256_cvtepi8_epi32, _mm256_extractf128_ps, _mm256_fmadd_ps, _mm256_loadu_ps,
        _mm256_mul_ps, _mm256_set1_ps, _mm256_setzero_ps, _mm256_sub_ps, _mm_add_ps, _mm_add_ss,
        _mm_cvtss_f32, _mm_loadl_epi64, _mm_loadu_si128, _mm_movehl_ps, _mm_shuffle_ps,
        _mm_srli_si128,
    };
    let n = bytes.len().min(b.len());
    let ap = bytes.as_ptr();
    let bp = b.as_ptr();
    let v_scale = _mm256_set1_ps(SQ8_SCALE_INV);
    let mut acc0: __m256 = _mm256_setzero_ps();
    let mut acc1: __m256 = _mm256_setzero_ps();
    let mut i = 0usize;
    while i + 16 <= n {
        let raw = _mm_loadu_si128(ap.add(i).cast::<__m128i>());
        let a0 = _mm256_mul_ps(_mm256_cvtepi32_ps(_mm256_cvtepi8_epi32(raw)), v_scale);
        let a1 = _mm256_mul_ps(
            _mm256_cvtepi32_ps(_mm256_cvtepi8_epi32(_mm_srli_si128(raw, 8))),
            v_scale,
        );
        let d0 = _mm256_sub_ps(a0, _mm256_loadu_ps(bp.add(i)));
        let d1 = _mm256_sub_ps(a1, _mm256_loadu_ps(bp.add(i + 8)));
        acc0 = _mm256_fmadd_ps(d0, d0, acc0);
        acc1 = _mm256_fmadd_ps(d1, d1, acc1);
        i += 16;
    }
    if i + 8 <= n {
        let raw = _mm_loadl_epi64(ap.add(i).cast::<__m128i>());
        let a0 = _mm256_mul_ps(_mm256_cvtepi32_ps(_mm256_cvtepi8_epi32(raw)), v_scale);
        let d0 = _mm256_sub_ps(a0, _mm256_loadu_ps(bp.add(i)));
        acc0 = _mm256_fmadd_ps(d0, d0, acc0);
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
        let a = f32::from(bytes[i].cast_signed()) * SQ8_SCALE_INV;
        let d = a - b[i];
        sum += d * d;
        i += 1;
    }
    sum
}

#[cfg(all(target_arch = "aarch64", target_endian = "little"))]
#[target_feature(enable = "neon")]
pub(crate) unsafe fn sq8_l2_sq_neon(bytes: &[u8], b: &[f32]) -> f32 {
    use std::arch::aarch64::{
        vaddq_f32, vaddvq_f32, vcvtq_f32_s32, vdupq_n_f32, vfmaq_f32, vfmsq_f32, vget_high_s16,
        vget_high_s8, vget_low_s16, vget_low_s8, vld1_s8, vld1q_f32, vld1q_s8, vmovl_s16, vmovl_s8,
    };
    let n = bytes.len().min(b.len());
    let ap = bytes.as_ptr().cast::<i8>();
    let bp = b.as_ptr();
    let v_scale = vdupq_n_f32(SQ8_SCALE_INV);
    let mut acc0 = vdupq_n_f32(0.0);
    let mut acc1 = vdupq_n_f32(0.0);
    let mut acc2 = vdupq_n_f32(0.0);
    let mut acc3 = vdupq_n_f32(0.0);
    let mut i = 0usize;
    while i + 16 <= n {
        let raw = vld1q_s8(ap.add(i));
        let s16_lo = vmovl_s8(vget_low_s8(raw));
        let s16_hi = vmovl_s8(vget_high_s8(raw));
        let q0 = vcvtq_f32_s32(vmovl_s16(vget_low_s16(s16_lo)));
        let q1 = vcvtq_f32_s32(vmovl_s16(vget_high_s16(s16_lo)));
        let q2 = vcvtq_f32_s32(vmovl_s16(vget_low_s16(s16_hi)));
        let q3 = vcvtq_f32_s32(vmovl_s16(vget_high_s16(s16_hi)));
        let d0 = vfmsq_f32(vld1q_f32(bp.add(i)), q0, v_scale);
        let d1 = vfmsq_f32(vld1q_f32(bp.add(i + 4)), q1, v_scale);
        let d2 = vfmsq_f32(vld1q_f32(bp.add(i + 8)), q2, v_scale);
        let d3 = vfmsq_f32(vld1q_f32(bp.add(i + 12)), q3, v_scale);
        acc0 = vfmaq_f32(acc0, d0, d0);
        acc1 = vfmaq_f32(acc1, d1, d1);
        acc2 = vfmaq_f32(acc2, d2, d2);
        acc3 = vfmaq_f32(acc3, d3, d3);
        i += 16;
    }
    if i + 8 <= n {
        let raw = vld1_s8(ap.add(i));
        let s16 = vmovl_s8(raw);
        let q0 = vcvtq_f32_s32(vmovl_s16(vget_low_s16(s16)));
        let q1 = vcvtq_f32_s32(vmovl_s16(vget_high_s16(s16)));
        let d0 = vfmsq_f32(vld1q_f32(bp.add(i)), q0, v_scale);
        let d1 = vfmsq_f32(vld1q_f32(bp.add(i + 4)), q1, v_scale);
        acc0 = vfmaq_f32(acc0, d0, d0);
        acc1 = vfmaq_f32(acc1, d1, d1);
        i += 8;
    }
    let mut sum = vaddvq_f32(vaddq_f32(vaddq_f32(acc0, acc1), vaddq_f32(acc2, acc3)));
    while i < n {
        let a = f32::from(bytes[i].cast_signed()) * SQ8_SCALE_INV;
        let d = a - b[i];
        sum += d * d;
        i += 1;
    }
    sum
}

/// Squared Euclidean (L2) distance between SQ8 i8 bytes and a float query slice.
#[inline]
pub fn sq8_l2_sq(bytes: &[u8], b: &[f32]) -> f32 {
    let backend = backend();
    match backend {
        #[cfg(all(target_arch = "x86_64", target_endian = "little"))]
        SimdBackend::Avx512 => unsafe { sq8_l2_sq_avx512(bytes, b) },
        #[cfg(all(target_arch = "x86_64", target_endian = "little"))]
        SimdBackend::Avx2 => unsafe { sq8_l2_sq_avx2(bytes, b) },
        #[cfg(all(target_arch = "aarch64", target_endian = "little"))]
        SimdBackend::Neon => unsafe { sq8_l2_sq_neon(bytes, b) },
        _ => sq8_l2_sq_scalar(bytes, b),
    }
}

pub(crate) fn sq8_scaled_l2_and_norm_sq_scalar(bytes: &[u8], scale: f32, b: &[f32]) -> (f32, f32) {
    let n = bytes.len().min(b.len());
    let (chunks_a, rem_a) = bytes[..n].as_chunks::<4>();
    let (chunks_b, rem_b) = b[..n].as_chunks::<4>();
    let mut d_acc = [0.0f32; 4];
    let mut q_sq_sum: u32 = 0;
    for (ca, cb) in chunks_a.iter().zip(chunks_b.iter()) {
        for l in 0..4 {
            let qi = i32::from(ca[l].cast_signed());
            q_sq_sum += (qi * qi).cast_unsigned();
            let a = (qi as f32) * scale;
            let d = a - cb[l];
            d_acc[l] += d * d;
        }
    }
    let mut d_sum = (d_acc[0] + d_acc[1]) + (d_acc[2] + d_acc[3]);
    for (&a_u8, &b_f32) in rem_a.iter().zip(rem_b.iter()) {
        let qi = i32::from(a_u8.cast_signed());
        q_sq_sum += (qi * qi).cast_unsigned();
        let a = (qi as f32) * scale;
        let d = a - b_f32;
        d_sum += d * d;
    }
    let n_sum = (q_sq_sum as f32) * (scale * scale);
    (d_sum, n_sum)
}

#[cfg(all(target_arch = "aarch64", target_endian = "little"))]
#[target_feature(enable = "neon")]
pub(crate) unsafe fn sq8_scaled_l2_and_norm_sq_neon(
    bytes: &[u8],
    scale: f32,
    b: &[f32],
) -> (f32, f32) {
    use std::arch::aarch64::{
        vaddq_f32, vaddvq_f32, vaddvq_s32, vcvtq_f32_s32, vdupq_n_f32, vdupq_n_s32, vfmaq_f32,
        vfmsq_f32, vget_high_s16, vget_high_s8, vget_low_s16, vget_low_s8, vld1_s8, vld1q_f32,
        vld1q_s8, vmlal_s8, vmovl_s16, vmovl_s8, vmull_s8, vpadalq_s16,
    };
    let n = bytes.len().min(b.len());
    let ap = bytes.as_ptr().cast::<i8>();
    let bp = b.as_ptr();
    let v_scale = vdupq_n_f32(scale);
    let mut acc_d0 = vdupq_n_f32(0.0);
    let mut acc_d1 = vdupq_n_f32(0.0);
    let mut acc_d2 = vdupq_n_f32(0.0);
    let mut acc_d3 = vdupq_n_f32(0.0);
    let mut acc_qsq = vdupq_n_s32(0);
    let mut i = 0usize;
    while i + 16 <= n {
        let raw = vld1q_s8(ap.add(i));
        let lo8 = vget_low_s8(raw);
        let hi8 = vget_high_s8(raw);
        // Integer pipeline: accumulate sum of squares of 16 i8 elements in 2 instructions
        let sq16 = vmlal_s8(vmull_s8(lo8, lo8), hi8, hi8);
        acc_qsq = vpadalq_s16(acc_qsq, sq16);

        let s16_lo = vmovl_s8(lo8);
        let s16_hi = vmovl_s8(hi8);
        let q0 = vcvtq_f32_s32(vmovl_s16(vget_low_s16(s16_lo)));
        let q1 = vcvtq_f32_s32(vmovl_s16(vget_high_s16(s16_lo)));
        let q2 = vcvtq_f32_s32(vmovl_s16(vget_low_s16(s16_hi)));
        let q3 = vcvtq_f32_s32(vmovl_s16(vget_high_s16(s16_hi)));

        // Fused multiply-subtract: d = b - q * scale; d^2 == (q * scale - b)^2
        let d0 = vfmsq_f32(vld1q_f32(bp.add(i)), q0, v_scale);
        let d1 = vfmsq_f32(vld1q_f32(bp.add(i + 4)), q1, v_scale);
        let d2 = vfmsq_f32(vld1q_f32(bp.add(i + 8)), q2, v_scale);
        let d3 = vfmsq_f32(vld1q_f32(bp.add(i + 12)), q3, v_scale);
        acc_d0 = vfmaq_f32(acc_d0, d0, d0);
        acc_d1 = vfmaq_f32(acc_d1, d1, d1);
        acc_d2 = vfmaq_f32(acc_d2, d2, d2);
        acc_d3 = vfmaq_f32(acc_d3, d3, d3);
        i += 16;
    }
    if i + 8 <= n {
        let raw = vld1_s8(ap.add(i));
        acc_qsq = vpadalq_s16(acc_qsq, vmull_s8(raw, raw));
        let s16 = vmovl_s8(raw);
        let q0 = vcvtq_f32_s32(vmovl_s16(vget_low_s16(s16)));
        let q1 = vcvtq_f32_s32(vmovl_s16(vget_high_s16(s16)));
        let d0 = vfmsq_f32(vld1q_f32(bp.add(i)), q0, v_scale);
        let d1 = vfmsq_f32(vld1q_f32(bp.add(i + 4)), q1, v_scale);
        acc_d0 = vfmaq_f32(acc_d0, d0, d0);
        acc_d1 = vfmaq_f32(acc_d1, d1, d1);
        i += 8;
    }
    let mut d_sum = vaddvq_f32(vaddq_f32(
        vaddq_f32(acc_d0, acc_d1),
        vaddq_f32(acc_d2, acc_d3),
    ));
    let mut q_sq_sum = vaddvq_s32(acc_qsq);
    while i < n {
        let qi = i32::from(bytes[i].cast_signed());
        q_sq_sum += qi * qi;
        let a = (qi as f32) * scale;
        let d = a - b[i];
        d_sum += d * d;
        i += 1;
    }
    let n_sum = (q_sq_sum as f32) * (scale * scale);
    (d_sum, n_sum)
}

#[cfg(all(target_arch = "x86_64", target_endian = "little"))]
#[target_feature(enable = "avx2,fma")]
pub(crate) unsafe fn sq8_scaled_l2_and_norm_sq_avx2(
    bytes: &[u8],
    scale: f32,
    b: &[f32],
) -> (f32, f32) {
    use std::arch::x86_64::{
        __m128i, __m256, _mm256_add_ps, _mm256_castps256_ps128, _mm256_cvtepi32_ps,
        _mm256_cvtepi8_epi32, _mm256_extractf128_ps, _mm256_fmadd_ps, _mm256_fmsub_ps,
        _mm256_loadu_ps, _mm256_set1_ps, _mm256_setzero_ps, _mm_add_ps, _mm_add_ss, _mm_cvtss_f32,
        _mm_loadl_epi64, _mm_loadu_si128, _mm_movehl_ps, _mm_shuffle_ps, _mm_srli_si128,
    };
    let n = bytes.len().min(b.len());
    let ap = bytes.as_ptr();
    let bp = b.as_ptr();
    let v_scale = _mm256_set1_ps(scale);
    let mut acc_d0: __m256 = _mm256_setzero_ps();
    let mut acc_d1: __m256 = _mm256_setzero_ps();
    let mut acc_n0: __m256 = _mm256_setzero_ps();
    let mut acc_n1: __m256 = _mm256_setzero_ps();
    let mut i = 0usize;
    while i + 16 <= n {
        let raw = _mm_loadu_si128(ap.add(i).cast::<__m128i>());
        let q0 = _mm256_cvtepi32_ps(_mm256_cvtepi8_epi32(raw));
        let q1 = _mm256_cvtepi32_ps(_mm256_cvtepi8_epi32(_mm_srli_si128(raw, 8)));
        let d0 = _mm256_fmsub_ps(q0, v_scale, _mm256_loadu_ps(bp.add(i)));
        let d1 = _mm256_fmsub_ps(q1, v_scale, _mm256_loadu_ps(bp.add(i + 8)));
        acc_d0 = _mm256_fmadd_ps(d0, d0, acc_d0);
        acc_d1 = _mm256_fmadd_ps(d1, d1, acc_d1);
        acc_n0 = _mm256_fmadd_ps(q0, q0, acc_n0);
        acc_n1 = _mm256_fmadd_ps(q1, q1, acc_n1);
        i += 16;
    }
    if i + 8 <= n {
        let raw = _mm_loadl_epi64(ap.add(i).cast::<__m128i>());
        let q0 = _mm256_cvtepi32_ps(_mm256_cvtepi8_epi32(raw));
        let d0 = _mm256_fmsub_ps(q0, v_scale, _mm256_loadu_ps(bp.add(i)));
        acc_d0 = _mm256_fmadd_ps(d0, d0, acc_d0);
        acc_n0 = _mm256_fmadd_ps(q0, q0, acc_n0);
        i += 8;
    }
    let hsum = |v: __m256| -> f32 {
        let lo = _mm256_castps256_ps128(v);
        let hi = _mm256_extractf128_ps(v, 1);
        let s4 = _mm_add_ps(lo, hi);
        let s2 = _mm_add_ps(s4, _mm_movehl_ps(s4, s4));
        let s1 = _mm_add_ss(s2, _mm_shuffle_ps(s2, s2, 0b01));
        _mm_cvtss_f32(s1)
    };
    let mut d_sum = hsum(_mm256_add_ps(acc_d0, acc_d1));
    let mut q_sq_sum = hsum(_mm256_add_ps(acc_n0, acc_n1));
    while i < n {
        let q = f32::from(bytes[i].cast_signed());
        q_sq_sum += q * q;
        let d = q * scale - b[i];
        d_sum += d * d;
        i += 1;
    }
    (d_sum, q_sq_sum * (scale * scale))
}

/// Simultaneously computes `(sum (a_i * scale - b_i)^2, sum (a_i * scale)^2)` for SQ8 `i8` bytes.
/// Used for exact hyperboloid-constrained Lorentz distance on `ScalarI8` vectors without
/// catastrophic cancellation or time-coordinate quantization drift.
#[inline]
pub fn sq8_scaled_l2_and_norm_sq(bytes: &[u8], scale: f32, b: &[f32]) -> (f32, f32) {
    match backend() {
        #[cfg(all(target_arch = "x86_64", target_endian = "little"))]
        SimdBackend::Avx512 | SimdBackend::Avx2 => unsafe {
            sq8_scaled_l2_and_norm_sq_avx2(bytes, scale, b)
        },
        #[cfg(all(target_arch = "aarch64", target_endian = "little"))]
        SimdBackend::Neon => unsafe { sq8_scaled_l2_and_norm_sq_neon(bytes, scale, b) },
        _ => sq8_scaled_l2_and_norm_sq_scalar(bytes, scale, b),
    }
}

/// Simultaneously computes `(sum (q_i * b_i), sum (q_i^2))` for SQ8 `i8` bytes and `f32` query.
/// Eliminates the per-lane `vfmsq_f32` scale multiplication inside the loop (cutting FP FMA
/// instructions in half) while accumulating exact integer `sum(q_i^2)` in `u32`.
#[inline]
pub fn sq8_dot_and_qsq(bytes: &[u8], b: &[f32]) -> (f32, u32) {
    #[cfg(all(target_arch = "aarch64", target_endian = "little"))]
    {
        if matches!(backend(), SimdBackend::Neon) {
            // SAFETY: aarch64 baseline guarantees NEON.
            return unsafe { sq8_dot_and_qsq_neon(bytes, b) };
        }
    }
    #[cfg(all(target_arch = "x86_64", target_endian = "little"))]
    {
        if matches!(backend(), SimdBackend::Avx512 | SimdBackend::Avx2) {
            // SAFETY: checked runtime feature detection.
            return unsafe { sq8_dot_and_qsq_avx2(bytes, b) };
        }
    }
    let n = bytes.len().min(b.len());
    let (chunks_a, rem_a) = bytes[..n].as_chunks::<4>();
    let (chunks_b, rem_b) = b[..n].as_chunks::<4>();
    let mut dot_acc = [0.0f32; 4];
    let mut q_sq_sum: u32 = 0;
    for (ca, cb) in chunks_a.iter().zip(chunks_b.iter()) {
        for l in 0..4 {
            let qi = i32::from(ca[l].cast_signed());
            q_sq_sum += (qi * qi).cast_unsigned();
            dot_acc[l] += (qi as f32) * cb[l];
        }
    }
    let mut dot_sum = (dot_acc[0] + dot_acc[1]) + (dot_acc[2] + dot_acc[3]);
    for (&a_u8, &b_f32) in rem_a.iter().zip(rem_b.iter()) {
        let qi = i32::from(a_u8.cast_signed());
        q_sq_sum += (qi * qi).cast_unsigned();
        dot_sum += (qi as f32) * b_f32;
    }
    (dot_sum, q_sq_sum)
}

#[cfg(all(target_arch = "aarch64", target_endian = "little"))]
#[target_feature(enable = "neon")]
pub(crate) unsafe fn sq8_dot_and_qsq_neon(bytes: &[u8], b: &[f32]) -> (f32, u32) {
    use std::arch::aarch64::{
        vaddq_f32, vaddvq_f32, vaddvq_s32, vcvtq_f32_s32, vdupq_n_f32, vdupq_n_s32, vfmaq_f32,
        vget_high_s16, vget_high_s8, vget_low_s16, vget_low_s8, vld1_s8, vld1q_f32, vld1q_s8,
        vmlal_s8, vmovl_s16, vmovl_s8, vmull_s8, vpadalq_s16,
    };
    let n = bytes.len().min(b.len());
    let ap = bytes.as_ptr().cast::<i8>();
    let bp = b.as_ptr();
    let mut acc0 = vdupq_n_f32(0.0);
    let mut acc1 = vdupq_n_f32(0.0);
    let mut acc2 = vdupq_n_f32(0.0);
    let mut acc3 = vdupq_n_f32(0.0);
    let mut acc_qsq = vdupq_n_s32(0);
    let mut i = 0usize;
    while i + 16 <= n {
        let raw = vld1q_s8(ap.add(i));
        let lo8 = vget_low_s8(raw);
        let hi8 = vget_high_s8(raw);
        let sq16 = vmlal_s8(vmull_s8(lo8, lo8), hi8, hi8);
        acc_qsq = vpadalq_s16(acc_qsq, sq16);

        let s16_lo = vmovl_s8(lo8);
        let s16_hi = vmovl_s8(hi8);
        let q0 = vcvtq_f32_s32(vmovl_s16(vget_low_s16(s16_lo)));
        let q1 = vcvtq_f32_s32(vmovl_s16(vget_high_s16(s16_lo)));
        let q2 = vcvtq_f32_s32(vmovl_s16(vget_low_s16(s16_hi)));
        let q3 = vcvtq_f32_s32(vmovl_s16(vget_high_s16(s16_hi)));

        acc0 = vfmaq_f32(acc0, q0, vld1q_f32(bp.add(i)));
        acc1 = vfmaq_f32(acc1, q1, vld1q_f32(bp.add(i + 4)));
        acc2 = vfmaq_f32(acc2, q2, vld1q_f32(bp.add(i + 8)));
        acc3 = vfmaq_f32(acc3, q3, vld1q_f32(bp.add(i + 12)));
        i += 16;
    }
    if i + 8 <= n {
        let raw = vld1_s8(ap.add(i));
        acc_qsq = vpadalq_s16(acc_qsq, vmull_s8(raw, raw));
        let s16 = vmovl_s8(raw);
        let q0 = vcvtq_f32_s32(vmovl_s16(vget_low_s16(s16)));
        let q1 = vcvtq_f32_s32(vmovl_s16(vget_high_s16(s16)));
        acc0 = vfmaq_f32(acc0, q0, vld1q_f32(bp.add(i)));
        acc1 = vfmaq_f32(acc1, q1, vld1q_f32(bp.add(i + 4)));
        i += 8;
    }
    let mut dot_sum = vaddvq_f32(vaddq_f32(vaddq_f32(acc0, acc1), vaddq_f32(acc2, acc3)));
    let mut q_sq_sum = vaddvq_s32(acc_qsq).cast_unsigned();
    while i < n {
        let qi = i32::from(bytes[i].cast_signed());
        q_sq_sum += (qi * qi).cast_unsigned();
        dot_sum += (qi as f32) * b[i];
        i += 1;
    }
    (dot_sum, q_sq_sum)
}

#[cfg(all(target_arch = "x86_64", target_endian = "little"))]
#[target_feature(enable = "avx2,fma")]
pub(crate) unsafe fn sq8_dot_and_qsq_avx2(bytes: &[u8], b: &[f32]) -> (f32, u32) {
    use std::arch::x86_64::{
        __m128i, __m256, _mm256_add_ps, _mm256_castps256_ps128, _mm256_cvtepi32_ps,
        _mm256_cvtepi8_epi32, _mm256_extractf128_ps, _mm256_fmadd_ps, _mm256_loadu_ps,
        _mm256_setzero_ps, _mm_add_ps, _mm_add_ss, _mm_cvtss_f32, _mm_loadl_epi64, _mm_loadu_si128,
        _mm_movehl_ps, _mm_shuffle_ps, _mm_srli_si128,
    };
    let n = bytes.len().min(b.len());
    let ap = bytes.as_ptr();
    let bp = b.as_ptr();
    let mut acc_dot0: __m256 = _mm256_setzero_ps();
    let mut acc_dot1: __m256 = _mm256_setzero_ps();
    let mut acc_n0: __m256 = _mm256_setzero_ps();
    let mut acc_n1: __m256 = _mm256_setzero_ps();
    let mut i = 0usize;
    while i + 16 <= n {
        let raw = _mm_loadu_si128(ap.add(i).cast::<__m128i>());
        let q0 = _mm256_cvtepi32_ps(_mm256_cvtepi8_epi32(raw));
        let q1 = _mm256_cvtepi32_ps(_mm256_cvtepi8_epi32(_mm_srli_si128(raw, 8)));
        acc_dot0 = _mm256_fmadd_ps(q0, _mm256_loadu_ps(bp.add(i)), acc_dot0);
        acc_dot1 = _mm256_fmadd_ps(q1, _mm256_loadu_ps(bp.add(i + 8)), acc_dot1);
        acc_n0 = _mm256_fmadd_ps(q0, q0, acc_n0);
        acc_n1 = _mm256_fmadd_ps(q1, q1, acc_n1);
        i += 16;
    }
    if i + 8 <= n {
        let raw = _mm_loadl_epi64(ap.add(i).cast::<__m128i>());
        let q0 = _mm256_cvtepi32_ps(_mm256_cvtepi8_epi32(raw));
        acc_dot0 = _mm256_fmadd_ps(q0, _mm256_loadu_ps(bp.add(i)), acc_dot0);
        acc_n0 = _mm256_fmadd_ps(q0, q0, acc_n0);
        i += 8;
    }
    let hsum = |v: __m256| -> f32 {
        let lo = _mm256_castps256_ps128(v);
        let hi = _mm256_extractf128_ps(v, 1);
        let s4 = _mm_add_ps(lo, hi);
        let s2 = _mm_add_ps(s4, _mm_movehl_ps(s4, s4));
        let s1 = _mm_add_ss(s2, _mm_shuffle_ps(s2, s2, 0b01));
        _mm_cvtss_f32(s1)
    };
    let mut dot_sum = hsum(_mm256_add_ps(acc_dot0, acc_dot1));
    let mut q_sq_sum = (hsum(_mm256_add_ps(acc_n0, acc_n1)) as i32).cast_unsigned();
    while i < n {
        let qi = i32::from(bytes[i].cast_signed());
        q_sq_sum += (qi * qi).cast_unsigned();
        dot_sum += (qi as f32) * b[i];
        i += 1;
    }
    (dot_sum, q_sq_sum)
}

/// Zero-copy Lorentz hyperboloid distance proxy between two `ScalarI8` byte slices in storage.
/// Uses pure integer `i8 -> i32` dot/norm accumulation inside the loop and a single `f64` evaluation at the end.
#[inline]
pub fn sq8_lorentz_bytes_pair(bytes_a: &[u8], bytes_b: &[u8]) -> f64 {
    if bytes_a.len() < 4 || bytes_b.len() < 4 {
        return f64::MAX;
    }
    let off_a = bytes_a.len() - 4;
    let off_b = bytes_b.len() - 4;
    let n = off_a.min(off_b);
    if n <= 1 {
        return 1.0;
    }
    let alpha_a = f32::from_le_bytes(bytes_a[off_a..].try_into().unwrap_or([0; 4]));
    let alpha_b = f32::from_le_bytes(bytes_b[off_b..].try_into().unwrap_or([0; 4]));
    let scale_a = f64::from(alpha_a) * (1.0 / 127.0);
    let scale_b = f64::from(alpha_b) * (1.0 / 127.0);
    let mut dot_ab: i32 = 0;
    let mut qa_sq: u32 = 0;
    let mut qb_sq: u32 = 0;
    for (&ba, &bb) in bytes_a[1..n].iter().zip(bytes_b[1..n].iter()) {
        let qa = i32::from(ba.cast_signed());
        let qb = i32::from(bb.cast_signed());
        dot_ab += qa * qb;
        qa_sq += (qa * qa).cast_unsigned();
        qb_sq += (qb * qb).cast_unsigned();
    }
    let ta = (1.0 + f64::from(qa_sq) * (scale_a * scale_a)).sqrt();
    let tb = (1.0 + f64::from(qb_sq) * (scale_b * scale_b)).sqrt();
    let sp_dot = f64::from(dot_ab) * (scale_a * scale_b);
    (ta * tb - sp_dot).max(1.0)
}

pub(crate) fn sq8_dot_scalar(bytes: &[u8], b: &[f32]) -> f32 {
    let n = bytes.len().min(b.len());
    let (chunks_a, rem_a) = bytes[..n].as_chunks::<8>();
    let (chunks_b, rem_b) = b[..n].as_chunks::<8>();
    let mut acc = [0.0f32; 8];
    for (ca, cb) in chunks_a.iter().zip(chunks_b.iter()) {
        for l in 0..8 {
            let a = f32::from(ca[l].cast_signed());
            acc[l] += a * cb[l];
        }
    }
    let mut sum = (acc[0] + acc[1]) + (acc[2] + acc[3]) + (acc[4] + acc[5]) + (acc[6] + acc[7]);
    for (&a_u8, &b_f32) in rem_a.iter().zip(rem_b.iter()) {
        let a = f32::from(a_u8.cast_signed());
        sum += a * b_f32;
    }
    sum
}

#[cfg(all(target_arch = "x86_64", target_endian = "little"))]
#[target_feature(enable = "avx512f")]
pub(crate) unsafe fn sq8_dot_avx512(bytes: &[u8], b: &[f32]) -> f32 {
    use std::arch::x86_64::{
        __m128i, _mm512_cvtepi32_ps, _mm512_cvtepi8_epi32, _mm512_fmadd_ps, _mm512_loadu_ps,
        _mm512_reduce_add_ps, _mm512_setzero_ps, _mm_loadu_si128,
    };
    let n = bytes.len().min(b.len());
    let ap = bytes.as_ptr();
    let bp = b.as_ptr();
    let mut acc0 = _mm512_setzero_ps();
    let mut acc1 = _mm512_setzero_ps();
    let mut i = 0usize;
    while i + 32 <= n {
        let raw0 = _mm_loadu_si128(ap.add(i).cast::<__m128i>());
        let raw1 = _mm_loadu_si128(ap.add(i + 16).cast::<__m128i>());
        let a0 = _mm512_cvtepi32_ps(_mm512_cvtepi8_epi32(raw0));
        let a1 = _mm512_cvtepi32_ps(_mm512_cvtepi8_epi32(raw1));
        acc0 = _mm512_fmadd_ps(a0, _mm512_loadu_ps(bp.add(i)), acc0);
        acc1 = _mm512_fmadd_ps(a1, _mm512_loadu_ps(bp.add(i + 16)), acc1);
        i += 32;
    }
    if i + 16 <= n {
        let raw = _mm_loadu_si128(ap.add(i).cast::<__m128i>());
        let a = _mm512_cvtepi32_ps(_mm512_cvtepi8_epi32(raw));
        acc0 = _mm512_fmadd_ps(a, _mm512_loadu_ps(bp.add(i)), acc0);
        i += 16;
    }
    let mut sum = _mm512_reduce_add_ps(acc0) + _mm512_reduce_add_ps(acc1);
    while i < n {
        sum += (f32::from(bytes[i].cast_signed())) * b[i];
        i += 1;
    }
    sum
}

#[cfg(all(target_arch = "x86_64", target_endian = "little"))]
#[target_feature(enable = "avx2,fma")]
pub(crate) unsafe fn sq8_dot_avx2(bytes: &[u8], b: &[f32]) -> f32 {
    use std::arch::x86_64::{
        __m128i, __m256, _mm256_add_ps, _mm256_castps256_ps128, _mm256_cvtepi32_ps,
        _mm256_cvtepi8_epi32, _mm256_extractf128_ps, _mm256_fmadd_ps, _mm256_loadu_ps,
        _mm256_setzero_ps, _mm_add_ps, _mm_add_ss, _mm_cvtss_f32, _mm_loadl_epi64, _mm_loadu_si128,
        _mm_movehl_ps, _mm_shuffle_ps, _mm_srli_si128,
    };
    let n = bytes.len().min(b.len());
    let ap = bytes.as_ptr();
    let bp = b.as_ptr();
    let mut acc0: __m256 = _mm256_setzero_ps();
    let mut acc1: __m256 = _mm256_setzero_ps();
    let mut i = 0usize;
    while i + 16 <= n {
        let raw = _mm_loadu_si128(ap.add(i).cast::<__m128i>());
        let a0 = _mm256_cvtepi32_ps(_mm256_cvtepi8_epi32(raw));
        let a1 = _mm256_cvtepi32_ps(_mm256_cvtepi8_epi32(_mm_srli_si128(raw, 8)));
        acc0 = _mm256_fmadd_ps(a0, _mm256_loadu_ps(bp.add(i)), acc0);
        acc1 = _mm256_fmadd_ps(a1, _mm256_loadu_ps(bp.add(i + 8)), acc1);
        i += 16;
    }
    if i + 8 <= n {
        let raw = _mm_loadl_epi64(ap.add(i).cast::<__m128i>());
        let a0 = _mm256_cvtepi32_ps(_mm256_cvtepi8_epi32(raw));
        acc0 = _mm256_fmadd_ps(a0, _mm256_loadu_ps(bp.add(i)), acc0);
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
        sum += f32::from(bytes[i].cast_signed()) * b[i];
        i += 1;
    }
    sum
}

#[cfg(all(target_arch = "aarch64", target_endian = "little"))]
#[target_feature(enable = "neon")]
pub(crate) unsafe fn sq8_dot_neon(bytes: &[u8], b: &[f32]) -> f32 {
    use std::arch::aarch64::{
        vaddq_f32, vaddvq_f32, vcvtq_f32_s32, vdupq_n_f32, vfmaq_f32, vget_high_s16, vget_low_s16,
        vld1_s8, vld1q_f32, vmovl_s16, vmovl_s8,
    };
    let n = bytes.len().min(b.len());
    let ap = bytes.as_ptr();
    let bp = b.as_ptr();
    let mut acc0 = vdupq_n_f32(0.0);
    let mut acc1 = vdupq_n_f32(0.0);
    let mut i = 0usize;
    while i + 8 <= n {
        let raw = vld1_s8(ap.add(i).cast::<i8>());
        let s16 = vmovl_s8(raw);
        let a0 = vcvtq_f32_s32(vmovl_s16(vget_low_s16(s16)));
        let a1 = vcvtq_f32_s32(vmovl_s16(vget_high_s16(s16)));
        acc0 = vfmaq_f32(acc0, a0, vld1q_f32(bp.add(i)));
        acc1 = vfmaq_f32(acc1, a1, vld1q_f32(bp.add(i + 4)));
        i += 8;
    }
    let mut sum = vaddvq_f32(vaddq_f32(acc0, acc1));
    while i < n {
        sum += f32::from(bytes[i].cast_signed()) * b[i];
        i += 1;
    }
    sum
}

/// Dot product between SQ8 i8 bytes and a float query slice.
/// Computes sum of (a[i] as f32 * b[i]).
#[inline]
pub fn sq8_dot(bytes: &[u8], b: &[f32]) -> f32 {
    let backend = backend();
    match backend {
        #[cfg(all(target_arch = "x86_64", target_endian = "little"))]
        SimdBackend::Avx512 => unsafe { sq8_dot_avx512(bytes, b) },
        #[cfg(all(target_arch = "x86_64", target_endian = "little"))]
        SimdBackend::Avx2 => unsafe { sq8_dot_avx2(bytes, b) },
        #[cfg(all(target_arch = "aarch64", target_endian = "little"))]
        SimdBackend::Neon => unsafe { sq8_dot_neon(bytes, b) },
        _ => sq8_dot_scalar(bytes, b),
    }
}

/// A query prepared once for integer SQ8 scoring: int8 codes on the query's own scale
/// (`q_i ≈ codes_i · scale`), zero-padded to a multiple of 16, plus the exact `‖q‖²`.
#[derive(Debug, Clone)]
pub struct Sq8Query {
    pub codes: Vec<i8>,
    pub scale: f32,
    pub norm_sq: f32,
    pub dim: usize,
}

impl Sq8Query {
    #[must_use]
    pub fn new(q: &[f32]) -> Self {
        let dim = q.len();
        let max = q.iter().fold(0.0f32, |m, &x| m.max(x.abs()));
        let scale = if max > 0.0 { max / 127.0 } else { 1.0 };
        let inv = 1.0 / scale;
        let mut codes = vec![0i8; dim.div_ceil(16) * 16];
        for (c, &x) in codes.iter_mut().zip(q) {
            *c = (x * inv).round().clamp(-127.0, 127.0) as i8;
        }
        Self {
            codes,
            scale,
            norm_sq: q.iter().map(|x| x * x).sum(),
            dim,
        }
    }
}

/// `(Σ a_i·b_i, Σ a_i²)` over two int8 slices of equal length (portable reference).
#[must_use]
pub fn i8_dot_and_self_scalar(a: &[i8], b: &[i8]) -> (i32, i32) {
    let mut d = 0i32;
    let mut s = 0i32;
    for (&x, &y) in a.iter().zip(b) {
        d += i32::from(x) * i32::from(y);
        s += i32::from(x) * i32::from(x);
    }
    (d, s)
}

/// NEON `SDOT` (ARMv8.2 dot-product extension, present on every Apple Silicon and Graviton2+):
/// 16 int8 multiply-adds per instruction into int32 lanes.
///
/// # Safety
/// The CPU must support `dotprod`; `a.len() == b.len()` and a multiple of 16.
#[cfg(all(target_arch = "aarch64", target_endian = "little"))]
#[target_feature(enable = "neon,dotprod")]
pub(crate) unsafe fn i8_dot_and_self_sdot(a: &[i8], b: &[i8]) -> (i32, i32) {
    use core::arch::aarch64::{vaddvq_s32, vdupq_n_s32, vld1q_s8};
    let mut acc_d0 = vdupq_n_s32(0);
    let mut acc_d1 = vdupq_n_s32(0);
    let mut acc_s0 = vdupq_n_s32(0);
    let mut acc_s1 = vdupq_n_s32(0);
    let n = a.len();
    let mut i = 0;
    while i + 32 <= n {
        let a0 = vld1q_s8(a.as_ptr().add(i));
        let b0 = vld1q_s8(b.as_ptr().add(i));
        let a1 = vld1q_s8(a.as_ptr().add(i + 16));
        let b1 = vld1q_s8(b.as_ptr().add(i + 16));
        core::arch::asm!(
            "sdot {d0:v}.4s, {a0:v}.16b, {b0:v}.16b",
            "sdot {s0:v}.4s, {a0:v}.16b, {a0:v}.16b",
            "sdot {d1:v}.4s, {a1:v}.16b, {b1:v}.16b",
            "sdot {s1:v}.4s, {a1:v}.16b, {a1:v}.16b",
            d0 = inout(vreg) acc_d0, s0 = inout(vreg) acc_s0,
            d1 = inout(vreg) acc_d1, s1 = inout(vreg) acc_s1,
            a0 = in(vreg) a0, b0 = in(vreg) b0, a1 = in(vreg) a1, b1 = in(vreg) b1,
            options(pure, nomem, nostack),
        );
        i += 32;
    }
    while i + 16 <= n {
        let a0 = vld1q_s8(a.as_ptr().add(i));
        let b0 = vld1q_s8(b.as_ptr().add(i));
        core::arch::asm!(
            "sdot {d0:v}.4s, {a0:v}.16b, {b0:v}.16b",
            "sdot {s0:v}.4s, {a0:v}.16b, {a0:v}.16b",
            d0 = inout(vreg) acc_d0, s0 = inout(vreg) acc_s0,
            a0 = in(vreg) a0, b0 = in(vreg) b0,
            options(pure, nomem, nostack),
        );
        i += 16;
    }
    let (mut d, mut s) = (
        vaddvq_s32(acc_d0) + vaddvq_s32(acc_d1),
        vaddvq_s32(acc_s0) + vaddvq_s32(acc_s1),
    );
    let (td, ts) = i8_dot_and_self_scalar(&a[i..], &b[i..]);
    d += td;
    s += ts;
    (d, s)
}

/// Baseline NEON (no dot-product extension): widening `i8 × i8 → i16` multiplies with
/// pairwise accumulation into int32.
///
/// # Safety
/// `a.len() == b.len()`.
#[cfg(all(target_arch = "aarch64", target_endian = "little"))]
#[target_feature(enable = "neon")]
pub(crate) unsafe fn i8_dot_and_self_neon(a: &[i8], b: &[i8]) -> (i32, i32) {
    use core::arch::aarch64::{
        vaddvq_s32, vdupq_n_s32, vget_high_s8, vget_low_s8, vld1q_s8, vmull_s8, vpadalq_s16,
    };
    let mut acc_d = vdupq_n_s32(0);
    let mut acc_s = vdupq_n_s32(0);
    let n = a.len();
    let mut i = 0;
    while i + 16 <= n {
        let x = vld1q_s8(a.as_ptr().add(i));
        let y = vld1q_s8(b.as_ptr().add(i));
        acc_d = vpadalq_s16(acc_d, vmull_s8(vget_low_s8(x), vget_low_s8(y)));
        acc_d = vpadalq_s16(acc_d, vmull_s8(vget_high_s8(x), vget_high_s8(y)));
        acc_s = vpadalq_s16(acc_s, vmull_s8(vget_low_s8(x), vget_low_s8(x)));
        acc_s = vpadalq_s16(acc_s, vmull_s8(vget_high_s8(x), vget_high_s8(x)));
        i += 16;
    }
    let (mut d, mut s) = (vaddvq_s32(acc_d), vaddvq_s32(acc_s));
    let (td, ts) = i8_dot_and_self_scalar(&a[i..], &b[i..]);
    d += td;
    s += ts;
    (d, s)
}

/// AVX2: sign-extend 16 int8 lanes to int16 and `vpmaddwd` into int32.
///
/// # Safety
/// The CPU must support AVX2; `a.len() == b.len()`.
#[cfg(all(target_arch = "x86_64", target_endian = "little"))]
#[target_feature(enable = "avx2")]
pub(crate) unsafe fn i8_dot_and_self_avx2(a: &[i8], b: &[i8]) -> (i32, i32) {
    use core::arch::x86_64::{
        __m128i, _mm256_add_epi32, _mm256_castsi256_si128, _mm256_cvtepi8_epi16,
        _mm256_extracti128_si256, _mm256_madd_epi16, _mm256_setzero_si256, _mm_add_epi32,
        _mm_cvtsi128_si32, _mm_loadu_si128, _mm_shuffle_epi32,
    };
    let hsum = |v| {
        let lo = _mm256_castsi256_si128(v);
        let hi = _mm256_extracti128_si256::<1>(v);
        let s = _mm_add_epi32(lo, hi);
        let s = _mm_add_epi32(s, _mm_shuffle_epi32::<0b0100_1110>(s));
        let s = _mm_add_epi32(s, _mm_shuffle_epi32::<0b1011_0001>(s));
        _mm_cvtsi128_si32(s)
    };
    let mut acc_d = _mm256_setzero_si256();
    let mut acc_s = _mm256_setzero_si256();
    let n = a.len();
    let mut i = 0;
    while i + 16 <= n {
        let x = _mm256_cvtepi8_epi16(_mm_loadu_si128(a.as_ptr().add(i).cast::<__m128i>()));
        let y = _mm256_cvtepi8_epi16(_mm_loadu_si128(b.as_ptr().add(i).cast::<__m128i>()));
        acc_d = _mm256_add_epi32(acc_d, _mm256_madd_epi16(x, y));
        acc_s = _mm256_add_epi32(acc_s, _mm256_madd_epi16(x, x));
        i += 16;
    }
    let (mut d, mut s) = (hsum(acc_d), hsum(acc_s));
    let (td, ts) = i8_dot_and_self_scalar(&a[i..], &b[i..]);
    d += td;
    s += ts;
    (d, s)
}

/// `(Σ a_i·b_i, Σ a_i²)` for int8 slices with the fastest available instructions.
#[inline]
#[must_use]
pub fn i8_dot_and_self(a: &[i8], b: &[i8]) -> (i32, i32) {
    let n = a.len().min(b.len());
    let (a, b) = (&a[..n], &b[..n]);
    #[cfg(all(target_arch = "aarch64", target_endian = "little"))]
    {
        static DOTPROD: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if *DOTPROD.get_or_init(|| std::arch::is_aarch64_feature_detected!("dotprod")) {
            // SAFETY: feature detected; equal lengths.
            return unsafe { i8_dot_and_self_sdot(a, b) };
        }
        if backend() == SimdBackend::Neon {
            // SAFETY: NEON is mandatory on aarch64; equal lengths.
            return unsafe { i8_dot_and_self_neon(a, b) };
        }
    }
    #[cfg(all(target_arch = "x86_64", target_endian = "little"))]
    {
        if matches!(backend(), SimdBackend::Avx2 | SimdBackend::Avx512) {
            // SAFETY: AVX2 detected by `backend()`; equal lengths.
            return unsafe { i8_dot_and_self_avx2(a, b) };
        }
    }
    i8_dot_and_self_scalar(a, b)
}

/// Squared L2 between two stored per-vector scaled int8 vectors (`codes ‖ alpha` layout,
/// `x_i = code_i · alpha / 127`), computed in integer arithmetic.
#[must_use]
pub fn sq8_scaled_l2_pair(a: &[u8], b: &[u8]) -> f32 {
    if a.len() < 4 || b.len() < 4 {
        return f32::MAX;
    }
    let (sa, sb) = (a.len() - 4, b.len() - 4);
    let alpha_a = f32::from_le_bytes(a[sa..].try_into().unwrap_or([0; 4]));
    let alpha_b = f32::from_le_bytes(b[sb..].try_into().unwrap_or([0; 4]));
    let n = sa.min(sb);
    // SAFETY: i8 and u8 have identical size and alignment.
    let ca: &[i8] = unsafe { std::slice::from_raw_parts(a.as_ptr().cast::<i8>(), n) };
    let cb: &[i8] = unsafe { std::slice::from_raw_parts(b.as_ptr().cast::<i8>(), n) };
    let (dot, aa) = i8_dot_and_self(ca, cb);
    let (_, bb) = i8_dot_and_self(cb, cb);
    let (x, y) = (alpha_a / 127.0, alpha_b / 127.0);
    (x * x * aa as f32 + y * y * bb as f32 - 2.0 * x * y * dot as f32).max(0.0)
}

/// Squared L2 between a per-vector-scaled SQ8 code (`x_i ≈ code_i · alpha / 127`) and a
/// prepared query: `sx²·Σc² − 2·sx·sq·Σc·q + ‖q‖²`, all products in integer SIMD.
#[inline]
#[must_use]
pub fn sq8_scaled_l2_int(code: &[u8], alpha: f32, q: &Sq8Query) -> f32 {
    let n = code.len().min(q.dim);
    // SAFETY: i8 and u8 have identical size and alignment.
    let c: &[i8] = unsafe { std::slice::from_raw_parts(code.as_ptr().cast::<i8>(), n) };
    let (dot, self_sq) = i8_dot_and_self(c, &q.codes[..n]);
    let sx = alpha / 127.0;
    (sx * sx * self_sq as f32 - 2.0 * sx * q.scale * dot as f32 + q.norm_sq).max(0.0)
}
