//! Distance metrics.

use crate::vector::{BinaryHyperVector, HyperVector, QuantizedHyperVector};
use crate::{hybrid, wasserstein};
use hybrid::HybridMetric;

/// Metric abstraction for distance calculation
pub struct PoincareMetric;

pub struct EuclideanMetric;

pub struct LorentzMetric;

pub trait Metric: Send + Sync + 'static {
    fn name() -> &'static str;
    fn distance(a: &[f64], b: &[f64]) -> f64;

    // Default valid verification: ensure all dimensions are finite
    fn validate(vector: &[f64]) -> Result<(), String> {
        for &val in vector {
            if !val.is_finite() {
                return Err(format!(
                    "Vector contains non-finite values (NaN/Inf) for metric: {}",
                    Self::name()
                ));
            }
        }
        Ok(())
    }

    fn distance_quantized(a: &QuantizedHyperVector, b: &HyperVector) -> f64;
    fn distance_binary(a: &BinaryHyperVector, b: &HyperVector) -> f64;

    /// Extrapolates the trajectory using metric-specific geometry (e.g. Koopman/Riemannian tangent projection).
    /// Default returns an error if the metric doesn't support momentum traversal.
    fn extrapolate_momentum(past: &[f64], current: &[f64], steps: f64) -> Result<Vec<f64>, String> {
        let _ = (past, current, steps);
        Err(format!(
            "Momentum extrapolation not supported for metric: {}",
            Self::name()
        ))
    }
}

/// Numerically stable `acosh(cosh_d)` using a fast 4-term Puiseux polynomial for small `x = cosh_d - 1`
/// and `ln_1p(x + sqrt(x * (x + 2)))` for larger `x`.
/// Avoids catastrophic precision loss when `cosh_d` is close to `1.0` and skips transcendental `ln_1p`
/// for short hyperbolic distances.
#[inline(always)]
pub fn acosh_from_cosh(cosh_d: f64) -> f64 {
    let x = (cosh_d - 1.0).max(0.0);
    if x < 0.0625 {
        let s = (2.0 * x).sqrt();
        s * x.mul_add(
            x.mul_add(x.mul_add(-5.0 / 896.0, 3.0 / 160.0), -1.0 / 12.0),
            1.0,
        )
    } else {
        (x + (x * (x + 2.0)).sqrt()).ln_1p()
    }
}

/// Squared hyperbolic distance `acosh(cosh_d)²` without `sqrt` or `ln` in the near field.
///
/// For `x = cosh_d − 1 < 0.1` uses the Taylor series
/// `acosh²(1 + x) = 2x − x²/3 + 4x³/45 − x⁴/35 + 16x⁵/1575 − 8x⁶/2079` (rel. error < 1e-9);
/// otherwise falls back to `ln_1p(x + sqrt(x(x + 2)))²`. Used by product-space (hybrid)
/// metrics that only need `d_lor²` for ranking.
#[inline(always)]
pub fn acosh_sq_from_cosh(cosh_d: f64) -> f64 {
    let x = (cosh_d - 1.0).max(0.0);
    if x < 0.1 {
        x * x.mul_add(
            x.mul_add(
                x.mul_add(
                    x.mul_add(x.mul_add(-8.0 / 2079.0, 16.0 / 1575.0), -1.0 / 35.0),
                    4.0 / 45.0,
                ),
                -1.0 / 3.0,
            ),
            2.0,
        )
    } else {
        let d = (x + (x * (x + 2.0)).sqrt()).ln_1p();
        d * d
    }
}

impl PoincareMetric {
    /// Monotonic `cosh(d)` proxy (`>= 1.0`) for Poincaré ball distance.
    #[inline(always)]
    #[allow(clippy::chunks_exact_to_as_chunks)]
    pub fn cosh_distance(a: &[f64], b: &[f64]) -> f64 {
        const LANES: usize = 4;
        let n = a.len().min(b.len());
        let mut acc_u = [0.0; LANES];
        let mut acc_v = [0.0; LANES];
        let mut acc_d = [0.0; LANES];
        let chunks_a = a[..n].chunks_exact(LANES);
        let chunks_b = b[..n].chunks_exact(LANES);
        let rem_a = chunks_a.remainder();
        let rem_b = chunks_b.remainder();

        for (ca, cb) in chunks_a.zip(chunks_b) {
            for l in 0..LANES {
                let u = ca[l];
                let v = cb[l];
                acc_u[l] += u * u;
                acc_v[l] += v * v;
                let diff = u - v;
                acc_d[l] += diff * diff;
            }
        }
        let mut norm_u_sq = acc_u[0] + acc_u[1] + acc_u[2] + acc_u[3];
        let mut norm_v_sq = acc_v[0] + acc_v[1] + acc_v[2] + acc_v[3];
        let mut diff_sq = acc_d[0] + acc_d[1] + acc_d[2] + acc_d[3];
        for (&u, &v) in rem_a.iter().zip(rem_b.iter()) {
            norm_u_sq += u * u;
            norm_v_sq += v * v;
            let diff = u - v;
            diff_sq += diff * diff;
        }

        let denom = (1.0 - norm_u_sq) * (1.0 - norm_v_sq);
        1.0 + 2.0 * diff_sq / denom.max(1e-9)
    }
}

