#![recursion_limit = "512"]
#![cfg_attr(all(feature = "nightly-simd", has_nightly), feature(portable_simd))]
#![warn(clippy::pedantic)]
#![allow(clippy::missing_errors_doc)]
#![allow(clippy::module_name_repetitions)]
#![allow(clippy::must_use_candidate)]
#![allow(clippy::inline_always)]
#![allow(clippy::similar_names)]
#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::items_after_statements)]
#![allow(clippy::needless_range_loop)]
#![allow(clippy::cast_lossless)]
#![allow(clippy::cast_precision_loss)]
#![allow(clippy::doc_markdown)]
#![allow(clippy::many_single_char_names)]
#![allow(clippy::unsafe_derive_deserialize)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::bool_to_int_with_if)]
#![allow(clippy::redundant_closure_for_method_calls)]
#![allow(clippy::uninlined_format_args)]
#![allow(clippy::unreadable_literal)]
#![allow(unknown_lints)]
#![allow(clippy::assert_is_empty)]
#![allow(clippy::needless_bool)]

pub mod bm25;
mod collection;
pub mod config;
mod filter;
pub mod gpu;
pub mod graph;
pub mod gromov;
pub mod hybrid;
mod metric;
pub mod optim;
pub mod pq;
pub mod pq4;
pub mod rabitq;
pub mod region;
pub mod rerank;
pub mod simd;
pub mod turbo_rot;
pub mod vector;
pub mod wasserstein;

pub use bm25::*;
pub use collection::*;
pub use config::GlobalConfig;
pub use filter::*;
pub use graph::*;
pub use hybrid::{HybridExtremeQuantizedVector, HybridMetric};
pub use metric::*;
pub use pq::{PQLookupTable, PQVector, ProductQuantizer};
pub use vector::{BinaryHyperVector, HyperVector, QuantizedHyperVector, TernaryHyperVector};

/// Prints which instruction set the distance kernels chose for this CPU.
pub fn check_simd() {
    println!("⚡ SIMD kernels: {}", simd::backend().name());
}

#[cfg(test)]
mod hybrid_tests;

#[cfg(test)]
mod tests;

pub type HyperFloat = f64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum QuantizationMode {
    None,
    ScalarI8,
    Binary,
    AsymmetricHybrid801,
    AsymmetricHybridLowBit,
    AsymmetricHybridExtreme,
    ScalarI4,
    Turbo,
    ProductQuantization,
    OPQ,
    Ternary,
    /// RaBitQ: 1-bit code + norm + unbiased estimator correction (L2 / cosine).
    RaBitQ,
    /// 4-bit Product Quantization with an L1-resident fast-scan LUT.
    PQ4,
    /// Extended RaBitQ, 4 bits per dimension (int8 dot-product estimator, L2 / cosine).
    RaBitQ4,
    /// Extended RaBitQ, 2 bits per dimension (L2 / cosine).
    RaBitQ2,
}

impl QuantizationMode {
    /// Modes whose codebook / centroid is learned from data (`RebuildIndex`, vacuum or
    /// online auto-calibration). Before training they use a data-independent default
    /// codebook, which costs recall (PQ4 / PQ / OPQ) but stays usable.
    #[must_use]
    pub const fn needs_training(self) -> bool {
        matches!(
            self,
            Self::ProductQuantization
                | Self::OPQ
                | Self::RaBitQ
                | Self::PQ4
                | Self::RaBitQ4
                | Self::RaBitQ2
        )
    }

    /// RaBitQ family (1-bit classic or extended), with its bits per dimension.
    #[must_use]
    pub const fn rabitq_bits(self) -> Option<u8> {
        match self {
            Self::RaBitQ => Some(1),
            Self::RaBitQ2 => Some(2),
            Self::RaBitQ4 => Some(4),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum StorageMode {
    Performance, // Default: Huge single HNSW index, high RAM usage, max speed.
    Tiered,      // LSM Mode: Frequent WAL-to-Chunk flushes, minimizes RAM.
}
