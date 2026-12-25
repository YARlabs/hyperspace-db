//! Training of the quantizers and encoding with them.

use crate::distance::{hybrid_tail_coded, HYBRID_HEAD, HYBRID_HEAD_BYTES};
use crate::snapshot::{PQ4_FILE, RABITQ_FILE};
use crate::HnswIndex;
use hyperspace_core::{Metric, QuantizationMode};
use std::sync::atomic::Ordering;
use std::sync::Arc;

impl<M: Metric> HnswIndex<M> {
    /// Fine-tune the Product Quantizer codebooks on training samples.
    ///
    /// Also fits the RaBitQ centroid and trains the PQ4 codebook for those modes.
    /// Fits the trained quantizer to `samples` before any vector is stored (vacuum /
    /// rebuild path). For an index that already holds vectors use [`Self::calibrate_online`].
    pub fn train_pq(&mut self, samples: &[&[f32]], iterations: usize) {
        self.fit_quantizer(samples, iterations);
        self.calibrated.store(true, Ordering::Release);
    }

    /// Trains a copy of the current quantizer and swaps it in.
    pub(crate) fn fit_quantizer(&self, samples: &[&[f32]], iterations: usize) {
        if samples.is_empty() {
            return;
        }
        // Hybrid tail codes: the quantizer only ever sees the Euclidean tail.
        let tails: Vec<&[f32]>;
        let samples = if self.hybrid_tail() {
            tails = samples
                .iter()
                .map(|s| &s[HYBRID_HEAD.min(s.len())..])
                .collect();
            tails.as_slice()
        } else {
            samples
        };
        if let Some(pq) = self.pq.load_full() {
            let mut new_pq = (*pq).clone();
            new_pq.train(samples, iterations);
            self.pq.store(Some(Arc::new(new_pq)));
        }
        if let Some(rq) = self.rabitq.load_full() {
            let mut new_rq = (*rq).clone();
            new_rq.fit_centroid(samples);
            self.rabitq.store(Some(Arc::new(new_rq)));
        }
        if let Some(pq4) = self.pq4.load_full() {
            let mut new_pq4 = (*pq4).clone();
            new_pq4.train(samples, iterations);
            self.pq4.store(Some(Arc::new(new_pq4)));
        }
    }

    /// `true` for a trained mode (PQ / OPQ / PQ4 / RaBitQ) whose quantizer still uses
    /// the data-independent default codebook.
    #[inline]
    pub fn needs_calibration(&self) -> bool {
        self.mode.needs_training() && !self.calibrated.load(Ordering::Acquire)
    }

    #[inline]
    pub fn is_calibrated(&self) -> bool {
        self.calibrated.load(Ordering::Acquire)
    }

    /// Online auto-calibration of a trained quantizer on a live index.
    ///
    /// Trains on `samples`, swaps the quantizer while holding the calibration gate
    /// exclusively (so every vector stored afterwards is encoded with the new codebook),
    /// then re-encodes the vectors stored before the swap from their exact values
    /// (`raw(id)`, which must return the same pre-processed vector that was passed to
    /// `insert_to_storage`). Vectors without an exact copy keep their old code.
    /// Returns `(re_encoded, missing_raw)`.
    pub fn calibrate_online<F>(
        &self,
        samples: &[&[f32]],
        iterations: usize,
        raw: F,
    ) -> (usize, usize)
    where
        F: Fn(u32) -> Option<Vec<f32>> + Sync,
    {
        if !self.needs_calibration() {
            return (0, 0);
        }
        self.refit_online(samples, iterations, raw)
    }

    /// Vectors stored when the quantizer was last fitted online (0 if never).
    #[inline]
    pub fn calibrated_at(&self) -> usize {
        self.calibrated_at.load(Ordering::Acquire)
    }

