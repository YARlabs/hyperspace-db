#![warn(clippy::pedantic)]
#![allow(unknown_lints)]
#![allow(clippy::missing_errors_doc)]
#![allow(clippy::module_name_repetitions)]
#![allow(clippy::must_use_candidate)]
#![allow(clippy::missing_panics_doc)]
#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::cast_precision_loss)]
#![allow(clippy::too_many_lines)]
#![allow(clippy::future_not_send)]
#![allow(clippy::doc_markdown)]
#![allow(clippy::type_complexity)]
#![allow(clippy::cast_sign_loss)]
#![allow(clippy::unused_async)]
#![allow(clippy::unused_async_trait_impl)]
#![allow(clippy::map_unwrap_or)]
#![allow(clippy::ignored_unit_patterns)]
#![allow(clippy::uninlined_format_args)]
#![allow(clippy::ineffective_open_options)]
#![allow(clippy::collapsible_else_if)]
#![allow(clippy::collapsible_if)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::items_after_statements)]
#![allow(clippy::trivially_copy_pass_by_ref)]
#![allow(clippy::match_same_arms)]
#![allow(clippy::result_large_err)]
#![allow(clippy::assert_is_empty)]
#![allow(clippy::needless_bool)]
#![allow(clippy::redundant_closure_for_method_calls)]
#![allow(clippy::cast_lossless)]
#![allow(clippy::cast_possible_wrap)]
#![allow(clippy::unnecessary_map_or)]
#![allow(clippy::case_sensitive_file_extension_comparisons)]
#![allow(clippy::if_not_else)]
#![allow(clippy::needless_range_loop)]
#![allow(clippy::similar_names)]

pub mod audit_log;
pub mod auth;
pub mod backup;
pub mod chunk_backend;
pub mod chunk_searcher;
pub mod chunks;
pub mod collection;
pub mod exact_store;
pub mod gossip;
mod grpc;
pub mod http_server;
pub mod manager;
mod memtable;
pub mod meta_router;
pub mod migration;
pub mod numa;
pub mod plugin_cli;
pub mod replication;
pub mod security;
pub mod semantic_compactor;
pub mod server_args;
mod shard_open;
mod shard_storage;
mod shard_writes;
pub mod sharded_engine;
mod startup;
pub mod storage_util;
pub mod sync;
#[cfg(test)]
pub mod tests;
pub mod tribunal;
mod tuning;
pub mod upgrade;
mod user_graph;
pub mod wave;
pub mod write_buffer;
pub use hyperspace_pdk;

pub use crate::server_args::Args;
pub use grpc::{GrpcRequestContext, HyperspaceService};
pub use startup::{main_entry, start_server};
