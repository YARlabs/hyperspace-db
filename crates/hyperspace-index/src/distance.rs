//! Distances between a query or a node and stored codes.

use crate::scratch::{QUERY_F32_SCRATCH, QUERY_F64_SCRATCH};
use crate::{HnswIndex, NodeId};
use hyperspace_core::hybrid::{
    HybridExtremeQuantizedVector, HybridLowBitQuantizedVector, HybridQuantizedVector,
    ScalarI4Vector,
};
use hyperspace_core::vector::{BinaryHyperVector, HyperVector, QuantizedHyperVector};
use hyperspace_core::{LorentzMetric, Metric, PoincareMetric, QuantizationMode};
use smallvec::SmallVec;
use std::sync::atomic::{AtomicBool, Ordering};

/// Lorentz head of the hybrid product space `H^32 × R^n` (time + 32 spatial coordinates),
/// kept as exact `f32` in every hybrid code; the Euclidean tail is quantized.
pub(crate) const HYBRID_HEAD: usize = 33;

pub(crate) const HYBRID_HEAD_BYTES: usize = HYBRID_HEAD * 4;

/// Hybrid indexes whose Euclidean tail uses a trained code (RaBitQ 1/2/4-bit, PQ4): codes
/// are `[head f32 × 33][tail code]` and the quantizer covers the `dimension − 33` tail.
#[inline]
pub(crate) fn hybrid_tail_coded<M: Metric>(mode: QuantizationMode, dimension: usize) -> bool {
    M::name() == "hybrid"
        && dimension > HYBRID_HEAD
        && matches!(
            mode,
            QuantizationMode::RaBitQ
                | QuantizationMode::RaBitQ4
                | QuantizationMode::RaBitQ2
                | QuantizationMode::PQ4
        )
}

/// Squared Lorentz distance between an exact `f32` head and the query head.
#[inline(always)]
pub(crate) fn hybrid_head_dist_sq(head_bytes: &[u8], q_head: &[f32]) -> f64 {
    let cosh = hyperspace_core::simd::lorentz_f32_bytes_thresh(head_bytes, q_head, None);
    let d = hyperspace_core::acosh_from_cosh(cosh);
    d * d
}

/// Global switch for the per-query prepared kernels of `extreme`, `ternary` (nibble
/// tables) and `medium_plus` (de-interleaved ScalarI4), on by default. Only for A/B tests
/// and benchmarks: results are the same either way, the prepared kernels are just faster.
pub(crate) static BIT_LUT_KERNELS: AtomicBool = AtomicBool::new(true);

/// Enables / disables the `extreme` / `ternary` nibble-table kernels process-wide.
#[doc(hidden)]
pub fn set_bit_lut_kernels(enabled: bool) {
    BIT_LUT_KERNELS.store(enabled, Ordering::Relaxed);
}

/// Integer (SDOT / VNNI-style) kernel for per-vector scaled ScalarI8 codes, on by default.
/// Off falls back to the `f32`-query kernel over the same codes (A/B tests only).
pub(crate) static SQ8_INT_KERNEL: AtomicBool = AtomicBool::new(true);

/// Whether *new* ScalarI8 L2 / cosine indexes use per-vector scaled codes (default) or the
/// legacy fixed `x · 127` codes. Existing indexes keep the format they were written with.
pub(crate) static SQ8_SCALED_CODES: AtomicBool = AtomicBool::new(true);

/// Enables / disables the integer ScalarI8 kernel process-wide.
#[doc(hidden)]
pub fn set_sq8_int_kernel(enabled: bool) {
    SQ8_INT_KERNEL.store(enabled, Ordering::Relaxed);
}

/// Chooses the ScalarI8 code format for indexes created afterwards (A/B tests only).
#[doc(hidden)]
pub fn set_sq8_scaled_codes(enabled: bool) {
    SQ8_SCALED_CODES.store(enabled, Ordering::Relaxed);
}

/// Nibble-table kernel family for bit-packed quantizers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BitLutKind {
    Binary,
    TernaryL2,
    TernaryCos,
}