impl Metric for PoincareMetric {
    fn name() -> &'static str {
        "poincare"
    }

    #[inline(always)]
    fn distance(a: &[f64], b: &[f64]) -> f64 {
        acosh_from_cosh(Self::cosh_distance(a, b))
    }

    fn validate(vector: &[f64]) -> Result<(), String> {
        for &val in vector {
            if !val.is_finite() {
                return Err("Poincaré vector contains non-finite values (NaN/Inf)".to_string());
            }
        }
        let sq_norm: f64 = vector.iter().map(|&x| x * x).sum();
        if sq_norm >= 1.0 - 1e-9 {
            return Err("Vector must be strictly inside the Poincaré ball".to_string());
        }
        Ok(())
    }

    fn distance_quantized(a: &QuantizedHyperVector, b: &HyperVector) -> f64 {
        a.poincare_distance_sq_to_float(b)
    }

    fn distance_binary(a: &BinaryHyperVector, b: &HyperVector) -> f64 {
        a.poincare_distance_sq_to_float(b)
    }

    fn extrapolate_momentum(past: &[f64], current: &[f64], steps: f64) -> Result<Vec<f64>, String> {
        let c = 1.0;
        let mut x2 = 0.0;
        let mut y2 = 0.0;
        let mut xy = 0.0;
        for i in 0..past.len() {
            x2 += past[i] * past[i];
            y2 += current[i] * current[i];
            xy += past[i] * current[i];
        }

        let num_left = 1.0 + 2.0 * c * xy + c * y2;
        let num_right = 1.0 - c * x2;
        let den = 1.0 + 2.0 * c * xy + c * c * x2 * y2;
        if den.abs() < 1e-15 {
            return Err("Mobius addition denominator too small".into());
        }

        let mut delta = vec![0.0; past.len()];
        let mut delta_norm_sq = 0.0;
        for i in 0..past.len() {
            delta[i] = (num_left * (-past[i]) + num_right * current[i]) / den;
            delta_norm_sq += delta[i] * delta[i];
        }
        let delta_norm = delta_norm_sq.sqrt();
        if delta_norm < 1e-15 {
            return Ok(current.to_vec());
        }

        let lambda_x = 2.0 / (1.0 - c * x2).max(1e-15);
        let arg = (c.sqrt() * delta_norm).min(1.0 - 1e-15);
        let factor = (2.0 / (lambda_x * c.sqrt())) * arg.atanh();

        let mut velocity_at_past = vec![0.0; past.len()];
        for i in 0..past.len() {
            velocity_at_past[i] = factor * delta[i] / delta_norm;
        }

        // Simplified extrapolation (Euler step mapped back)
        let mut step = vec![0.0; past.len()];
        let mut v_norm_sq = 0.0;
        for i in 0..past.len() {
            step[i] = velocity_at_past[i] * steps;
            v_norm_sq += step[i] * step[i];
        }
        let v_norm = v_norm_sq.sqrt();
        if v_norm < 1e-15 {
            return Ok(current.to_vec());
        }

        let cx2 = current.iter().map(|&x| x * x).sum::<f64>();
        let lambda_c = 2.0 / (1.0 - c * cx2).max(1e-15);
        let scale = (c.sqrt() * lambda_c * v_norm / 2.0).tanh() / (c.sqrt() * v_norm);

        let mut applied_step = vec![0.0; past.len()];
        for i in 0..past.len() {
            applied_step[i] = scale * step[i];
        }

        let mut as_x2 = 0.0;
        let mut cx_as = 0.0;
        for i in 0..past.len() {
            as_x2 += applied_step[i] * applied_step[i];
            cx_as += current[i] * applied_step[i];
        }
        let num_left2 = 1.0 + 2.0 * c * cx_as + c * as_x2;
        let num_right2 = 1.0 - c * cx2;
        let den2 = 1.0 + 2.0 * c * cx_as + c * c * cx2 * as_x2;

        if den2.abs() < 1e-15 {
            return Err("Mobius addition denominator too small".into());
        }

        let mut result = vec![0.0; past.len()];
        for i in 0..past.len() {
            result[i] = (num_left2 * current[i] + num_right2 * applied_step[i]) / den2;
        }
        Ok(result)
    }
}

