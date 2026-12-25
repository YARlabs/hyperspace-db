//! Reading and writing vectors in the storage.

use crate::distance::{HYBRID_HEAD, HYBRID_HEAD_BYTES};
use crate::links::Node;
use crate::scratch::{BYTES_SCRATCH, QUERY_F64_SCRATCH};
use crate::{HnswIndex, NodeId};
use hyperspace_core::hybrid::{
    HybridExtremeQuantizedVector, HybridLowBitQuantizedVector, HybridQuantizedVector,
    ScalarI4Vector,
};
use hyperspace_core::vector::{
    BinaryHyperVector, HyperVector, HyperVectorF32, QuantizedHyperVector,
};
use hyperspace_core::{Metric, QuantizationMode};
use std::sync::atomic::Ordering;

impl<M: Metric> HnswIndex<M> {
    #[inline(always)]
    pub(crate) fn build_hyper_vector(coords: Vec<f64>) -> HyperVector {
        let alpha = if M::name() == "poincare" {
            let sq_norm: f64 = coords.iter().map(|&x| x * x).sum();
            1.0 / (1.0 - sq_norm)
        } else {
            1.0
        };
        HyperVector { coords, alpha }
    }

    /// Decodes a stored node for pairwise distances in `select_neighbors` only: codes may be
    /// returned in an isometric (e.g. rotated) domain, not the original coordinates.
    pub(crate) fn load_node_coords_f32(
        &self,
        storage_view: &hyperspace_store::StorageView,
        id: NodeId,
        out: &mut Vec<f32>,
        alpha_out: &mut f64,
    ) {
        if id as usize >= storage_view.count() {
            out.clear();
            out.resize(self.dimension, 0.0);
            *alpha_out = 1.0;
            return;
        }

        let bytes = storage_view.get(id);
        if self.mode == QuantizationMode::None && self.storage_f32 {
            let n = (bytes.len().saturating_sub(4) / 4).min(self.dimension);
            out.clear();
            out.reserve(self.dimension);
            for c in bytes[..n * 4].chunks_exact(4) {
                out.push(f32::from_le_bytes([c[0], c[1], c[2], c[3]]));
            }
            if out.len() < self.dimension {
                out.resize(self.dimension, 0.0);
            }
            if bytes.len() >= 4 {
                let ab: [u8; 4] = bytes[bytes.len() - 4..].try_into().unwrap_or([0; 4]);
                *alpha_out = f64::from(f32::from_le_bytes(ab));
            } else {
                *alpha_out = 1.0;
            }
            return;
        }

        if self.mode == QuantizationMode::ScalarI8 {
            let alpha_offset = bytes.len().saturating_sub(4);
            let n = alpha_offset.min(self.dimension);
            let alpha = if bytes.len() >= 4 {
                let ab: [u8; 4] = bytes[alpha_offset..].try_into().unwrap_or([0; 4]);
                f32::from_le_bytes(ab)
            } else {
                1.0f32
            };
            out.clear();
            out.reserve(self.dimension);
            if M::name() == "lorentz" {
                let scale = alpha / 127.0;
                out.push(1.0);
                let mut norm_sq = 0.0f64;
                for &b in bytes.get(1..n).unwrap_or(&[]) {
                    let v = f32::from(b.cast_signed()) * scale;
                    norm_sq += f64::from(v) * f64::from(v);
                    out.push(v);
                }
                out[0] = (1.0 + norm_sq).sqrt() as f32;
            } else {
                let scale = self.sq8_step(alpha);
                for &b in &bytes[..n] {
                    out.push(f32::from(b.cast_signed()) * scale);
                }
            }
            if out.len() < self.dimension {
                out.resize(self.dimension, 0.0);
            }
            *alpha_out = if self.sq8_scaled {
                1.0
            } else {
                f64::from(alpha)
            };
            return;
        }

        if self.mode == QuantizationMode::AsymmetricHybrid801 && bytes.len() >= 132 {
            out.clear();
            out.reserve(self.dimension);
            for c in bytes[..132].chunks_exact(4) {
                out.push(f32::from_le_bytes([c[0], c[1], c[2], c[3]]));
            }
            let euc_end = bytes.len().saturating_sub(4);
            let euc_bytes = &bytes[132..euc_end];
            // `alpha` is the per-vector tail scale (1 for pre-4.2.5 codes: step 1/127).
            let alpha = if bytes.len() >= 136 {
                f32::from_le_bytes(bytes[euc_end..].try_into().unwrap_or([0, 0, 0x80, 0x3f]))
            } else {
                1.0
            };
            let scale = alpha / 127.0;
            for &b in euc_bytes.iter().take(self.dimension.saturating_sub(33)) {
                out.push(f32::from(b.cast_signed()) * scale);
            }
            if out.len() < self.dimension {
                out.resize(self.dimension, 0.0);
            }
            *alpha_out = 1.0;
            return;
        }

        if self.hybrid_tail() && bytes.len() >= HYBRID_HEAD_BYTES {
            // Exact head, tail decoded in an isometric domain (pairwise distances only).
            out.clear();
            for c in bytes[..HYBRID_HEAD_BYTES].as_chunks::<4>().0 {
                out.push(f32::from_le_bytes(*c));
            }
            let mut tail = Vec::new();
            if let Some(ref rq) = *self.rabitq.load() {
                rq.reconstruct_rotated_into(&bytes[HYBRID_HEAD_BYTES..], &mut tail);
            } else if let Some(ref pq4) = *self.pq4.load() {
                pq4.decode_into(&bytes[HYBRID_HEAD_BYTES..], &mut tail);
            }
            out.extend_from_slice(&tail);
            out.resize(self.dimension, 0.0);
            *alpha_out = 1.0;
            return;
        }
        if self.mode.rabitq_bits().is_some() {
            if let Some(ref rq) = *self.rabitq.load() {
                // Only pairwise distances are taken from these coordinates (RNG pruning), so
                // the rotated, centred decode is enough and skips the inverse FWHT.
                rq.reconstruct_rotated_into(bytes, out);
                *alpha_out = 1.0;
                return;
            }
        }
        if self.mode == QuantizationMode::PQ4 {
            if let Some(ref pq4) = *self.pq4.load() {
                pq4.decode_into(bytes, out);
                *alpha_out = 1.0;
                return;
            }
        }
        if matches!(
            self.mode,
            QuantizationMode::ProductQuantization | QuantizationMode::OPQ
        ) {
            if let Some(ref pq) = *self.pq.load() {
                out.clear();
                out.resize(self.dimension, 0.0);
                let sub_dim = pq.subvector_dim;
                let m = pq.num_subvectors.min(bytes.len());
                for sub_idx in 0..m {
                    let code = bytes[sub_idx] as usize;
                    let sub_offset = sub_idx * sub_dim;
                    let c_offset = (sub_idx * 256 + code) * sub_dim;
                    let copy_len = sub_dim.min(self.dimension.saturating_sub(sub_offset));
                    out[sub_offset..sub_offset + copy_len]
                        .copy_from_slice(&pq.centroids[c_offset..c_offset + copy_len]);
                }
                // OPQ codebooks live in the rotated domain; pairwise distances are
                // rotation-invariant, so the inverse rotation is skipped here.
                *alpha_out = 1.0;
                return;
            }
        }

        QUERY_F64_SCRATCH.with(|cell| {
            let mut buf = cell.borrow_mut();
            self.with_vector_coords(id, &mut buf, |coords| {
                out.clear();
                out.reserve(self.dimension);
                for &c in coords.iter().take(self.dimension) {
                    out.push(c as f32);
                }
                if out.len() < self.dimension {
                    out.resize(self.dimension, 0.0);
                }
            });
        });
        *alpha_out = 1.0;
    }

