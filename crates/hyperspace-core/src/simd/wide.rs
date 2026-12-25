//! Kernels over stored `f64` vectors.

#[inline(always)]
pub(crate) fn read_f64(bytes: &[u8], i: usize) -> f64 {
    let o = i * 8;
    f64::from_le_bytes([
        bytes[o],
        bytes[o + 1],
        bytes[o + 2],
        bytes[o + 3],
        bytes[o + 4],
        bytes[o + 5],
        bytes[o + 6],
        bytes[o + 7],
    ])
}

/// Squared L2 distance between little-endian `f64` bytes and an `f64` query
/// (`min(bytes.len() / 8, b.len())` elements), reading the storage in place.
/// Four independent accumulators let LLVM vectorize the loop on the target ISA.
#[inline]
pub fn l2_sq_f64_bytes(bytes: &[u8], b: &[f64]) -> f64 {
    let n = (bytes.len() / 8).min(b.len());
    let (chunks, _) = bytes[..n * 8].as_chunks::<32>();
    let mut acc = [0.0f64; 4];
    for (c, bc) in chunks.iter().zip(b.as_chunks::<4>().0) {
        for l in 0..4 {
            let a = f64::from_le_bytes([
                c[l * 8],
                c[l * 8 + 1],
                c[l * 8 + 2],
                c[l * 8 + 3],
                c[l * 8 + 4],
                c[l * 8 + 5],
                c[l * 8 + 6],
                c[l * 8 + 7],
            ]);
            let d = a - bc[l];
            acc[l] += d * d;
        }
    }
    let mut sum = (acc[0] + acc[1]) + (acc[2] + acc[3]);
    for i in (chunks.len() * 4)..n {
        let d = read_f64(bytes, i) - b[i];
        sum += d * d;
    }
    sum
}

/// Lorentz `cosh(d)` between little-endian `f64` bytes and an `f64` query using the
/// cancellation-free difference identity `1 + (‖Δx‖² − Δt²) / 2`.
#[inline]
pub fn lorentz_cosh_f64_bytes(bytes: &[u8], b: &[f64]) -> f64 {
    let n = (bytes.len() / 8).min(b.len());
    if n == 0 {
        return 1.0;
    }
    let dt = read_f64(bytes, 0) - b[0];
    let sp = if n > 1 {
        l2_sq_f64_bytes(&bytes[8..n * 8], &b[1..n])
    } else {
        0.0
    };
    1.0 + ((sp - dt * dt) * 0.5).max(0.0)
}