/// Default tolerance for the Lorentz hyperboloid membership check
/// (`|-t^2 + |x|^2 + 1|`). Preserves historical strict behaviour.
pub const LORENTZ_VALIDATE_DEFAULT_TOL: f64 = 1e-6;

/// Effective Lorentz validation tolerance, read once from the environment.
///
/// Externally-produced embeddings and quantization round-trips can land
/// slightly off the ideal hyperboloid. `distance` already tolerates this via
/// its acosh domain clamp `(-inner_prod).max(1.0 + 1e-12)`, but `validate`
/// historically rejected anything past `1e-6`. Operators ingesting such
/// vectors can relax the check by setting `HS_LORENTZ_VALIDATE_TOL` (e.g.
/// `0.1`). Invalid or non-positive values fall back to the strict default, so
/// existing deployments are unaffected.
pub fn lorentz_validate_tolerance() -> f64 {
    use std::sync::OnceLock;
    static TOL: OnceLock<f64> = OnceLock::new();
    *TOL.get_or_init(|| {
        std::env::var("HS_LORENTZ_VALIDATE_TOL")
            .ok()
            .and_then(|s| s.trim().parse::<f64>().ok())
            .filter(|v| v.is_finite() && *v > 0.0)
            .unwrap_or(LORENTZ_VALIDATE_DEFAULT_TOL)
    })
}

impl LorentzMetric {
    /// Hyperboloid membership check with an explicit tolerance.
    ///
    /// Kept separate from the env-driven `validate` so the geometry can be
    /// tested deterministically without touching process environment.
    pub fn validate_with_tolerance(vector: &[f64], tolerance: f64) -> Result<(), String> {
        if !vector.iter().all(|v| v.is_finite()) {
            return Err("Lorentz vector contains non-finite values".to_string());
        }
        if vector[0] <= 0.0 {
            return Err("Lorentz vector must be on the upper sheet (t > 0)".to_string());
        }

        let mut spatial_sq = 0.0_f64;
        for i in 1..vector.len() {
            spatial_sq += vector[i] * vector[i];
        }
        let minkowski_norm = -vector[0] * vector[0] + spatial_sq;
        if (minkowski_norm + 1.0).abs() > tolerance {
            return Err(format!(
                "Lorentz vector is not on unit hyperboloid: -t^2+|x|^2={minkowski_norm}, expected -1"
            ));
        }
        Ok(())
    }
    /// Monotonic `cosh(d)` proxy (`>= 1.0`) for Lorentz hyperboloid distance using
    /// the difference identity `1 + 0.5 * (||dx||^2 - dt^2)`.
    #[inline(always)]
    pub fn cosh_distance(a: &[f64], b: &[f64]) -> f64 {
        debug_assert!(
            a.len() >= 2,
            "Lorentz metric requires at least 2 dimensions"
        );
        let n = a.len().min(b.len());
        if n == 0 {
            return 1.0;
        }
        let dt = a[0] - b[0];
        let mut sp = 0.0;
        if n > 1 {
            let mut acc = [0.0; 4];
            let (chunks_a, rem_a) = a[1..n].as_chunks::<4>();
            let (chunks_b, rem_b) = b[1..n].as_chunks::<4>();

            for (ca, cb) in chunks_a.iter().zip(chunks_b.iter()) {
                for l in 0..4 {
                    let d = ca[l] - cb[l];
                    acc[l] += d * d;
                }
            }
            sp += (acc[0] + acc[1]) + (acc[2] + acc[3]);
            for (&va, &vb) in rem_a.iter().zip(rem_b.iter()) {
                let d = va - vb;
                sp += d * d;
            }
        }
        1.0 + ((sp - dt * dt) * 0.5).max(0.0)
    }
}