/// Distance kernel resolved **once per query** from (quantization mode, metric, storage
/// precision). Hot loops dispatch on this small loop-invariant enum instead of re-walking
/// the full `mode × metric` decision tree in [`HnswIndex::dist_bytes_opt`] per candidate,
/// which lets LLVM unswitch the loop and inline the SIMD kernel.
#[derive(Clone, Copy)]
pub(crate) enum DistKernel<'a> {
    /// `f32` storage, squared L2 (also cosine on normalized vectors).
    F32L2(&'a [f32]),
    /// `f32` storage, Poincaré `cosh(d)` via stored conformal factor.
    F32Poincare(&'a [f32], f64),
    /// `f32` storage, Lorentz `cosh(d)` (difference identity).
    F32Lorentz(&'a [f32]),
    /// `f32` storage, squared hybrid product distance.
    F32HybridSq(&'a [f32]),
    /// `f32` storage, `1 - dot`.
    F32Dot(&'a [f32]),
    /// `ScalarI8` storage, squared L2 against an `f32` query.
    Sq8L2(&'a [f32]),
    /// Legacy `f64` storage, squared L2.
    F64L2(&'a [f64]),
    /// Legacy `f64` storage, Lorentz `cosh(d)`.
    F64Lorentz(&'a [f64]),
    /// RaBitQ codes (popcount estimator).
    RaBitQ(&'a hyperspace_core::rabitq::RaBitQQuery),
    /// PQ4 codes (L1-resident u8 LUT).
    Pq4(&'a hyperspace_core::pq4::Pq4Lut),
    /// 1-bit `extreme` codes, ADC through a per-query nibble table.
    BinaryLut(&'a hyperspace_core::vector::BitPlaneLut),
    /// Ternary codes, squared L2 through a per-query nibble table.
    TernaryL2Lut(&'a hyperspace_core::vector::BitPlaneLut),
    /// Ternary codes, cosine through a per-query nibble table.
    TernaryCosLut(&'a hyperspace_core::vector::BitPlaneLut),
    /// ScalarI4 codes, squared L2 against a de-interleaved query (NEON on aarch64).
    I4L2(&'a [f32], &'a [f32], f64),
    /// Per-vector scaled ScalarI8 codes, integer (SDOT) squared L2.
    Sq8Int(&'a hyperspace_core::simd::Sq8Query),
    /// Everything else: full `dist_bytes_opt` dispatch.
    Generic,
}

/// Per-query precomputation for code-based (ADC) quantization modes.
#[derive(Debug, Clone)]
pub enum QueryPrep {
    /// 8-bit PQ / OPQ lookup table.
    Pq(hyperspace_core::pq::PQLookupTable),
    /// RaBitQ rotated, bit-plane quantized query.
    RaBitQ(hyperspace_core::rabitq::RaBitQQuery),
    /// 4-bit PQ fast-scan table.
    Pq4(hyperspace_core::pq4::Pq4Lut),
    /// Nibble table for bit-packed codes (`extreme` 1-bit ADC, ternary).
    Bits(hyperspace_core::vector::BitPlaneLut),
    /// Int8-quantized query for per-vector scaled ScalarI8 (`medium`) on L2 / cosine.
    Sq8(hyperspace_core::simd::Sq8Query),
    /// De-interleaved `f32` query for ScalarI4 (`medium_plus`) squared L2.
    I4 {
        even: Vec<f32>,
        odd: Vec<f32>,
        norm_sq: f64,
    },
}

impl<M: Metric> HnswIndex<M> {
    #[inline]
    pub(crate) fn compute_query_klein(&self, q_vec: &HyperVector) -> Option<HyperVector> {
        if !self.fast_routing || self.storage_f32 {
            return None;
        }
        match M::name() {
            "poincare" => Some(q_vec.to_klein()),
            "lorentz" => Some(q_vec.lorentz_to_klein()),
            "hybrid" => Some(q_vec.hybrid_to_klein()),
            _ => None,
        }
    }

    #[inline]
    pub(crate) fn compute_query_klein_f32(
        &self,
        q_vec: &HyperVector,
    ) -> Option<SmallVec<[f32; 256]>> {
        if !self.fast_routing || !self.storage_f32 {
            return None;
        }
        match M::name() {
            "poincare" => {
                let sq_norm = 1.0 - (1.0 / q_vec.alpha);
                let factor = (2.0 / (1.0 + sq_norm)) as f32;
                Some(q_vec.coords.iter().map(|&p| (p as f32) * factor).collect())
            }
            "lorentz" => {
                if q_vec.coords.is_empty() {
                    return None;
                }
                let inv_t = (1.0 / q_vec.coords[0].max(1.0)) as f32;
                let mut out = SmallVec::with_capacity(q_vec.coords.len());
                out.push(1.0);
                for &x in &q_vec.coords[1..] {
                    out.push((x as f32) * inv_t);
                }
                Some(out)
            }
            "hybrid" => {
                if q_vec.coords.len() < 33 {
                    return None;
                }
                let inv_t = (1.0 / q_vec.coords[0].max(1.0)) as f32;
                let mut out = SmallVec::with_capacity(33);
                out.push(1.0);
                for &x in &q_vec.coords[1..33] {
                    out.push((x as f32) * inv_t);
                }
                Some(out)
            }
            _ => None,
        }
    }

    #[inline(always)]
    pub(crate) fn needs_query_f32(&self) -> bool {
        self.storage_f32
            || matches!(
                self.mode,
                QuantizationMode::ScalarI8
                    | QuantizationMode::AsymmetricHybrid801
                    | QuantizationMode::ProductQuantization
                    | QuantizationMode::OPQ
                    | QuantizationMode::RaBitQ
                    | QuantizationMode::RaBitQ4
                    | QuantizationMode::RaBitQ2
                    | QuantizationMode::PQ4
            )
    }

    #[inline(always)]
    #[allow(clippy::many_single_char_names)]
    pub(crate) fn dist_mrl_opt(
        &self,
        node_id: NodeId,
        query: &HyperVector,
        query_f32: Option<&[f32]>,
        pq_lut: Option<&QueryPrep>,
        mrl_dim: Option<usize>,
        threshold: Option<f64>,
    ) -> f64 {
        // Defensive: Check bounds to avoid casting fallback/misaligned bytes during swaps
        if node_id as usize >= self.storage.count() {
            return f64::MAX;
        }

        let bytes = self.storage.get(node_id);
        self.dist_bytes_opt(bytes, query, query_f32, pq_lut, mrl_dim, threshold)
    }

    /// Internal ranking distance used by every HNSW traversal / heap.
    ///
    /// Identical to the metric distance except for the hybrid product space, which ranks by
    /// the **squared** distance `d_lor² + ‖Δe‖²` (monotone in the distance): no final `sqrt`,
    /// and the f32 fast path needs no `ln`/`sqrt` for near Lorentz heads. `threshold` is in the
    /// same internal units. Convert to user-facing distances with [`Self::finalize_distance`].
    #[inline]
    pub fn dist_bytes_opt(
        &self,
        bytes: &[u8],
        query: &HyperVector,
        query_f32: Option<&[f32]>,
        pq_lut: Option<&QueryPrep>,
        mrl_dim: Option<usize>,
        threshold: Option<f64>,
    ) -> f64 {
        if M::name() == "hybrid" {
            if let Some(d) = self.hybrid_coded_dist_sq(bytes, query, query_f32, pq_lut, mrl_dim) {
                return d;
            }
            if self.mode == QuantizationMode::None && self.storage_f32 {
                if let Some(q) = query_f32 {
                    let cb = &bytes[..bytes.len().saturating_sub(4)];
                    return hyperspace_core::simd::hybrid_sq_f32_bytes(cb, q, threshold);
                }
            }
            let d = self.dist_bytes_raw(
                bytes,
                query,
                query_f32,
                pq_lut,
                mrl_dim,
                threshold.map(|t| t.max(0.0).sqrt()),
            );
            return d * d;
        }
        self.dist_bytes_raw(bytes, query, query_f32, pq_lut, mrl_dim, threshold)
    }

    /// Hybrid codes with a quantized Euclidean tail, in internal (squared) units:
    /// `d_lor(head)² + ‖tail − q_tail‖²` with an exact `f32` head and the tail estimated by
    /// its code (int8 per-vector scale, RaBitQ, PQ4). `None` for other modes / MRL requests.
    #[inline]
    pub(crate) fn hybrid_coded_dist_sq(
        &self,
        bytes: &[u8],
        query: &HyperVector,
        query_f32: Option<&[f32]>,
        pq_lut: Option<&QueryPrep>,
        mrl_dim: Option<usize>,
    ) -> Option<f64> {
        let sq8 = self.mode == QuantizationMode::AsymmetricHybrid801;
        if mrl_dim.is_some() || !(sq8 || self.hybrid_tail()) || bytes.len() < HYBRID_HEAD_BYTES {
            return None;
        }
        let owned;
        let q32: &[f32] = if let Some(q) = query_f32 {
            q
        } else {
            owned = query.coords.iter().map(|&x| x as f32).collect::<Vec<f32>>();
            &owned
        };
        if q32.len() < HYBRID_HEAD {
            return Some(f64::MAX);
        }
        let head = hybrid_head_dist_sq(&bytes[..HYBRID_HEAD_BYTES], &q32[..HYBRID_HEAD]);
        let tail_bytes = &bytes[HYBRID_HEAD_BYTES..];
        let tail = if sq8 {
            let split = tail_bytes.len().saturating_sub(4);
            let alpha =
                f32::from_le_bytes(tail_bytes[split..].try_into().unwrap_or([0, 0, 0x80, 0x3f]));
            if let Some(QueryPrep::Sq8(q)) = pq_lut {
                f64::from(hyperspace_core::simd::sq8_scaled_l2_int(
                    &tail_bytes[..split],
                    alpha,
                    q,
                ))
            } else {
                let qt = &q32[HYBRID_HEAD..];
                let n = split.min(qt.len());
                f64::from(
                    hyperspace_core::simd::sq8_scaled_l2_and_norm_sq(
                        &tail_bytes[..n],
                        alpha / 127.0,
                        &qt[..n],
                    )
                    .0,
                )
            }
        } else {
            let est = |p: &QueryPrep| match p {
                QueryPrep::RaBitQ(q) => Some(f64::from(q.distance_sq(tail_bytes))),
                QueryPrep::Pq4(l) => Some(f64::from(l.distance(tail_bytes))),
                _ => None,
            };
            match pq_lut.and_then(est) {
                Some(d) => d,
                None => self
                    .prepare_query(query, query_f32)
                    .as_ref()
                    .and_then(est)
                    .unwrap_or(f64::MAX),
            }
        };
        Some(head + tail.max(0.0))
    }

    #[inline]
    pub(crate) fn hybrid_tail(&self) -> bool {
        hybrid_tail_coded::<M>(self.mode, self.dimension)
    }

    /// Per-query ADC precomputation for code-based modes (PQ / OPQ / RaBitQ / PQ4).
    pub(crate) fn prepare_query(
        &self,
        query: &HyperVector,
        query_f32: Option<&[f32]>,
    ) -> Option<QueryPrep> {
        if self.bit_lut_kind().is_some() {
            return Some(QueryPrep::Bits(hyperspace_core::vector::BitPlaneLut::new(
                &query.coords,
            )));
        }
        if M::name() == "hybrid"
            && self.mode == QuantizationMode::AsymmetricHybrid801
            && self.dimension > HYBRID_HEAD
            && SQ8_INT_KERNEL.load(Ordering::Relaxed)
        {
            // int8 query over the Euclidean tail; the head is scored exactly.
            let tail: Vec<f32> = query
                .coords
                .iter()
                .skip(HYBRID_HEAD)
                .take(self.dimension - HYBRID_HEAD)
                .map(|&x| x as f32)
                .collect();
            return Some(QueryPrep::Sq8(hyperspace_core::simd::Sq8Query::new(&tail)));
        }
        if self.sq8_scaled && SQ8_INT_KERNEL.load(Ordering::Relaxed) {
            let owned;
            let q: &[f32] = if let Some(q) = query_f32 {
                q
            } else {
                owned = query.coords.iter().map(|&x| x as f32).collect::<Vec<f32>>();
                &owned
            };
            let n = q.len().min(self.dimension);
            return Some(QueryPrep::Sq8(hyperspace_core::simd::Sq8Query::new(
                &q[..n],
            )));
        }
        if self.i4_kernel_applies() {
            let (even, odd) = ScalarI4Vector::deinterleave_query(&query.coords, self.dimension);
            let norm_sq = query
                .coords
                .iter()
                .take(self.dimension)
                .map(|&x| f64::from(x as f32).powi(2))
                .sum();
            return Some(QueryPrep::I4 { even, odd, norm_sq });
        }
        let owned;
        let q: &[f32] = if let Some(q) = query_f32 {
            q
        } else {
            owned = query.coords.iter().map(|&x| x as f32).collect::<Vec<f32>>();
            &owned
        };
        // Hybrid tail codes are prepared on the Euclidean tail of the query.
        let q = if self.hybrid_tail() {
            &q[HYBRID_HEAD.min(q.len())..]
        } else {
            q
        };
        match self.mode {
            QuantizationMode::ProductQuantization | QuantizationMode::OPQ => self
                .pq
                .load()
                .as_ref()
                .map(|pq| QueryPrep::Pq(pq.compute_lut(q))),
            QuantizationMode::RaBitQ | QuantizationMode::RaBitQ4 | QuantizationMode::RaBitQ2 => {
                self.rabitq
                    .load()
                    .as_ref()
                    .map(|r| QueryPrep::RaBitQ(r.query(q)))
            }
            QuantizationMode::PQ4 => self
                .pq4
                .load()
                .as_ref()
                .map(|p| QueryPrep::Pq4(p.compute_lut(q))),
            _ => None,
        }
    }

    /// Kernel for a hot loop given an optional ADC precomputation.
    pub(crate) fn kernel_for<'a>(
        &self,
        query: &'a HyperVector,
        query_f32: Option<&'a [f32]>,
        prep: Option<&'a QueryPrep>,
        mrl_dim: Option<usize>,
    ) -> DistKernel<'a> {
        if M::name() == "hybrid"
            && matches!(
                prep,
                Some(QueryPrep::RaBitQ(_) | QueryPrep::Pq4(_) | QueryPrep::Sq8(_))
            )
        {
            // Head + tail: scored by `dist_bytes_opt`'s hybrid branch.
            return DistKernel::Generic;
        }
        match prep {
            Some(QueryPrep::RaBitQ(q)) => DistKernel::RaBitQ(q),
            Some(QueryPrep::Pq4(l)) => DistKernel::Pq4(l),
            Some(QueryPrep::Bits(l)) if mrl_dim.is_none() => match self.bit_lut_kind() {
                Some(BitLutKind::Binary) => DistKernel::BinaryLut(l),
                Some(BitLutKind::TernaryL2) => DistKernel::TernaryL2Lut(l),
                Some(BitLutKind::TernaryCos) => DistKernel::TernaryCosLut(l),
                None => DistKernel::Generic,
            },
            Some(QueryPrep::I4 { even, odd, norm_sq }) if mrl_dim.is_none() => {
                DistKernel::I4L2(even, odd, *norm_sq)
            }
            Some(QueryPrep::Sq8(q)) if mrl_dim.is_none() => DistKernel::Sq8Int(q),
            // 8-bit PQ scores through `dist_bytes_opt`; MRL truncation needs the generic path.
            Some(
                QueryPrep::Pq(_) | QueryPrep::Bits(_) | QueryPrep::I4 { .. } | QueryPrep::Sq8(_),
            ) => DistKernel::Generic,
            None => self.resolve_kernel(query, query_f32, mrl_dim),
        }
    }

    /// New ScalarI8 L2 / cosine indexes store per-vector scaled codes.
    pub(crate) fn sq8_scaled_supported(mode: QuantizationMode) -> bool {
        mode == QuantizationMode::ScalarI8 && matches!(M::name(), "l2" | "cosine")
    }

    /// Dequantization step of a ScalarI8 code (`x_i ≈ code_i · step`).
    #[inline(always)]
    pub(crate) fn sq8_step(&self, alpha: f32) -> f32 {
        if self.sq8_scaled {
            alpha / 127.0
        } else {
            1.0 / 127.0
        }
    }

    /// Squared L2 over per-vector scaled ScalarI8 codes: integer kernel when a prepared
    /// query is available, `f32` query kernel otherwise (MRL truncation included).
    #[inline]
    pub(crate) fn sq8_scaled_dist(
        bytes: &[u8],
        query: &HyperVector,
        query_f32: Option<&[f32]>,
        prep: Option<&QueryPrep>,
        mrl_dim: Option<usize>,
    ) -> f64 {
        if bytes.len() < 4 {
            return f64::MAX;
        }
        let split = bytes.len() - 4;
        let alpha = f32::from_le_bytes(bytes[split..].try_into().unwrap_or([0; 4]));
        if let (Some(QueryPrep::Sq8(q)), None) = (prep, mrl_dim) {
            return f64::from(hyperspace_core::simd::sq8_scaled_l2_int(
                &bytes[..split],
                alpha,
                q,
            ));
        }
        let owned;
        let q32: &[f32] = if let Some(q) = query_f32 {
            q
        } else {
            owned = query.coords.iter().map(|&x| x as f32).collect::<Vec<f32>>();
            &owned
        };
        let n = split.min(q32.len()).min(mrl_dim.unwrap_or(usize::MAX));
        f64::from(
            hyperspace_core::simd::sq8_scaled_l2_and_norm_sq(&bytes[..n], alpha / 127.0, &q32[..n])
                .0,
        )
    }

    /// Decodes a stored ScalarI8 code (`codes ‖ alpha`) into `out` without allocating and
    /// returns the `alpha` a `HyperVector` of this metric carries: 0 for Lorentz (the time
    /// coordinate is recomputed on the hyperboloid from the scaled spatial part), 1 for
    /// per-vector scaled codes, the stored `1 / (1 − ‖x‖²)` for legacy codes.
    pub(crate) fn decode_sq8(&self, bytes: &[u8], out: &mut [f64]) -> f64 {
        let split = bytes.len().saturating_sub(4);
        let stored = if bytes.len() >= 4 {
            f32::from_le_bytes(bytes[split..].try_into().unwrap_or([0; 4]))
        } else {
            1.0
        };
        let codes = &bytes[..split];
        if M::name() == "lorentz" {
            let scale = f64::from(stored) / 127.0;
            let mut norm_sq = 0.0;
            for (o, &c) in out.iter_mut().zip(codes).skip(1) {
                let v = f64::from(c.cast_signed()) * scale;
                *o = v;
                norm_sq += v * v;
            }
            if let Some(t) = out.first_mut() {
                *t = (1.0 + norm_sq).sqrt();
            }
            return 0.0;
        }
        let step = f64::from(self.sq8_step(stored));
        for (o, &c) in out.iter_mut().zip(codes) {
            *o = f64::from(c.cast_signed()) * step;
        }
        if self.sq8_scaled {
            1.0
        } else {
            f64::from(stored)
        }
    }

    /// Whether this index stores per-vector scaled ScalarI8 codes.
    #[must_use]
    pub fn sq8_scaled(&self) -> bool {
        self.sq8_scaled
    }

    /// ScalarI4 indexes whose distance is plain squared L2 over the whole vector (mirrors
    /// the `else` branch of the `ScalarI4` arm of `dist_bytes_raw`).
    #[inline]
    pub(crate) fn i4_kernel_applies(&self) -> bool {
        self.mode == QuantizationMode::ScalarI4
            && BIT_LUT_KERNELS.load(Ordering::Relaxed)
            && !matches!(M::name(), "poincare" | "lorentz")
            && !(M::name() == "hybrid" && self.dimension == 801)
    }

    /// Which nibble-table kernel serves this index (mirrors the metric dispatch of the
    /// `Binary` / `Ternary` arms of `dist_bytes_raw`; MRL-head hybrid ternary excluded).
    #[inline]
    pub(crate) fn bit_lut_kind(&self) -> Option<BitLutKind> {
        if !BIT_LUT_KERNELS.load(Ordering::Relaxed) {
            return None;
        }
        let name = M::name();
        match self.mode {
            QuantizationMode::Binary if name != "poincare" => Some(BitLutKind::Binary),
            QuantizationMode::Ternary => match name {
                "poincare" | "lorentz" => None,
                "hybrid" if self.dimension == 801 => None,
                "cosine" => Some(BitLutKind::TernaryCos),
                _ => Some(BitLutKind::TernaryL2),
            },
            _ => None,
        }
    }

    /// Resolves the per-query distance kernel (see [`DistKernel`]).
    pub(crate) fn resolve_kernel<'a>(
        &self,
        query: &'a HyperVector,
        query_f32: Option<&'a [f32]>,
        mrl_dim: Option<usize>,
    ) -> DistKernel<'a> {
        if mrl_dim.is_some() {
            return DistKernel::Generic;
        }
        let name = M::name();
        match (self.mode, self.storage_f32, query_f32) {
            (QuantizationMode::None, true, Some(q)) => match name {
                "l2" | "cosine" => DistKernel::F32L2(q),
                "poincare" => DistKernel::F32Poincare(q, query.alpha),
                "lorentz" => DistKernel::F32Lorentz(q),
                "hybrid" => DistKernel::F32HybridSq(q),
                "dot" => DistKernel::F32Dot(q),
                _ => DistKernel::Generic,
            },
            (QuantizationMode::None, false, _) if !self.zonal => match name {
                "l2" | "cosine" => DistKernel::F64L2(&query.coords),
                "lorentz" => DistKernel::F64Lorentz(&query.coords),
                _ => DistKernel::Generic,
            },
            (QuantizationMode::ScalarI8, _, Some(q))
                if matches!(name, "l2" | "cosine") && !self.sq8_scaled =>
            {
                DistKernel::Sq8L2(q)
            }
            _ => DistKernel::Generic,
        }
    }

    /// Hot-loop distance with a pre-resolved kernel. Semantically identical to
    /// [`Self::dist_bytes_opt`] (same internal units and threshold semantics).
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn dist_k(
        &self,
        kernel: DistKernel<'_>,
        bytes: &[u8],
        query: &HyperVector,
        query_f32: Option<&[f32]>,
        pq_lut: Option<&QueryPrep>,
        mrl_dim: Option<usize>,
        threshold: Option<f64>,
    ) -> f64 {
        use hyperspace_core::simd;
        match kernel {
            DistKernel::F32L2(q) => {
                let cb = &bytes[..bytes.len().saturating_sub(4)];
                f64::from(simd::l2_sq_f32_bytes_adsampling(
                    cb,
                    q,
                    threshold.map(|t| t as f32),
                    simd::EXACT_EARLY_ABANDON,
                ))
            }
            DistKernel::F32Poincare(q, query_alpha) => {
                let split = bytes.len().saturating_sub(4);
                let alpha_u = if bytes.len() >= 4 {
                    f64::from(f32::from_le_bytes(
                        bytes[split..].try_into().unwrap_or([0; 4]),
                    ))
                } else {
                    1.0
                };
                let alpha_prod = (alpha_u * query_alpha).max(1e-9);
                let diff_thresh =
                    threshold.map(|t| ((t - 1.0) / (2.0 * alpha_prod)).max(0.0) as f32);
                let diff_sq = f64::from(simd::l2_sq_f32_bytes_adsampling(
                    &bytes[..split],
                    q,
                    diff_thresh,
                    simd::EXACT_EARLY_ABANDON,
                ));
                1.0 + 2.0 * diff_sq * alpha_prod
            }
            DistKernel::F32Lorentz(q) => {
                let cb = &bytes[..bytes.len().saturating_sub(4)];
                simd::lorentz_f32_bytes_thresh(cb, q, threshold)
            }
            DistKernel::F32HybridSq(q) => {
                let cb = &bytes[..bytes.len().saturating_sub(4)];
                simd::hybrid_sq_f32_bytes(cb, q, threshold)
            }
            DistKernel::F32Dot(q) => {
                let cb = &bytes[..bytes.len().saturating_sub(4)];
                let n = (cb.len() / 4).min(q.len());
                1.0 - f64::from(simd::dot_f32_bytes(&cb[..n * 4], &q[..n]))
            }
            DistKernel::Sq8L2(q) => QuantizedHyperVector::distance_bytes_euclidean_sq_f32(bytes, q),
            DistKernel::Sq8Int(q) => {
                let split = bytes.len().saturating_sub(4);
                let alpha = f32::from_le_bytes(bytes[split..].try_into().unwrap_or([0; 4]));
                f64::from(simd::sq8_scaled_l2_int(&bytes[..split], alpha, q))
            }
            DistKernel::F64L2(q) => {
                let cb = &bytes[..bytes.len().saturating_sub(8)];
                let n = (cb.len() / 8).min(q.len());
                simd::l2_sq_f64_bytes(&cb[..n * 8], &q[..n])
            }
            DistKernel::F64Lorentz(q) => {
                let cb = &bytes[..bytes.len().saturating_sub(8)];
                let n = (cb.len() / 8).min(q.len());
                simd::lorentz_cosh_f64_bytes(&cb[..n * 8], &q[..n])
            }
            DistKernel::RaBitQ(q) => f64::from(q.distance_sq(bytes)),
            DistKernel::Pq4(l) => f64::from(l.distance(bytes)),
            DistKernel::BinaryLut(l) => BinaryHyperVector::adc_distance_lut(bytes, l),
            DistKernel::TernaryL2Lut(l) => {
                hyperspace_core::vector::TernaryHyperVector::distance_l2_sq_lut(
                    bytes,
                    l,
                    self.dimension,
                )
            }
            DistKernel::TernaryCosLut(l) => {
                hyperspace_core::vector::TernaryHyperVector::distance_cosine_lut(
                    bytes,
                    l,
                    self.dimension,
                )
            }
            DistKernel::I4L2(even, odd, norm_sq) => ScalarI4Vector::distance_l2_sq_deinterleaved(
                bytes,
                even,
                odd,
                norm_sq,
                self.dimension,
            ),
            DistKernel::Generic => {
                self.dist_bytes_opt(bytes, query, query_f32, pq_lut, mrl_dim, threshold)
            }
        }
    }

    /// Converts an internal ranking distance into the user-facing metric distance
    /// (`acosh` of the `cosh` proxy for Poincaré/Lorentz, `sqrt` for the hybrid space).
    #[inline(always)]
    pub(crate) fn finalize_distance(d: f64) -> f64 {
        match M::name() {
            "poincare" | "lorentz" => hyperspace_core::acosh_from_cosh(d),
            "hybrid" => d.max(0.0).sqrt(),
            _ => d,
        }
    }

    #[allow(clippy::many_single_char_names)]
    pub(crate) fn dist_bytes_raw(
        &self,
        bytes: &[u8],
        query: &HyperVector,
        query_f32: Option<&[f32]>,
        pq_lut: Option<&QueryPrep>,
        mrl_dim: Option<usize>,
        threshold: Option<f64>,
    ) -> f64 {
        match self.mode {
            QuantizationMode::RaBitQ
            | QuantizationMode::RaBitQ4
            | QuantizationMode::RaBitQ2
            | QuantizationMode::PQ4
                if self.hybrid_tail() =>
            {
                self.hybrid_coded_dist_sq(bytes, query, query_f32, pq_lut, None)
                    .unwrap_or(f64::MAX)
                    .sqrt()
            }
            QuantizationMode::RaBitQ
            | QuantizationMode::RaBitQ4
            | QuantizationMode::RaBitQ2
            | QuantizationMode::PQ4 => match pq_lut {
                Some(QueryPrep::RaBitQ(q)) => f64::from(q.distance_sq(bytes)),
                Some(QueryPrep::Pq4(l)) => f64::from(l.distance(bytes)),
                _ => match self.prepare_query(query, query_f32) {
                    Some(QueryPrep::RaBitQ(q)) => f64::from(q.distance_sq(bytes)),
                    Some(QueryPrep::Pq4(l)) => f64::from(l.distance(bytes)),
                    _ => f64::MAX,
                },
            },
            QuantizationMode::ProductQuantization | QuantizationMode::OPQ => {
                let thresh_f32 = threshold.map(|t| t as f32);
                if let Some(QueryPrep::Pq(lut)) = pq_lut {
                    f64::from(lut.distance_bytes_thresh(bytes, thresh_f32))
                } else if let Some(ref pq) = *self.pq.load() {
                    if let Some(buf) = query_f32 {
                        let lut = pq.compute_lut(buf);
                        f64::from(lut.distance_bytes_thresh(bytes, thresh_f32))
                    } else {
                        let q_f32: Vec<f32> = query.coords.iter().map(|&x| x as f32).collect();
                        let lut = pq.compute_lut(&q_f32);
                        f64::from(lut.distance_bytes_thresh(bytes, thresh_f32))
                    }
                } else {
                    0.0
                }
            }
            QuantizationMode::ScalarI8 => {
                let name = M::name();
                if self.sq8_scaled {
                    Self::sq8_scaled_dist(bytes, query, query_f32, pq_lut, mrl_dim)
                } else if name == "l2" || name == "cosine" {
                    if let Some(q_f32) = query_f32 {
                        QuantizedHyperVector::distance_bytes_euclidean_sq_f32(bytes, q_f32)
                    } else {
                        QuantizedHyperVector::distance_bytes_euclidean_sq(bytes, query)
                    }
                } else if name == "poincare" {
                    if let Some(q_f32) = query_f32 {
                        QuantizedHyperVector::distance_bytes_poincare_sq_f32(
                            bytes,
                            q_f32,
                            query.alpha,
                        )
                    } else {
                        QuantizedHyperVector::distance_bytes_poincare_sq(bytes, query)
                    }
                } else if name == "lorentz" {
                    if let Some(q_f32) = query_f32 {
                        QuantizedHyperVector::distance_bytes_lorentz_f32(bytes, q_f32)
                    } else {
                        QuantizedHyperVector::distance_bytes_lorentz(bytes, query)
                    }
                } else {
                    let q = QuantizedHyperVector::from_bytes(bytes);
                    M::distance_quantized(&q, query)
                }
            }
            QuantizationMode::AsymmetricHybrid801 => {
                // Exact f32 Lorentz head + int8 Euclidean tail (any dimension > 33).
                if let Some(d) = self.hybrid_coded_dist_sq(bytes, query, query_f32, pq_lut, mrl_dim)
                {
                    d.sqrt()
                } else if let Some(q_f32) = query_f32 {
                    HybridQuantizedVector::distance_bytes_mrl_f32(bytes, q_f32, mrl_dim, threshold)
                } else {
                    HybridQuantizedVector::distance_bytes_mrl(bytes, query, mrl_dim)
                }
            }
            QuantizationMode::AsymmetricHybridLowBit => {
                assert!(self.dimension == 801, "AsymmetricHybridLowBit quantization mode is only supported for 801-dimensional vectors");
                let euc_dim = mrl_dim.unwrap_or(768);
                HybridLowBitQuantizedVector::distance_bytes_mrl(bytes, query, euc_dim)
            }
            QuantizationMode::AsymmetricHybridExtreme => {
                assert!(self.dimension == 801, "AsymmetricHybridExtreme quantization mode is only supported for 801-dimensional vectors");
                let euc_cutoff = if let Some(dim) = mrl_dim {
                    dim.saturating_sub(33)
                } else {
                    768
                };
                HybridExtremeQuantizedVector::distance_bytes_mrl(bytes, query, euc_cutoff)
            }
            QuantizationMode::ScalarI4 => {
                let head_dim = if self.dimension == 801 && M::name() == "hybrid" {
                    33
                } else {
                    0
                };
                let active_dim = mrl_dim.unwrap_or(self.dimension);
                let name = M::name();
                if name == "hybrid" && self.dimension == 801 {
                    let d_lor = QUERY_F64_SCRATCH.with(|buf| {
                        let mut b = buf.borrow_mut();
                        b.clear();
                        b.reserve(33);
                        for i in 0..33 {
                            let offset = i * 4;
                            let h = f32::from_le_bytes(
                                bytes[offset..offset + 4].try_into().unwrap_or([0; 4]),
                            );
                            b.push(f64::from(h));
                        }
                        <LorentzMetric as Metric>::distance(&b, &query.coords[..33])
                    });
                    let d_euc =
                        ScalarI4Vector::distance_bytes_l2_sq_mrl(bytes, query, active_dim, 33);
                    hyperspace_core::hybrid::combine_hybrid_distance(d_lor, d_euc)
                } else if name == "poincare" {
                    QUERY_F64_SCRATCH.with(|buf| {
                        let mut b = buf.borrow_mut();
                        ScalarI4Vector::reconstruct_bytes_into(bytes, active_dim, head_dim, &mut b);
                        PoincareMetric::cosh_distance(&b, &query.coords[..active_dim])
                    })
                } else if name == "lorentz" {
                    QUERY_F64_SCRATCH.with(|buf| {
                        let mut b = buf.borrow_mut();
                        ScalarI4Vector::reconstruct_bytes_into(bytes, active_dim, head_dim, &mut b);
                        LorentzMetric::cosh_distance(&b, &query.coords[..active_dim])
                    })
                } else if let (Some(QueryPrep::I4 { even, odd, norm_sq }), None) = (pq_lut, mrl_dim)
                {
                    ScalarI4Vector::distance_l2_sq_deinterleaved(
                        bytes,
                        even,
                        odd,
                        *norm_sq,
                        self.dimension,
                    )
                } else {
                    ScalarI4Vector::distance_bytes_l2_sq_mrl(bytes, query, active_dim, head_dim)
                }
            }
            QuantizationMode::Turbo => {
                let head_dim = if self.dimension == 801 && M::name() == "hybrid" {
                    33
                } else {
                    0
                };
                let tail_dim = self.dimension.saturating_sub(head_dim);
                let active_dim = mrl_dim.unwrap_or(self.dimension);
                if M::name() == "cosine" {
                    hyperspace_core::hybrid::TurboQuantVector::distance_bytes_cosine(
                        bytes,
                        &query.coords[..active_dim],
                        tail_dim,
                    )
                } else {
                    hyperspace_core::hybrid::TurboQuantVector::distance_bytes_l2_sq(
                        bytes,
                        &query.coords[..active_dim],
                        tail_dim,
                    )
                }
            }
            QuantizationMode::Binary => {
                let name = M::name();
                if name == "poincare" {
                    BinaryHyperVector::poincare_distance_sq_bytes(bytes, query)
                } else if let (Some(QueryPrep::Bits(l)), None) = (pq_lut, mrl_dim) {
                    BinaryHyperVector::adc_distance_lut(bytes, l)
                } else {
                    BinaryHyperVector::adc_distance_bytes(bytes, query)
                }
            }
            QuantizationMode::Ternary
                if mrl_dim.is_none() && matches!(pq_lut, Some(QueryPrep::Bits(_))) =>
            {
                let Some(QueryPrep::Bits(l)) = pq_lut else {
                    unreachable!()
                };
                match self.bit_lut_kind() {
                    Some(BitLutKind::TernaryCos) => {
                        hyperspace_core::vector::TernaryHyperVector::distance_cosine_lut(
                            bytes,
                            l,
                            self.dimension,
                        )
                    }
                    Some(_) => hyperspace_core::vector::TernaryHyperVector::distance_l2_sq_lut(
                        bytes,
                        l,
                        self.dimension,
                    ),
                    None => self.dist_bytes_raw(bytes, query, query_f32, None, mrl_dim, threshold),
                }
            }
            QuantizationMode::Ternary => {
                let name = M::name();
                if name == "hybrid" && self.dimension == 801 {
                    let active_dim = mrl_dim.unwrap_or(801);
                    hyperspace_core::vector::TernaryHyperVector::hybrid_distance_bytes(
                        bytes, query, active_dim,
                    )
                } else if name == "poincare" {
                    hyperspace_core::vector::TernaryHyperVector::poincare_distance_sq_bytes(
                        bytes,
                        query,
                        self.dimension,
                    )
                } else if name == "lorentz" {
                    hyperspace_core::vector::TernaryHyperVector::lorentz_distance_bytes(
                        bytes,
                        query,
                        self.dimension,
                        0,
                    )
                } else if name == "cosine" {
                    hyperspace_core::vector::TernaryHyperVector::distance_bytes_cosine(
                        bytes,
                        query,
                        self.dimension,
                        0,
                    )
                } else {
                    hyperspace_core::vector::TernaryHyperVector::distance_bytes_l2_sq(
                        bytes,
                        query,
                        self.dimension,
                        0,
                    )
                }
            }
            QuantizationMode::None => {
                let name = M::name();
                if self.storage_f32 {
                    let coord_bytes = &bytes[..bytes.len().saturating_sub(4)];
                    let eval_f32 = |b: &[f32]| -> Option<f64> {
                        let n = (coord_bytes.len() / 4).min(b.len());
                        let cb = &coord_bytes[..n * 4];
                        let qb = &b[..n];
                        let thresh_f32 = threshold.map(|t| t as f32);
                        match name {
                            "l2" | "cosine" => Some(f64::from(
                                hyperspace_core::simd::l2_sq_f32_bytes_adsampling(
                                    cb,
                                    qb,
                                    thresh_f32,
                                    hyperspace_core::simd::EXACT_EARLY_ABANDON,
                                ),
                            )),
                            "dot" => {
                                Some(1.0 - f64::from(hyperspace_core::simd::dot_f32_bytes(cb, qb)))
                            }
                            "l1" => Some(f64::from(hyperspace_core::simd::l1_f32_bytes(
                                cb, qb, thresh_f32,
                            ))),
                            "linf" => Some(f64::from(hyperspace_core::simd::linf_f32_bytes(
                                cb, qb, thresh_f32,
                            ))),
                            "poincare" => {
                                let alpha_offset = bytes.len().saturating_sub(4);
                                let alpha_u = if bytes.len() >= 4 {
                                    let ab: [u8; 4] =
                                        bytes[alpha_offset..].try_into().unwrap_or([0; 4]);
                                    f64::from(f32::from_le_bytes(ab))
                                } else {
                                    1.0
                                };
                                let alpha_prod = (alpha_u * query.alpha).max(1e-9);
                                let diff_thresh = thresh_f32
                                    .map(|t| ((t - 1.0) / (2.0 * alpha_prod as f32)).max(0.0));
                                let diff_sq =
                                    f64::from(hyperspace_core::simd::l2_sq_f32_bytes_adsampling(
                                        cb,
                                        qb,
                                        diff_thresh,
                                        hyperspace_core::simd::EXACT_EARLY_ABANDON,
                                    ));
                                Some(1.0 + 2.0 * diff_sq * alpha_prod)
                            }
                            "lorentz" => Some(hyperspace_core::simd::lorentz_f32_bytes_thresh(
                                cb, qb, threshold,
                            )),
                            "hybrid" => Some(
                                hyperspace_core::simd::hybrid_sq_f32_bytes(
                                    cb,
                                    qb,
                                    threshold.map(|t| t * t),
                                )
                                .sqrt(),
                            ),
                            "angular" => {
                                let cos_dist = hyperspace_core::simd::cosine_f32_bytes(cb, qb);
                                let cos = (1.0 - cos_dist).clamp(-1.0, 1.0);
                                Some(cos.acos() / std::f64::consts::PI)
                            }
                            "jaccard" => Some(hyperspace_core::simd::jaccard_f32_bytes(cb, qb)),
                            "hamming" => Some(hyperspace_core::simd::hamming_f32_bytes(cb, qb)),
                            _ => None,
                        }
                    };

                    if let Some(b) = query_f32 {
                        if let Some(d) = eval_f32(b) {
                            return d;
                        }
                    } else {
                        let maybe_d = QUERY_F32_SCRATCH.with(|buf| {
                            let mut b = buf.borrow_mut();
                            b.clear();
                            b.extend(query.coords.iter().map(|&x| x as f32));
                            eval_f32(&b)
                        });
                        if let Some(d) = maybe_d {
                            return d;
                        }
                    }

                    // Fallback for composite/custom metrics (e.g., hybrid, wasserstein) using thread-local scratch
                    QUERY_F64_SCRATCH.with(|buf| {
                        let mut b = buf.borrow_mut();
                        b.clear();
                        let n = coord_bytes.len() / 4;
                        b.reserve(n);
                        for chunk in coord_bytes[..n * 4].chunks_exact(4) {
                            b.push(f64::from(f32::from_le_bytes([
                                chunk[0], chunk[1], chunk[2], chunk[3],
                            ])));
                        }
                        M::distance(&b, &query.coords)
                    })
                } else {
                    let coord_bytes = &bytes[..bytes.len().saturating_sub(8)];
                    let n = (coord_bytes.len() / 8).min(query.coords.len());
                    // Zero-copy fast paths: read the f64 storage in place.
                    match name {
                        "l2" | "cosine" => {
                            return hyperspace_core::simd::l2_sq_f64_bytes(
                                &coord_bytes[..n * 8],
                                &query.coords[..n],
                            );
                        }
                        "poincare" if bytes.len() >= 8 => {
                            let ab: [u8; 8] = bytes[bytes.len() - 8..].try_into().unwrap_or([0; 8]);
                            let alpha_u = f64::from_le_bytes(ab);
                            if alpha_u.is_finite() && alpha_u > 0.0 {
                                let diff_sq = hyperspace_core::simd::l2_sq_f64_bytes(
                                    &coord_bytes[..n * 8],
                                    &query.coords[..n],
                                );
                                return 1.0 + 2.0 * diff_sq * alpha_u * query.alpha;
                            }
                        }
                        "lorentz" => {
                            return hyperspace_core::simd::lorentz_cosh_f64_bytes(
                                &coord_bytes[..n * 8],
                                &query.coords[..n],
                            );
                        }
                        _ => {}
                    }
                    QUERY_F64_SCRATCH.with(|buf| {
                        let mut b = buf.borrow_mut();
                        b.clear();
                        let n = (coord_bytes.len() / 8).min(query.coords.len());
                        b.reserve(n);
                        for chunk in coord_bytes[..n * 8].chunks_exact(8) {
                            b.push(f64::from_le_bytes([
                                chunk[0], chunk[1], chunk[2], chunk[3], chunk[4], chunk[5],
                                chunk[6], chunk[7],
                            ]));
                        }
                        if name == "poincare" {
                            PoincareMetric::cosh_distance(&b, &query.coords[..n])
                        } else if name == "lorentz" {
                            LorentzMetric::cosh_distance(&b, &query.coords[..n])
                        } else {
                            M::distance(&b, &query.coords[..n])
                        }
                    })
                }
            }
        }
    }

    #[allow(clippy::chunks_exact_to_as_chunks, clippy::too_many_arguments)]
    pub(crate) fn dist_upper(
        &self,
        node_id: NodeId,
        query: &HyperVector,
        query_f32: Option<&[f32]>,
        query_klein: Option<&HyperVector>,
        query_klein_f32: Option<&[f32]>,
        pq_lut: Option<&QueryPrep>,
        mrl_dim: Option<usize>,
    ) -> f64 {
        if node_id as usize >= self.storage.count() {
            return f64::MAX;
        }
        let bytes = self.storage.get(node_id);
        self.dist_upper_bytes(
            bytes,
            query,
            query_f32,
            query_klein,
            query_klein_f32,
            pq_lut,
            mrl_dim,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn dist_upper_bytes(
        &self,
        bytes: &[u8],
        query: &HyperVector,
        query_f32: Option<&[f32]>,
        query_klein: Option<&HyperVector>,
        query_klein_f32: Option<&[f32]>,
        pq_lut: Option<&QueryPrep>,
        mrl_dim: Option<usize>,
    ) -> f64 {
        if let Some(qk_f32) = query_klein_f32 {
            if self.storage_f32 {
                let m_name = M::name();
                if m_name == "lorentz" {
                    let n = (bytes.len().saturating_sub(4) / 4).min(qk_f32.len());
                    if n <= 1 || bytes.len() < 4 {
                        return 0.0;
                    }
                    let t_u = f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]).max(1.0);
                    return f64::from(hyperspace_core::simd::scaled_l2_sq_f32_bytes(
                        &bytes[4..n * 4],
                        1.0 / t_u,
                        &qk_f32[1..n],
                    ));
                } else if m_name == "hybrid" {
                    let n = (bytes.len().saturating_sub(4) / 4).min(self.dimension);
                    if n < 33 || bytes.len() < 132 || qk_f32.len() < 33 {
                        return 0.0;
                    }
                    let t_u = f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]).max(1.0);
                    let d_k = hyperspace_core::simd::scaled_l2_sq_f32_bytes(
                        &bytes[4..132],
                        1.0 / t_u,
                        &qk_f32[1..33],
                    );
                    let d_e = if let (true, Some(qf32)) = (n > 33, query_f32) {
                        hyperspace_core::simd::l2_sq_f32_bytes(
                            &bytes[132..n * 4],
                            &qf32[33..n.min(qf32.len())],
                            None,
                        )
                    } else {
                        0.0
                    };
                    return f64::from(d_k + d_e);
                } else if m_name == "poincare" {
                    let n = (bytes.len().saturating_sub(4) / 4).min(qk_f32.len());
                    let alpha_bytes: [u8; 4] = match bytes
                        .get(bytes.len().saturating_sub(4)..)
                        .and_then(|b| b.try_into().ok())
                    {
                        Some(ab) => ab,
                        None => return f64::MAX,
                    };
                    let alpha = f64::from(f32::from_le_bytes(alpha_bytes));
                    let factor = if alpha == 0.0 {
                        1.0
                    } else {
                        let denom = 2.0 - (1.0 / alpha);
                        if denom.abs() > 1e-12 {
                            2.0 / denom
                        } else {
                            0.0
                        }
                    };
                    return f64::from(hyperspace_core::simd::scaled_l2_sq_f32_bytes(
                        &bytes[..n * 4],
                        factor as f32,
                        &qk_f32[..n],
                    ));
                }
            }
        }
        if let Some(qk) = query_klein {
            let m_name = M::name();
            if m_name == "lorentz" {
                if self.storage_f32 {
                    let n = (bytes.len().saturating_sub(4) / 4).min(qk.coords.len());
                    if n <= 1 || bytes.len() < 4 {
                        return 0.0;
                    }
                    let t_u = f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]).max(1.0);
                    let scale = 1.0 / t_u;
                    if let Some(qk_f32) = query_klein_f32 {
                        return f64::from(hyperspace_core::simd::scaled_l2_sq_f32_bytes(
                            &bytes[4..n * 4],
                            scale,
                            &qk_f32[1..n],
                        ));
                    }
                    let scale64 = f64::from(scale);
                    let mut sum = 0.0;
                    for (c, &qk_val) in bytes[4..n * 4].chunks_exact(4).zip(qk.coords[1..n].iter())
                    {
                        let x_i = f64::from(f32::from_le_bytes([c[0], c[1], c[2], c[3]]));
                        let diff = x_i * scale64 - qk_val;
                        sum += diff * diff;
                    }
                    return sum;
                }
                let n = (bytes.len().saturating_sub(8) / 8).min(qk.coords.len());
                if n <= 1 || bytes.len() < 8 {
                    return 0.0;
                }
                let t_u = f64::from_le_bytes(bytes[0..8].try_into().unwrap_or([0; 8])).max(1.0);
                let scale = 1.0 / t_u;
                let mut sum = 0.0;
                for (c, &qk_val) in bytes[8..n * 8].chunks_exact(8).zip(qk.coords[1..n].iter()) {
                    let x_i = f64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]]);
                    let diff = x_i * scale - qk_val;
                    sum += diff * diff;
                }
                return sum;
            } else if m_name == "hybrid" && self.storage_f32 {
                let n = (bytes.len().saturating_sub(4) / 4).min(qk.coords.len());
                if n < 33 || bytes.len() < 132 {
                    return 0.0;
                }
                let t_u = f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]).max(1.0);
                let scale = 1.0 / t_u;
                if let Some(qk_f32) = query_klein_f32 {
                    let d_k = hyperspace_core::simd::scaled_l2_sq_f32_bytes(
                        &bytes[4..132],
                        scale,
                        &qk_f32[1..33],
                    );
                    let d_e = if n > 33 {
                        hyperspace_core::simd::l2_sq_f32_bytes(
                            &bytes[132..n * 4],
                            &qk_f32[33..n],
                            None,
                        )
                    } else {
                        0.0
                    };
                    return f64::from(d_k + d_e);
                }
            }
            if self.storage_f32 {
                let n = (bytes.len().saturating_sub(4) / 4).min(qk.coords.len());
                let alpha_bytes: [u8; 4] = match bytes
                    .get(bytes.len().saturating_sub(4)..)
                    .and_then(|b| b.try_into().ok())
                {
                    Some(ab) => ab,
                    None => return f64::MAX,
                };
                let alpha = f64::from(f32::from_le_bytes(alpha_bytes));
                let factor = if alpha == 0.0 {
                    1.0
                } else {
                    let denom = 2.0 - (1.0 / alpha);
                    if denom.abs() > 1e-12 {
                        2.0 / denom
                    } else {
                        0.0
                    }
                };

                if let Some(qk_f32) = query_klein_f32 {
                    return f64::from(hyperspace_core::simd::scaled_l2_sq_f32_bytes(
                        &bytes[..n * 4],
                        factor as f32,
                        &qk_f32[..n],
                    ));
                }

                let mut sum = 0.0;
                for (c, &qk_val) in bytes[..n * 4].chunks_exact(4).zip(qk.coords[..n].iter()) {
                    let p_i = f64::from(f32::from_le_bytes([c[0], c[1], c[2], c[3]]));
                    let k_i = p_i * factor;
                    let diff = k_i - qk_val;
                    sum += diff * diff;
                }
                return sum;
            }
            let n = (bytes.len().saturating_sub(8) / 8).min(qk.coords.len());
            let alpha_bytes: [u8; 8] = match bytes
                .get(bytes.len().saturating_sub(8)..)
                .and_then(|b| b.try_into().ok())
            {
                Some(ab) => ab,
                None => return f64::MAX,
            };
            let alpha = f64::from_le_bytes(alpha_bytes);
            let factor = if alpha == 0.0 {
                1.0
            } else {
                let denom = 2.0 - (1.0 / alpha);
                if denom.abs() > 1e-12 {
                    2.0 / denom
                } else {
                    0.0
                }
            };

            let mut sum = 0.0;
            for (c, &qk_val) in bytes[..n * 8].chunks_exact(8).zip(qk.coords[..n].iter()) {
                let p_i = f64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]]);
                let k_i = p_i * factor;
                let diff = k_i - qk_val;
                sum += diff * diff;
            }
            return sum;
        }
        self.dist_bytes_opt(bytes, query, query_f32, pq_lut, mrl_dim, None)
    }

    #[inline(always)]
    pub(crate) fn can_dist_storage_pair(&self) -> bool {
        if self.mode == QuantizationMode::None && self.storage_f32 {
            matches!(
                M::name(),
                "l2" | "cosine" | "poincare" | "lorentz" | "hybrid"
            )
        } else {
            self.sq8_scaled
                || (self.mode == QuantizationMode::ScalarI8 && M::name() == "lorentz")
                // 1-bit RaBitQ: popcount pair distance in the rotated domain. Multi-bit codes
                // decode to the rotated domain instead (`load_node_coords_f32`): an O(m)
                // unpack plus f32 SIMD pairs beats an O(m²) packed-integer pair kernel.
                || (self.mode == QuantizationMode::RaBitQ && matches!(M::name(), "l2" | "cosine"))
        }
    }

    #[inline]
    pub(crate) fn dist_storage_bytes_pair(
        &self,
        bytes_a: &[u8],
        bytes_b: &[u8],
        threshold: Option<f64>,
    ) -> f64 {
        if self.mode == QuantizationMode::ScalarI8 && M::name() == "lorentz" {
            return hyperspace_core::simd::sq8_lorentz_bytes_pair(bytes_a, bytes_b);
        }
        if self.sq8_scaled {
            return f64::from(hyperspace_core::simd::sq8_scaled_l2_pair(bytes_a, bytes_b));
        }
        if let Some(bits) = self.mode.rabitq_bits() {
            // Only reached for 1-bit (see `can_dist_storage_pair`); correct for every width.
            return f64::from(hyperspace_core::rabitq::code_pair_l2_sq(
                bytes_a,
                bytes_b,
                self.dimension,
                bits,
            ));
        }
        let ca = &bytes_a[..bytes_a.len().saturating_sub(4)];
        let cb = &bytes_b[..bytes_b.len().saturating_sub(4)];
        match M::name() {
            "l2" | "cosine" => {
                let thresh_f32 = threshold.map(|t| t as f32);
                f64::from(hyperspace_core::simd::l2_sq_f32_bytes_pair_adsampling(
                    ca,
                    cb,
                    thresh_f32,
                    hyperspace_core::simd::EXACT_EARLY_ABANDON,
                ))
            }
            "poincare" => {
                let alpha_a = if bytes_a.len() >= 4 {
                    f64::from(f32::from_le_bytes(
                        bytes_a[bytes_a.len() - 4..].try_into().unwrap_or([0; 4]),
                    ))
                } else {
                    1.0
                };
                let alpha_b = if bytes_b.len() >= 4 {
                    f64::from(f32::from_le_bytes(
                        bytes_b[bytes_b.len() - 4..].try_into().unwrap_or([0; 4]),
                    ))
                } else {
                    1.0
                };
                let alpha_prod = (alpha_a * alpha_b).max(1e-9);
                let diff_thresh =
                    threshold.map(|t| ((t - 1.0) / (2.0 * alpha_prod)).max(0.0) as f32);
                let diff_sq = f64::from(hyperspace_core::simd::l2_sq_f32_bytes_pair_adsampling(
                    ca,
                    cb,
                    diff_thresh,
                    hyperspace_core::simd::EXACT_EARLY_ABANDON,
                ));
                1.0 + 2.0 * diff_sq * alpha_prod
            }
            "lorentz" => hyperspace_core::simd::lorentz_f32_bytes_pair_thresh(ca, cb, threshold),
            "hybrid" => hyperspace_core::simd::hybrid_sq_f32_bytes_pair(ca, cb, threshold),
            _ => f64::MAX,
        }
    }

    #[inline]
    pub(crate) fn dist_f32_slices(
        a: &[f32],
        alpha_a: f64,
        b: &[f32],
        alpha_b: f64,
        threshold: Option<f64>,
    ) -> f64 {
        let name = M::name();
        let n = a.len().min(b.len());
        let a = &a[..n];
        let b = &b[..n];
        match name {
            "l2" | "cosine" => {
                let thresh_f32 = threshold.map(|t| t as f32);
                let bytes_a = unsafe { std::slice::from_raw_parts(a.as_ptr().cast::<u8>(), n * 4) };
                f64::from(hyperspace_core::simd::l2_sq_f32_bytes_adsampling(
                    bytes_a,
                    b,
                    thresh_f32,
                    hyperspace_core::simd::EXACT_EARLY_ABANDON,
                ))
            }
            "poincare" => {
                let alpha_prod = (alpha_a * alpha_b).max(1e-9);
                let diff_thresh =
                    threshold.map(|t| ((t - 1.0) / (2.0 * alpha_prod)).max(0.0) as f32);
                let bytes_a = unsafe { std::slice::from_raw_parts(a.as_ptr().cast::<u8>(), n * 4) };
                let diff_sq = f64::from(hyperspace_core::simd::l2_sq_f32_bytes_adsampling(
                    bytes_a,
                    b,
                    diff_thresh,
                    hyperspace_core::simd::EXACT_EARLY_ABANDON,
                ));
                1.0 + 2.0 * diff_sq * alpha_prod
            }
            "lorentz" => {
                if n == 0 {
                    return 1.0;
                }
                let bytes_a = unsafe { std::slice::from_raw_parts(a.as_ptr().cast::<u8>(), n * 4) };
                hyperspace_core::simd::lorentz_f32_bytes_thresh(bytes_a, b, threshold)
            }
            "hybrid" => {
                if n < 33 {
                    return 0.0;
                }
                let bytes_a = unsafe { std::slice::from_raw_parts(a.as_ptr().cast::<u8>(), n * 4) };
                hyperspace_core::simd::hybrid_sq_f32_bytes(bytes_a, b, threshold)
            }
            "dot" => {
                let bytes_a = unsafe { std::slice::from_raw_parts(a.as_ptr().cast::<u8>(), n * 4) };
                1.0 - f64::from(hyperspace_core::simd::dot_f32_bytes(bytes_a, b))
            }
            "l1" => {
                let thresh_f32 = threshold.map(|t| t as f32);
                let bytes_a = unsafe { std::slice::from_raw_parts(a.as_ptr().cast::<u8>(), n * 4) };
                f64::from(hyperspace_core::simd::l1_f32_bytes(bytes_a, b, thresh_f32))
            }
            "linf" => {
                let thresh_f32 = threshold.map(|t| t as f32);
                let bytes_a = unsafe { std::slice::from_raw_parts(a.as_ptr().cast::<u8>(), n * 4) };
                f64::from(hyperspace_core::simd::linf_f32_bytes(
                    bytes_a, b, thresh_f32,
                ))
            }
            _ => {
                let mut sum = 0.0f64;
                for (&x, &y) in a.iter().zip(b.iter()) {
                    let d = f64::from(x) - f64::from(y);
                    sum += d * d;
                }
                sum
            }
        }
    }
}