    /// Re-fits an already calibrated quantizer on a larger sample (progressive
    /// calibration) with the same swap-and-re-encode protocol as
    /// [`Self::calibrate_online`]. No-op for modes without training.
    pub fn refit_online<F>(&self, samples: &[&[f32]], iterations: usize, raw: F) -> (usize, usize)
    where
        F: Fn(u32) -> Option<Vec<f32>> + Sync,
    {
        use rayon::prelude::*;
        if !self.mode.needs_training() || samples.is_empty() {
            return (0, 0);
        }
        let stored_before_swap = {
            let _g = self.calibration_gate.write();
            self.fit_quantizer(samples, iterations);
            self.calibrated.store(true, Ordering::Release);
            let n = self.storage.count();
            self.calibrated_at.store(n.max(1), Ordering::Release);
            n
        };
        // Re-encode on all cores: each code is independent and the storage slots already
        // exist. Small blocks keep the shared gate's read sections short so a concurrent
        // swap is never starved.
        (0..stored_before_swap as u32)
            .into_par_iter()
            .with_min_len(256)
            .map(|id| match raw(id) {
                Some(v) => {
                    let code = {
                        let _g = self.calibration_gate.read();
                        self.encode_code_f32(&v)
                    };
                    let ok = !code.is_empty() && self.storage.update(id, &code).is_ok();
                    (usize::from(ok), 0usize)
                }
                None => (0, 1),
            })
            .reduce(|| (0, 0), |a, b| (a.0 + b.0, a.1 + b.1))
    }

    /// Encodes a vector with the current trained quantizer (PQ / OPQ / RaBitQ / PQ4).
    pub(crate) fn encode_code_f32(&self, v: &[f32]) -> Vec<u8> {
        if self.hybrid_tail() {
            let head = HYBRID_HEAD.min(v.len());
            let mut out = Vec::with_capacity(HYBRID_HEAD_BYTES + v.len());
            for &x in &v[..head] {
                out.extend_from_slice(&x.to_le_bytes());
            }
            out.resize(HYBRID_HEAD_BYTES, 0);
            let tail = &v[head..];
            let code = if let Some(ref rq) = *self.rabitq.load() {
                rq.encode(tail)
            } else if let Some(ref pq4) = *self.pq4.load() {
                pq4.encode(tail)
            } else {
                return Vec::new();
            };
            out.extend_from_slice(&code);
            return out;
        }
        if let Some(ref pq) = *self.pq.load() {
            pq.encode(v).to_bytes()
        } else if let Some(ref rq) = *self.rabitq.load() {
            rq.encode(v)
        } else if let Some(ref pq4) = *self.pq4.load() {
            pq4.encode(v)
        } else {
            Vec::new()
        }
    }

    /// Encodes a vector for the RaBitQ / PQ4 code modes.
    pub(crate) fn encode_code(&self, coords: &[f64]) -> Vec<u8> {
        let v: Vec<f32> = coords.iter().map(|&x| x as f32).collect();
        self.encode_code_f32(&v)
    }

    /// Width the trained code covers: the Euclidean tail for hybrid tail codes, else all.
    #[inline]
    pub(crate) fn code_dim(mode: QuantizationMode, dimension: usize) -> usize {
        if hybrid_tail_coded::<M>(mode, dimension) {
            dimension - HYBRID_HEAD
        } else {
            dimension
        }
    }

    /// Builds the RaBitQ / PQ4 quantizers for `mode`, loading persisted state from `dir`.
    #[allow(clippy::type_complexity)]
    pub(crate) fn code_quantizers(
        mode: QuantizationMode,
        dimension: usize,
        dir: Option<&std::path::Path>,
    ) -> (
        Option<Arc<hyperspace_core::rabitq::RaBitQ>>,
        Option<Arc<hyperspace_core::pq4::Pq4Quantizer>>,
    ) {
        match mode {
            QuantizationMode::RaBitQ | QuantizationMode::RaBitQ4 | QuantizationMode::RaBitQ2 => {
                let bits = mode.rabitq_bits().unwrap_or(1);
                // The centroid file holds no width: the collection's mode decides it.
                let rq = dir
                    .and_then(|d| {
                        hyperspace_core::rabitq::RaBitQ::load_from_file(&d.join(RABITQ_FILE)).ok()
                    })
                    .filter(|r| r.dim == dimension)
                    .map_or_else(
                        || hyperspace_core::rabitq::RaBitQ::with_bits(dimension, bits),
                        |r| hyperspace_core::rabitq::RaBitQ { bits, ..r },
                    );
                (Some(Arc::new(rq)), None)
            }
            QuantizationMode::PQ4 => {
                let pq4 = dir
                    .and_then(|d| {
                        hyperspace_core::pq4::Pq4Quantizer::load_from_file(&d.join(PQ4_FILE)).ok()
                    })
                    .filter(|q| q.dimension == dimension)
                    .unwrap_or_else(|| {
                        hyperspace_core::pq4::Pq4Quantizer::new(
                            dimension,
                            hyperspace_core::pq4::default_num_subvectors(dimension),
                        )
                    });
                (None, Some(Arc::new(pq4)))
            }
            _ => (None, None),
        }
    }
}