impl Metric for LorentzMetric {
    fn name() -> &'static str {
        "lorentz"
    }

    #[inline(always)]
    fn distance(a: &[f64], b: &[f64]) -> f64 {
        acosh_from_cosh(Self::cosh_distance(a, b))
    }

    fn validate(vector: &[f64]) -> Result<(), String> {
        Self::validate_with_tolerance(vector, lorentz_validate_tolerance())
    }

    fn distance_quantized(a: &QuantizedHyperVector, b: &HyperVector) -> f64 {
        a.lorentz_distance_to_float(b)
    }

    fn distance_binary(_a: &BinaryHyperVector, _b: &HyperVector) -> f64 {
        panic!("Binary quantization is not supported for the Lorentz model.");
    }

    fn extrapolate_momentum(past: &[f64], current: &[f64], steps: f64) -> Result<Vec<f64>, String> {
        // 1. Convert Lorentz to Poincare
        let to_poincare = |v: &[f64]| {
            let t = v[0];
            let mut p = vec![0.0; v.len() - 1];
            let factor = 1.0 / (t + 1.0);
            for i in 0..p.len() {
                p[i] = v[i + 1] * factor;
            }
            p
        };

        let p_past = to_poincare(past);
        let p_current = to_poincare(current);

        // 2. Extrapolate in Poincare ball
        let p_next = PoincareMetric::extrapolate_momentum(&p_past, &p_current, steps)?;

        // 3. Convert back to Lorentz
        let mut p_norm_sq = 0.0;
        for &val in &p_next {
            p_norm_sq += val * val;
        }
        let den = (1.0 - p_norm_sq).max(1e-15);
        let mut result = vec![0.0; past.len()];
        result[0] = (1.0 + p_norm_sq) / den;
        let factor = 2.0 / den;
        for i in 0..p_next.len() {
            result[i + 1] = p_next[i] * factor;
        }
        Ok(result)
    }
}