    /// Extracts node vector coordinates without heap allocation into caller-provided scratch buffer.
    #[allow(clippy::chunks_exact_to_as_chunks)]
    pub fn with_vector_coords<R>(
        &self,
        id: NodeId,
        scratch: &mut Vec<f64>,
        f: impl FnOnce(&[f64]) -> R,
    ) -> R {
        if self.zonal {
            if let Some(zv) = self.zonal_storage.get(&id) {
                match zv.value() {
                    hyperspace_core::vector::ZonalVector::Core(ref i8_coords) => {
                        scratch.resize(self.dimension, 0.0);
                        for (i, &c) in i8_coords.iter().enumerate() {
                            scratch[i] = f64::from(c) / 127.0;
                        }
                        return f(scratch);
                    }
                    hyperspace_core::vector::ZonalVector::Boundary(ref f64_coords) => {
                        return f(f64_coords);
                    }
                }
            }
        }

        if id as usize >= self.storage.count() {
            scratch.resize(self.dimension, 0.0);
            return f(scratch);
        }

        let bytes = self.storage.get(id);
        match self.mode {
            QuantizationMode::ScalarI8 => {
                scratch.resize(self.dimension, 0.0);
                self.decode_sq8(bytes, scratch);
                f(scratch)
            }
            QuantizationMode::None => {
                if self.storage_f32 {
                    let n = (bytes.len().saturating_sub(4) / 4).min(self.dimension);
                    scratch.resize(n, 0.0);
                    for (i, c) in bytes[..n * 4].chunks_exact(4).enumerate() {
                        scratch[i] = f64::from(f32::from_le_bytes([c[0], c[1], c[2], c[3]]));
                    }
                    f(scratch)
                } else {
                    let n = (bytes.len().saturating_sub(8) / 8).min(self.dimension);
                    scratch.resize(n, 0.0);
                    for (i, c) in bytes[..n * 8].chunks_exact(8).enumerate() {
                        scratch[i] =
                            f64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]]);
                    }
                    f(scratch)
                }
            }
            _ => {
                let vec = self.get_vector(id);
                f(&vec.coords)
            }
        }
    }

    // Helper to get HyperVector from id
    pub fn get_vector(&self, id: NodeId) -> HyperVector {
        if self.zonal {
            if let Some(zv) = self.zonal_storage.get(&id) {
                let vector = match zv.value() {
                    hyperspace_core::vector::ZonalVector::Core(ref i8_coords) => {
                        let mut coords = vec![0.0; self.dimension];
                        let mut sq_norm = 0.0;
                        for (i, &c) in i8_coords.iter().enumerate() {
                            let val = f64::from(c) / 127.0;
                            coords[i] = val;
                            sq_norm += val * val;
                        }
                        HyperVector {
                            coords,
                            alpha: if M::name() == "poincare" {
                                1.0 / (1.0 - sq_norm)
                            } else {
                                0.0
                            },
                        }
                    }
                    hyperspace_core::vector::ZonalVector::Boundary(ref f64_coords) => {
                        let mut coords = vec![0.0; self.dimension];
                        coords.copy_from_slice(f64_coords);
                        HyperVector::new_unchecked(coords)
                    }
                };
                return vector;
            }
        }

        // Defensive: Check bounds against the storage backend.
        // During MemTable swaps, a stale internal ID might be used against a fresh storage.
        if id as usize >= self.storage.count() {
            return HyperVector::new_unchecked(vec![0.0; self.dimension]);
        }

        let bytes = self.storage.get(id);
        match self.mode {
            QuantizationMode::ScalarI8 => {
                let mut coords = vec![0.0; self.dimension];
                let alpha = self.decode_sq8(bytes, &mut coords);
                HyperVector { coords, alpha }
            }
            QuantizationMode::None => {
                if self.storage_f32 {
                    let v = HyperVectorF32::from_bytes(bytes);
                    v.to_float64()
                } else {
                    let v = HyperVector::from_bytes(bytes);
                    v.clone()
                }
            }
            QuantizationMode::AsymmetricHybrid801 => {
                let q = HybridQuantizedVector::from_bytes(bytes);
                let mut coords = vec![0.0; self.dimension];
                // Reconstruction: Lorentz part (f32) then Euclidean part (i8, per-vector step)
                let step = q.tail_step();
                for (coord, &val) in coords[..33].iter_mut().zip(q.lorentz.iter()) {
                    *coord = f64::from(val);
                }
                for (coord, &val) in coords[33..].iter_mut().zip(q.euclidean.iter()) {
                    *coord = f64::from(val) * step;
                }
                HyperVector { coords, alpha: 1.0 }
            }
            QuantizationMode::AsymmetricHybridLowBit => {
                assert!(
                    self.dimension == 801,
                    "AsymmetricHybridLowBit requires self.dimension=801"
                );
                let q = HybridLowBitQuantizedVector::from_bytes(bytes);
                let mut coords = vec![0.0; self.dimension];
                for (coord, &val) in coords[..33].iter_mut().zip(q.lorentz.iter()) {
                    *coord = f64::from(val);
                }
                let block_size = 16;
                let euc_dim = self.dimension - 33;
                let num_blocks = euc_dim.div_ceil(16);
                for b in 0..num_blocks {
                    let start = b * block_size;
                    let end = (start + block_size).min(euc_dim);
                    let scale = f64::from(q.scales[b]);
                    let packed_block_offset = b * 8;
                    for i in start..end {
                        let relative_idx = i - start;
                        let pair_idx = relative_idx / 2;
                        let is_second = relative_idx % 2 == 1;

                        let packed_byte = q.euclidean_packed[packed_block_offset + pair_idx];
                        let u_val = if is_second {
                            packed_byte & 0x0F
                        } else {
                            packed_byte >> 4
                        };
                        #[allow(clippy::cast_possible_wrap)]
                        let val = (u_val as i8) - 8;
                        coords[33 + i] = f64::from(val) * scale;
                    }
                }
                HyperVector::new_unchecked(coords)
            }
            QuantizationMode::AsymmetricHybridExtreme => {
                assert!(
                    self.dimension == 801,
                    "AsymmetricHybridExtreme requires self.dimension=801"
                );
                let q = HybridExtremeQuantizedVector::from_bytes(bytes);
                let mut coords = vec![0.0; self.dimension];
                for (coord, &val) in coords[..33].iter_mut().zip(q.lorentz.iter()) {
                    *coord = f64::from(val);
                }
                let scale = f64::from(q.alpha);
                let euc_dim = self.dimension - 33;
                for i in 0..euc_dim {
                    let byte = q.euclidean_bits[i / 8];
                    let bit = (byte >> (i % 8)) & 1;
                    coords[33 + i] = if bit == 1 { scale } else { -scale };
                }
                HyperVector::new_unchecked(coords)
            }
            QuantizationMode::ScalarI4 => {
                let head_dim = if self.dimension == 801 && M::name() == "hybrid" {
                    33
                } else {
                    0
                };
                let q = ScalarI4Vector::from_bytes(bytes, self.dimension, head_dim);
                let coords = q.reconstruct(self.dimension);
                HyperVector::new_unchecked(coords)
            }
            QuantizationMode::Turbo => {
                let head_dim = if self.dimension == 801 && M::name() == "hybrid" {
                    33
                } else {
                    0
                };
                let tail_dim = self.dimension - head_dim;
                let q = hyperspace_core::hybrid::TurboQuantVector::from_bytes(bytes, tail_dim);
                if let Some(tq) = q {
                    HyperVector::new_unchecked(tq.reconstruct(tail_dim))
                } else {
                    HyperVector::new_unchecked(vec![0.0; self.dimension])
                }
            }
            QuantizationMode::Binary => {
                let b = BinaryHyperVector::from_bytes(bytes);
                let mut coords = vec![0.0; self.dimension];
                let val = 1.0 / (self.dimension as f64).sqrt() * 0.99;
                for (i, coord) in coords.iter_mut().enumerate() {
                    let byte_idx = i / 8;
                    let bit_idx = i % 8;
                    if (b.bits[byte_idx] >> bit_idx) & 1 == 1 {
                        *coord = val;
                    } else {
                        *coord = -val;
                    }
                }
                HyperVector {
                    coords,
                    alpha: f64::from(b.alpha),
                }
            }
            QuantizationMode::Ternary => {
                let head_dim = if self.dimension == 801 && M::name() == "hybrid" {
                    33
                } else {
                    0
                };
                let t = hyperspace_core::vector::TernaryHyperVector::from_bytes(
                    bytes,
                    self.dimension,
                    head_dim,
                );
                let coords = t.reconstruct(self.dimension);
                HyperVector {
                    coords,
                    alpha: f64::from(t.alpha),
                }
            }
            QuantizationMode::ProductQuantization | QuantizationMode::OPQ => {
                if let Some(ref pq) = *self.pq.load() {
                    let enc = hyperspace_core::pq::PQVector::from_bytes(bytes);
                    let dec = pq.decode(&enc);
                    let coords: Vec<f64> = dec.into_iter().map(f64::from).collect();
                    HyperVector::new_unchecked(coords)
                } else {
                    HyperVector::new_unchecked(vec![0.0; self.dimension])
                }
            }
            QuantizationMode::RaBitQ
            | QuantizationMode::RaBitQ4
            | QuantizationMode::RaBitQ2
            | QuantizationMode::PQ4 => {
                let mut rec = Vec::with_capacity(self.dimension);
                let code = if self.hybrid_tail() && bytes.len() >= HYBRID_HEAD_BYTES {
                    for c in bytes[..HYBRID_HEAD_BYTES].as_chunks::<4>().0 {
                        rec.push(f32::from_le_bytes(*c));
                    }
                    &bytes[HYBRID_HEAD_BYTES..]
                } else {
                    bytes
                };
                let mut tail = Vec::new();
                if let Some(ref rq) = *self.rabitq.load() {
                    rq.reconstruct_into(code, &mut tail);
                } else if let Some(ref pq4) = *self.pq4.load() {
                    pq4.decode_into(code, &mut tail);
                }
                rec.extend_from_slice(&tail);
                rec.resize(self.dimension, 0.0);
                HyperVector::new_unchecked(rec.into_iter().map(f64::from).collect())
            }
        }
    }

    pub fn get_vector_original(&self, id: NodeId) -> HyperVector {
        if self.mode == QuantizationMode::Turbo {
            let bytes = self.storage.get(id);
            let head_dim = if self.dimension == 801 && M::name() == "hybrid" {
                33
            } else {
                0
            };
            let tail_dim = self.dimension - head_dim;
            let q = hyperspace_core::hybrid::TurboQuantVector::from_bytes(bytes, tail_dim);
            if let Some(tq) = q {
                HyperVector::new_unchecked(tq.reconstruct_unrotated(tail_dim))
            } else {
                HyperVector::new_unchecked(vec![0.0; self.dimension])
            }
        } else if self.mode == QuantizationMode::Binary {
            let v = self.get_vector(id);
            let mut c_f32: Vec<f32> = v.coords.iter().map(|&x| x as f32).collect();
            hyperspace_core::turbo_rot::unrotate_vector_in_place(&mut c_f32);
            let unrotated: Vec<f64> = c_f32.into_iter().map(|x| x as f64).collect();
            HyperVector::new_unchecked(unrotated)
        } else if self.mode == QuantizationMode::Ternary {
            let bytes = self.storage.get(id);
            let head_dim = if self.dimension == 801 && M::name() == "hybrid" {
                33
            } else {
                0
            };
            let t = hyperspace_core::vector::TernaryHyperVector::from_bytes(
                bytes,
                self.dimension,
                head_dim,
            );
            let coords = t.reconstruct_unrotated(self.dimension);
            HyperVector {
                coords,
                alpha: f64::from(t.alpha),
            }
        } else {
            self.get_vector(id)
        }
    }

    // Insert with Metadata
    pub fn insert_to_storage(&self, vector: &[f64]) -> Result<u32, String> {
        // Validate against Metric logic (Poincare checks bounds, Euclidean doesn't)
        M::validate(vector)?;

        if self.zonal {
            let id = self.node_counter.fetch_add(1, Ordering::SeqCst);
            let zv = hyperspace_core::vector::ZonalVector::new_zonal(vector);
            self.zonal_storage.insert(id, zv);
            return Ok(id);
        }

        if self.mode == QuantizationMode::None && self.storage_f32 {
            let alpha_f32 = if M::name() == "poincare" {
                let sq_norm: f64 = vector.iter().map(|&x| x * x).sum();
                (1.0 / (1.0 - sq_norm)) as f32
            } else {
                1.0f32
            };
            let new_id = BYTES_SCRATCH.with(|cell| -> Result<u32, String> {
                let mut buf = cell.borrow_mut();
                buf.clear();
                buf.reserve(vector.len() * 4 + 4);
                for &c in vector {
                    buf.extend_from_slice(&(c as f32).to_le_bytes());
                }
                buf.extend_from_slice(&alpha_f32.to_le_bytes());
                let _g = self.append_lock.lock();
                let id = self.storage.append(&buf)?;
                let new_level = self.random_level();
                self.layer0.ensure(id);
                let pushed_id = self.nodes.push(Node::new(id, new_level));
                debug_assert_eq!(id as usize, pushed_id);
                Ok(id)
            })?;
            if self.spatial_index.indexed_count() > 0 {
                self.spatial_index.insert_vector(new_id, vector);
            }
            return Ok(new_id);
        }

        // Create vector (we already validated)
        let q_vec_full = Self::build_hyper_vector(vector.to_vec());
        // Trained modes: encode + append under the shared calibration gate so an online
        // quantizer swap can never miss a code written with the previous codebook.
        let _calibration_guard = self
            .mode
            .needs_training()
            .then(|| self.calibration_gate.read());

        let q_bytes = self.encode_for_storage(&q_vec_full)?;

        // Guarantee that storage sequence and boxcar sequence strictly match
        let new_id = {
            let _g = self.append_lock.lock();
            let id = self.storage.append(&q_bytes)?;

            let new_level = self.random_level();
            self.layer0.ensure(id);
            let pushed_id = self.nodes.push(Node::new(id, new_level));
            debug_assert_eq!(id as usize, pushed_id);
            id
        };

        if self.spatial_index.indexed_count() > 0 {
            self.spatial_index.insert_vector(new_id, vector);
        }
        Ok(new_id)
    }

    /// Storage encoding of a validated vector for this index's quantization mode (shared
    /// by inserts and updates). Trained modes must hold the calibration gate.
    pub(crate) fn encode_for_storage(&self, v: &HyperVector) -> Result<Vec<u8>, String> {
        let hybrid_head = if self.dimension == 801 && M::name() == "hybrid" {
            33
        } else {
            0
        };
        let require_801 = |name: &str| {
            if self.dimension == 801 {
                Ok(())
            } else {
                Err(format!("{name} requires dimension 801"))
            }
        };
        Ok(match self.mode {
            QuantizationMode::ScalarI8 => if M::name() == "lorentz" {
                QuantizedHyperVector::from_float_lorentz(v)
            } else if self.sq8_scaled {
                QuantizedHyperVector::from_float_scaled(v)
            } else {
                QuantizedHyperVector::from_float(v, self.config.is_anisotropic_enabled())
            }
            .as_bytes(),
            QuantizationMode::AsymmetricHybrid801 => {
                if v.coords.len() <= HYBRID_HEAD {
                    return Err("AsymmetricHybrid801 requires more than 33 dimensions".into());
                }
                HybridQuantizedVector::from_float(v, HYBRID_HEAD, v.coords.len() - HYBRID_HEAD)
                    .as_bytes()
            }
            QuantizationMode::AsymmetricHybridLowBit => {
                require_801("AsymmetricHybridLowBit")?;
                HybridLowBitQuantizedVector::from_float(v, 33, v.coords.len() - 33).as_bytes()
            }
            QuantizationMode::AsymmetricHybridExtreme => {
                require_801("AsymmetricHybridExtreme")?;
                HybridExtremeQuantizedVector::from_float(v, 33, v.coords.len() - 33).as_bytes()
            }
            QuantizationMode::ScalarI4 => ScalarI4Vector::from_float(v, hybrid_head).as_bytes(),
            QuantizationMode::Turbo => {
                hyperspace_core::hybrid::TurboQuantVector::from_float(v, hybrid_head).as_bytes()
            }
            QuantizationMode::None if self.storage_f32 => {
                HyperVectorF32::from_float64(v).as_bytes()
            }
            QuantizationMode::None => v.as_bytes(),
            QuantizationMode::Binary => BinaryHyperVector::from_float(v).as_bytes(),
            QuantizationMode::Ternary => {
                hyperspace_core::vector::TernaryHyperVector::from_float(v, hybrid_head).as_bytes()
            }
            QuantizationMode::ProductQuantization | QuantizationMode::OPQ => {
                let q_f32: Vec<f32> = v.coords.iter().map(|&x| x as f32).collect();
                let pq_guard = self.pq.load();
                let pq = pq_guard
                    .as_ref()
                    .ok_or_else(|| "PQ quantizer must be initialized".to_string())?;
                pq.encode(&q_f32).to_bytes()
            }
            QuantizationMode::RaBitQ
            | QuantizationMode::RaBitQ4
            | QuantizationMode::RaBitQ2
            | QuantizationMode::PQ4 => self.encode_code(&v.coords),
        })
    }

    /// Update existing vector in storage (for upsert)
    pub fn update_storage(&self, id: u32, vector: &[f64]) -> Result<u32, String> {
        let arr = vector.to_vec();

        // Validate against Metric logic
        M::validate(&arr)?;

        if self.zonal {
            let zv = hyperspace_core::vector::ZonalVector::new_zonal(&arr);
            self.zonal_storage.insert(id, zv);
            return Ok(id);
        }

        // Same constructor as `insert_to_storage` (alpha = 1 outside Poincaré): updated and
        // inserted vectors must encode identically.
        let q_vec_full = Self::build_hyper_vector(arr);
        let _calibration_guard = self
            .mode
            .needs_training()
            .then(|| self.calibration_gate.read());
        self.storage
            .update(id, &self.encode_for_storage(&q_vec_full)?)?;
        // FlatLayer0Segment caches a copy of vector bytes; drop it so searches read the updated vector.
        self.flat_l0.store(None);
        if self.spatial_index.indexed_count() > 0 {
            self.spatial_index.insert_vector(id, vector);
        }
        Ok(id)
    }
}
