/// 1D Wasserstein-1 distance between histograms over **ordered** bins.
/// Different lengths are zero-padded; negative or non-finite weights count as zero.
/// Returns `f64::MAX` when either side has no mass.
pub struct WassersteinDistance;

impl WassersteinDistance {
    pub fn compute(a: &[f64], b: &[f64]) -> f64 {
        let w = |v: &[f64], i: usize| {
            v.get(i)
                .copied()
                .filter(|x| x.is_finite() && *x > 0.0)
                .unwrap_or(0.0)
        };
        let n = a.len().max(b.len());
        let sum_a: f64 = (0..n).map(|i| w(a, i)).sum();
        let sum_b: f64 = (0..n).map(|i| w(b, i)).sum();

        if sum_a <= 1e-9 || sum_b <= 1e-9 {
            return f64::MAX;
        }

        let mut cdf_a = 0.0;
        let mut cdf_b = 0.0;
        let mut dist = 0.0;

        for i in 0..n {
            let val_a = w(a, i) / sum_a;
            let val_b = w(b, i) / sum_b;

            cdf_a += val_a;
            cdf_b += val_b;
            dist += (cdf_a - cdf_b).abs();
        }

        dist
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Audit 2026-11-29: a shorter second histogram used to panic (index out of bounds).
    #[test]
    fn audit_different_lengths_do_not_panic() {
        let d = WassersteinDistance::compute(&[0.0, 0.0, 1.0], &[1.0]);
        assert!((d - 2.0).abs() < 1e-12);
        assert!((WassersteinDistance::compute(&[1.0], &[0.0, 0.0, 1.0]) - 2.0).abs() < 1e-12);
        assert!(WassersteinDistance::compute(&[f64::NAN], &[1.0]) >= f64::MAX);
    }
}