impl Metric for EuclideanMetric {
    fn name() -> &'static str {
        "l2"
    }

    #[cfg(all(feature = "nightly-simd", has_nightly))]
    #[inline(always)]
    fn distance(a: &[f64], b: &[f64]) -> f64 {
        use std::simd::num::SimdFloat;
        use std::simd::{f32x4, f64x4};

        let mut sum = f32x4::splat(0.0);
        let mut i = 0;
        let n = a.len();

        while i + 8 <= n {
            let a_f64_1 = f64x4::from_slice(&a[i..i + 4]);
            let a_f64_2 = f64x4::from_slice(&a[i + 4..i + 8]);
            let b_f64_1 = f64x4::from_slice(&b[i..i + 4]);
            let b_f64_2 = f64x4::from_slice(&b[i + 4..i + 8]);

            let va1: f32x4 = a_f64_1.cast();
            let va2: f32x4 = a_f64_2.cast();
            let vb1: f32x4 = b_f64_1.cast();
            let vb2: f32x4 = b_f64_2.cast();

            let diff1 = va1 - vb1;
            let diff2 = va2 - vb2;

            sum += diff1 * diff1 + diff2 * diff2;
            i += 8;
        }

        while i + 4 <= n {
            let a_f64 = f64x4::from_slice(&a[i..i + 4]);
            let b_f64 = f64x4::from_slice(&b[i..i + 4]);

            let va: f32x4 = a_f64.cast();
            let vb: f32x4 = b_f64.cast();

            let diff = va - vb;
            sum += diff * diff;
            i += 4;
        }

        let mut total = sum.reduce_sum() as f64;

        while i < n {
            let diff = (a[i] as f32) - (b[i] as f32);
            total += (diff * diff) as f64;
            i += 1;
        }
        total
    }

    #[cfg(not(all(feature = "nightly-simd", has_nightly)))]
    #[inline(always)]
    #[allow(clippy::chunks_exact_to_as_chunks)]
    fn distance(a: &[f64], b: &[f64]) -> f64 {
        const LANES: usize = 8;
        let n = a.len().min(b.len());
        let mut acc = [0.0_f32; LANES];
        let chunks_a = a[..n].chunks_exact(LANES);
        let chunks_b = b[..n].chunks_exact(LANES);
        let rem_a = chunks_a.remainder();
        let rem_b = chunks_b.remainder();

        for (ca, cb) in chunks_a.zip(chunks_b) {
            for l in 0..LANES {
                let diff = (ca[l] as f32) - (cb[l] as f32);
                acc[l] += diff * diff;
            }
        }
        let mut sum = 0.0_f32;
        for l in 0..LANES {
            sum += acc[l];
        }
        for (x, y) in rem_a.iter().zip(rem_b.iter()) {
            let diff = (*x as f32) - (*y as f32);
            sum += diff * diff;
        }
        f64::from(sum)
    }

    #[cfg(all(feature = "nightly-simd", has_nightly))]
    fn distance_quantized(a: &QuantizedHyperVector, b: &HyperVector) -> f64 {
        use std::simd::num::{SimdFloat, SimdInt};
        use std::simd::{f32x4, f64x4, i8x4};

        const SCALE_INV: f32 = 1.0 / 127.0;
        let scale_vec = f32x4::splat(SCALE_INV);

        let mut sum = f32x4::splat(0.0);
        let mut i = 0;
        let n = a.coords.len();

        while i + 8 <= n {
            let a_chunk1 = i8x4::from_slice(&a.coords[i..i + 4]);
            let a_chunk2 = i8x4::from_slice(&a.coords[i + 4..i + 8]);

            let b_f64_1 = f64x4::from_slice(&b.coords[i..i + 4]);
            let b_f64_2 = f64x4::from_slice(&b.coords[i + 4..i + 8]);

            let b_chunk1: f32x4 = b_f64_1.cast();
            let b_chunk2: f32x4 = b_f64_2.cast();

            let a_f32_1: f32x4 = a_chunk1.cast();
            let a_f32_2: f32x4 = a_chunk2.cast();

            let diff1 = a_f32_1 * scale_vec - b_chunk1;
            let diff2 = a_f32_2 * scale_vec - b_chunk2;

            sum += diff1 * diff1 + diff2 * diff2;
            i += 8;
        }

        while i + 4 <= n {
            let a_chunk = i8x4::from_slice(&a.coords[i..i + 4]);
            let b_f64 = f64x4::from_slice(&b.coords[i..i + 4]);
            let b_chunk: f32x4 = b_f64.cast();
            let a_f32: f32x4 = a_chunk.cast();
            let diff = a_f32 * scale_vec - b_chunk;
            sum += diff * diff;
            i += 4;
        }

        let mut total_sum = sum.reduce_sum() as f64;

        while i < n {
            let a_val = f32::from(a.coords[i]) * SCALE_INV;
            let diff = a_val - (b.coords[i] as f32);
            total_sum += (diff * diff) as f64;
            i += 1;
        }

        total_sum
    }

    #[cfg(not(all(feature = "nightly-simd", has_nightly)))]
    #[allow(clippy::chunks_exact_to_as_chunks)]
    fn distance_quantized(a: &QuantizedHyperVector, b: &HyperVector) -> f64 {
        const SCALE_INV: f64 = 1.0 / 127.0;
        const LANES: usize = 8;
        let n = a.coords.len().min(b.coords.len());
        let mut acc = [0.0_f64; LANES];
        let chunks_a = a.coords[..n].chunks_exact(LANES);
        let chunks_b = b.coords[..n].chunks_exact(LANES);
        let rem_a = chunks_a.remainder();
        let rem_b = chunks_b.remainder();

        for (ca, cb) in chunks_a.zip(chunks_b) {
            for l in 0..LANES {
                let a_val = f64::from(ca[l]) * SCALE_INV;
                let diff = a_val - cb[l];
                acc[l] += diff * diff;
            }
        }
        let mut sum = 0.0_f64;
        for l in 0..LANES {
            sum += acc[l];
        }
        for (x, y) in rem_a.iter().zip(rem_b.iter()) {
            let a_val = f64::from(*x) * SCALE_INV;
            let diff = a_val - *y;
            sum += diff * diff;
        }
        sum
    }

    fn distance_binary(a: &BinaryHyperVector, b: &HyperVector) -> f64 {
        a.adc_distance_to_float(b)
    }

    fn extrapolate_momentum(past: &[f64], current: &[f64], steps: f64) -> Result<Vec<f64>, String> {
        let mut result = vec![0.0; past.len()];
        for i in 0..past.len() {
            let tangent = current[i] - past[i];
            result[i] = current[i] + steps * tangent;
        }
        Ok(result)
    }
}

pub struct CosineMetric;

impl Metric for CosineMetric {
    fn name() -> &'static str {
        "cosine"
    }

    #[inline(always)]
    fn distance(a: &[f64], b: &[f64]) -> f64 {
        <EuclideanMetric as Metric>::distance(a, b)
    }

    #[cfg(all(feature = "nightly-simd", has_nightly))]
    fn distance_quantized(a: &QuantizedHyperVector, b: &HyperVector) -> f64 {
        EuclideanMetric::distance_quantized(a, b)
    }

    #[cfg(not(all(feature = "nightly-simd", has_nightly)))]
    fn distance_quantized(a: &QuantizedHyperVector, b: &HyperVector) -> f64 {
        EuclideanMetric::distance_quantized(a, b)
    }

    fn distance_binary(a: &BinaryHyperVector, b: &HyperVector) -> f64 {
        a.adc_distance_to_float(b)
    }

    fn extrapolate_momentum(past: &[f64], current: &[f64], steps: f64) -> Result<Vec<f64>, String> {
        // Cosine momentum is similar to Euclidean but conceptually on a sphere.
        // For simplicity, we use linear extrapolation.
        EuclideanMetric::extrapolate_momentum(past, current, steps)
    }
}

/// Inner Product (Dot Product) metric (`1.0 - a · b`), monotonically equivalent to `-a · b`
/// and equal to `0.0` for identical unit vectors.
pub struct DotProductMetric;

impl Metric for DotProductMetric {
    fn name() -> &'static str {
        "dot"
    }

    #[inline(always)]
    fn distance(a: &[f64], b: &[f64]) -> f64 {
        let n = a.len().min(b.len());
        let (chunks_a, rem_a) = a[..n].as_chunks::<4>();
        let (chunks_b, rem_b) = b[..n].as_chunks::<4>();
        let mut acc = [0.0_f64; 4];
        for (ca, cb) in chunks_a.iter().zip(chunks_b.iter()) {
            for l in 0..4 {
                acc[l] += ca[l] * cb[l];
            }
        }
        let mut dot = (acc[0] + acc[1]) + (acc[2] + acc[3]);
        for (&x, &y) in rem_a.iter().zip(rem_b.iter()) {
            dot += x * y;
        }
        1.0 - dot
    }

    fn distance_quantized(a: &QuantizedHyperVector, b: &HyperVector) -> f64 {
        const SCALE_INV: f64 = 1.0 / 127.0;
        let n = a.coords.len().min(b.coords.len());
        let mut dot = 0.0_f64;
        for i in 0..n {
            dot += (f64::from(a.coords[i]) * SCALE_INV) * b.coords[i];
        }
        1.0 - dot
    }

    fn distance_binary(a: &BinaryHyperVector, b: &HyperVector) -> f64 {
        a.adc_distance_to_float(b)
    }

    fn extrapolate_momentum(past: &[f64], current: &[f64], steps: f64) -> Result<Vec<f64>, String> {
        EuclideanMetric::extrapolate_momentum(past, current, steps)
    }
}

/// Manhattan / Taxicab ($L_1$) metric: $\sum_i |a_i - b_i|$.
pub struct ManhattanMetric;

impl Metric for ManhattanMetric {
    fn name() -> &'static str {
        "l1"
    }

    #[inline(always)]
    fn distance(a: &[f64], b: &[f64]) -> f64 {
        let n = a.len().min(b.len());
        let (chunks_a, rem_a) = a[..n].as_chunks::<4>();
        let (chunks_b, rem_b) = b[..n].as_chunks::<4>();
        let mut acc = [0.0_f64; 4];
        for (ca, cb) in chunks_a.iter().zip(chunks_b.iter()) {
            for l in 0..4 {
                acc[l] += (ca[l] - cb[l]).abs();
            }
        }
        let mut sum = (acc[0] + acc[1]) + (acc[2] + acc[3]);
        for (&x, &y) in rem_a.iter().zip(rem_b.iter()) {
            sum += (x - y).abs();
        }
        sum
    }

    fn distance_quantized(a: &QuantizedHyperVector, b: &HyperVector) -> f64 {
        const SCALE_INV: f64 = 1.0 / 127.0;
        let n = a.coords.len().min(b.coords.len());
        let mut sum = 0.0_f64;
        for i in 0..n {
            sum += (f64::from(a.coords[i]) * SCALE_INV - b.coords[i]).abs();
        }
        sum
    }

    fn distance_binary(a: &BinaryHyperVector, b: &HyperVector) -> f64 {
        a.adc_distance_to_float(b)
    }

    fn extrapolate_momentum(past: &[f64], current: &[f64], steps: f64) -> Result<Vec<f64>, String> {
        EuclideanMetric::extrapolate_momentum(past, current, steps)
    }
}

/// Chebyshev ($L_\infty$) metric: $\max_i |a_i - b_i|$.
pub struct ChebyshevMetric;

impl Metric for ChebyshevMetric {
    fn name() -> &'static str {
        "linf"
    }

    #[inline(always)]
    fn distance(a: &[f64], b: &[f64]) -> f64 {
        let n = a.len().min(b.len());
        let mut max_diff = 0.0_f64;
        for i in 0..n {
            let d = (a[i] - b[i]).abs();
            if d > max_diff {
                max_diff = d;
            }
        }
        max_diff
    }

    fn distance_quantized(a: &QuantizedHyperVector, b: &HyperVector) -> f64 {
        const SCALE_INV: f64 = 1.0 / 127.0;
        let n = a.coords.len().min(b.coords.len());
        let mut max_diff = 0.0_f64;
        for i in 0..n {
            let d = (f64::from(a.coords[i]) * SCALE_INV - b.coords[i]).abs();
            if d > max_diff {
                max_diff = d;
            }
        }
        max_diff
    }

    fn distance_binary(a: &BinaryHyperVector, b: &HyperVector) -> f64 {
        a.adc_distance_to_float(b)
    }

    fn extrapolate_momentum(past: &[f64], current: &[f64], steps: f64) -> Result<Vec<f64>, String> {
        EuclideanMetric::extrapolate_momentum(past, current, steps)
    }
}

/// Geodesic Angular distance on the unit hypersphere: $\arccos(\cos(a, b)) / \pi \in [0, 1]$.
/// Unlike raw Cosine distance, Angular distance satisfies the strict triangle inequality.
pub struct AngularMetric;

impl Metric for AngularMetric {
    fn name() -> &'static str {
        "angular"
    }

    #[inline(always)]
    fn distance(a: &[f64], b: &[f64]) -> f64 {
        let n = a.len().min(b.len());
        let mut dot = 0.0_f64;
        let mut na = 0.0_f64;
        let mut nb = 0.0_f64;
        for i in 0..n {
            let x = a[i];
            let y = b[i];
            dot += x * y;
            na += x * x;
            nb += y * y;
        }
        if na <= 1e-24 || nb <= 1e-24 {
            return 1.0;
        }
        let cos = (dot / (na * nb).sqrt()).clamp(-1.0, 1.0);
        cos.acos() / std::f64::consts::PI
    }

    fn distance_quantized(a: &QuantizedHyperVector, b: &HyperVector) -> f64 {
        const SCALE_INV: f64 = 1.0 / 127.0;
        let n = a.coords.len().min(b.coords.len());
        let mut dot = 0.0_f64;
        let mut na = 0.0_f64;
        let mut nb = 0.0_f64;
        for i in 0..n {
            let x = f64::from(a.coords[i]) * SCALE_INV;
            let y = b.coords[i];
            dot += x * y;
            na += x * x;
            nb += y * y;
        }
        if na <= 1e-24 || nb <= 1e-24 {
            return 1.0;
        }
        let cos = (dot / (na * nb).sqrt()).clamp(-1.0, 1.0);
        cos.acos() / std::f64::consts::PI
    }

    fn distance_binary(a: &BinaryHyperVector, b: &HyperVector) -> f64 {
        a.adc_distance_to_float(b)
    }

    fn extrapolate_momentum(past: &[f64], current: &[f64], steps: f64) -> Result<Vec<f64>, String> {
        EuclideanMetric::extrapolate_momentum(past, current, steps)
    }
}

/// Continuous Jaccard / Tanimoto metric: $1 - \frac{a \cdot b}{\|a\|^2 + \|b\|^2 - a \cdot b}$.
pub struct JaccardMetric;

impl Metric for JaccardMetric {
    fn name() -> &'static str {
        "jaccard"
    }

    #[inline(always)]
    fn distance(a: &[f64], b: &[f64]) -> f64 {
        let n = a.len().min(b.len());
        let mut dot = 0.0_f64;
        let mut na = 0.0_f64;
        let mut nb = 0.0_f64;
        for i in 0..n {
            let x = a[i];
            let y = b[i];
            dot += x * y;
            na += x * x;
            nb += y * y;
        }
        let denom = na + nb - dot;
        if denom <= 1e-24 {
            return 0.0;
        }
        (1.0 - (dot / denom)).clamp(0.0, 2.0)
    }

    fn distance_quantized(a: &QuantizedHyperVector, b: &HyperVector) -> f64 {
        const SCALE_INV: f64 = 1.0 / 127.0;
        let n = a.coords.len().min(b.coords.len());
        let mut dot = 0.0_f64;
        let mut na = 0.0_f64;
        let mut nb = 0.0_f64;
        for i in 0..n {
            let x = f64::from(a.coords[i]) * SCALE_INV;
            let y = b.coords[i];
            dot += x * y;
            na += x * x;
            nb += y * y;
        }
        let denom = na + nb - dot;
        if denom <= 1e-24 {
            return 0.0;
        }
        (1.0 - (dot / denom)).clamp(0.0, 2.0)
    }

    fn distance_binary(a: &BinaryHyperVector, b: &HyperVector) -> f64 {
        a.adc_distance_to_float(b)
    }
}

/// Normalized Hamming distance over vector coordinates (sign/activation mismatch ratio).
pub struct HammingMetric;

impl Metric for HammingMetric {
    fn name() -> &'static str {
        "hamming"
    }

    #[inline(always)]
    fn distance(a: &[f64], b: &[f64]) -> f64 {
        let n = a.len().min(b.len());
        if n == 0 {
            return 0.0;
        }
        let mut diff = 0usize;
        for i in 0..n {
            if (a[i] > 0.0) != (b[i] > 0.0) || (a[i] == 0.0) != (b[i] == 0.0) {
                diff += 1;
            }
        }
        diff as f64 / n as f64
    }

    fn distance_quantized(a: &QuantizedHyperVector, b: &HyperVector) -> f64 {
        let n = a.coords.len().min(b.coords.len());
        if n == 0 {
            return 0.0;
        }
        let mut diff = 0usize;
        for i in 0..n {
            if (a.coords[i] > 0) != (b.coords[i] > 0.0)
                || (a.coords[i] == 0) != (b.coords[i] == 0.0)
            {
                diff += 1;
            }
        }
        diff as f64 / n as f64
    }

    fn distance_binary(a: &BinaryHyperVector, b: &HyperVector) -> f64 {
        a.adc_distance_to_float(b)
    }
}

#[derive(Clone, Default)]
pub struct WassersteinMetric;

impl Metric for WassersteinMetric {
    fn distance(a: &[f64], b: &[f64]) -> f64 {
        wasserstein::WassersteinDistance::compute(a, b)
    }

    fn name() -> &'static str {
        "wasserstein"
    }

    fn distance_quantized(a: &QuantizedHyperVector, b: &HyperVector) -> f64 {
        let alpha = f64::from(a.alpha);
        let a_f64: Vec<f64> = a.coords.iter().map(|&c| f64::from(c) * alpha).collect();
        Self::distance(&a_f64, &b.coords)
    }

    fn distance_binary(a: &BinaryHyperVector, b: &HyperVector) -> f64 {
        a.adc_distance_to_float(b)
    }
}

/// Canonical list of built-in multi-metric spaces supported by HyperspaceDB.
pub const SUPPORTED_METRICS: &[&str] = &[
    "l2",
    "cosine",
    "dot",
    "l1",
    "linf",
    "angular",
    "jaccard",
    "hamming",
    "poincare",
    "lorentz",
    "hybrid",
    "wasserstein",
];

/// Dynamically evaluates distance between two vectors under the named metric.
pub fn compute_metric_distance(metric: &str, a: &[f64], b: &[f64]) -> Result<f64, String> {
    match metric.trim().to_ascii_lowercase().as_str() {
        "l2" | "euclidean" => Ok(EuclideanMetric::distance(a, b)),
        "cosine" => Ok(CosineMetric::distance(a, b)),
        "dot" | "ip" | "inner_product" => Ok(DotProductMetric::distance(a, b)),
        "l1" | "manhattan" | "taxicab" => Ok(ManhattanMetric::distance(a, b)),
        "linf" | "chebyshev" | "chessboard" => Ok(ChebyshevMetric::distance(a, b)),
        "angular" => Ok(AngularMetric::distance(a, b)),
        "jaccard" | "tanimoto" => Ok(JaccardMetric::distance(a, b)),
        "hamming" => Ok(HammingMetric::distance(a, b)),
        "poincare" => Ok(PoincareMetric::distance(a, b)),
        "lorentz" => Ok(LorentzMetric::distance(a, b)),
        "hybrid" => Ok(HybridMetric::distance(a, b)),
        "wasserstein" | "emd" | "sinkhorn" => Ok(WassersteinMetric::distance(a, b)),
        other => Err(format!("Unsupported metric '{other}'")),
    }
}
