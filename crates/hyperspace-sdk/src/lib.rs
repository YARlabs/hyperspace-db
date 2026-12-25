#![cfg_attr(all(feature = "nightly-simd", has_nightly), feature(portable_simd))]
#![allow(clippy::many_single_char_names)]
#![allow(clippy::pedantic)]
#![allow(clippy::result_large_err)]

mod collections;
#[cfg(feature = "embedders")]
mod embedder;
mod encryption;
pub mod fuzzy;
mod graph;
pub mod gromov;
pub mod math;
mod options;
mod points;
mod search;
mod server;

#[cfg(feature = "embedders")]
pub use embedder::*;
pub use hyperspace_proto::hyperspace::database_client::DatabaseClient;
pub use hyperspace_proto::hyperspace::{
    filter, BatchInsertRequest, BatchSearchRequest, CollectionSchema, CollectionSummary,
    CountRequest, DurabilityLevel, EdgeItem, EventMessage, EventSubscriptionRequest, EventType,
    Filter, FilterAnd, FilterNot, FilterOr, FindSemanticClustersRequest,
    FindSemanticClustersResponse, GetConceptParentsRequest, GetConceptParentsResponse,
    GetNeighborsRequest, GetNeighborsResponse, GetNodeRequest, GetPointsRequest,
    GetSubsumptionTreeRequest, GetSubsumptionTreeResponse, GraphNode, InBall, InBox, InCone,
    InduceEdgesRequest, InduceEdgesResponse, InsertRequest, InsertTextRequest, LinkBatchRequest,
    LinkBatchResponse, LinkRequest, Match, MetadataInductionRuleProto, MrlLayer, Prefix, Range,
    ScrollRequest, SearchRequest, SearchResponse, SearchResult, SearchResult as ResultItem,
    SearchTextRequest, SyncPushResponse, SyncVectorData, TraverseRequest, TraverseResponse,
    UnlinkRequest, UpdatePayloadRequest, VectorComponent, VectorData, VectorizeRequest,
    VectorizeResponse, VerifyGenerationRequest, VerifyGenerationResponse,
};
pub use options::{create_collection_metadata, CollectionSchemaBuilder, SearchOptions};
pub use server::ExtensionClient;

use crate::encryption::EncryptionContext;
use tonic::codegen::InterceptedService;
use tonic::service::Interceptor;
use tonic::transport::Channel;
use tonic::{Request, Status};

/// Lightweight ego-graph result returned by [`Client::explore_graph`].
#[derive(Debug, Clone)]
pub struct EgoGraphNode {
    pub id: u32,
    pub metadata: std::collections::HashMap<String, String>,
    pub edge_types: Vec<i32>,
}

/// Result of [`Client::explore_graph`]: a centre node id and a list of neighbouring nodes.
#[derive(Debug, Clone)]
pub struct EgoGraph {
    pub center_id: u32,
    pub nodes: Vec<EgoGraphNode>,
}

/// Result of mathematically verifying an LLM-generated answer against source context vectors.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "embedders", derive(serde::Serialize, serde::Deserialize))]
pub struct VerificationResult {
    /// Normalized geometric confidence score between 0.0 and 1.0 indicating how well
    /// the answer adheres to the topological boundaries of the source context.
    pub trust_score: f64,
    /// Boolean flag indicating whether the generation semantically breaks the topological/geometric
    /// boundaries of the source context (trust_score below threshold or invalid boundary).
    pub is_hallucination: bool,
    /// Whether the generation is topologically valid within the geometric boundaries.
    pub is_valid: bool,
    /// Minimum geometric distance to context chunks.
    pub min_distance: f64,
    /// Average geometric distance to context chunks.
    pub avg_distance: f64,
    /// Geodesic distance in the context neighborhood graph.
    pub geodesic_distance: f64,
    /// Number of geodesic hops traversed in the neighborhood graph.
    pub geodesic_hops: u32,
    /// Whether Lorentz causal cone or directional boundaries are satisfied.
    pub cone_satisfied: bool,
    /// Diagnostic details or explanation from the tribunal verification engine.
    pub details: String,
    /// Resolved context chunk IDs.
    pub resolved_context_ids: Vec<u32>,
}

#[derive(Clone)]
pub struct AuthInterceptor {
    api_key: Option<String>,
    user_id: Option<String>,
}

impl Interceptor for AuthInterceptor {
    fn call(&mut self, mut request: Request<()>) -> Result<Request<()>, Status> {
        if let Some(key) = &self.api_key {
            let token = key
                .parse()
                .map_err(|_| Status::invalid_argument("Invalid API Key format"))?;
            request.metadata_mut().insert("x-api-key", token);
        }
        if let Some(uid) = &self.user_id {
            let token = uid
                .parse()
                .map_err(|_| Status::invalid_argument("Invalid User ID format"))?;
            request.metadata_mut().insert("x-hyperspace-user-id", token);
        }
        Ok(request)
    }
}

pub struct Client {
    inner: DatabaseClient<InterceptedService<Channel, AuthInterceptor>>,
    #[cfg(feature = "embedders")]
    embedder: Option<Box<dyn Embedder>>,
    collection_keys: std::sync::Arc<parking_lot::RwLock<std::collections::HashMap<String, String>>>,
    encryption_contexts: std::sync::Arc<
        parking_lot::RwLock<std::collections::HashMap<String, std::sync::Arc<EncryptionContext>>>,
    >,
    collection_metrics:
        std::sync::Arc<parking_lot::RwLock<std::collections::HashMap<String, String>>>,
    collection_noise_sigmas:
        std::sync::Arc<parking_lot::RwLock<std::collections::HashMap<String, f64>>>,
    collection_schemas:
        std::sync::Arc<parking_lot::RwLock<std::collections::HashMap<String, CollectionSchema>>>,
    /// Send vectors as `repeated float` (`vector_f32`): half the wire size of
    /// `repeated double`. Requires HyperspaceDB server >= 4.2.5.
    compact_vectors: bool,
}

/// Moves a request's `vector` into the compact `vector_f32` field.
trait CompactVector: Sized {
    fn compact(self, enabled: bool) -> Self;
}

macro_rules! impl_compact_vector {
    ($($t:ty),*) => {$(
        impl CompactVector for $t {
            #[inline]
            fn compact(mut self, enabled: bool) -> Self {
                if enabled && !self.vector.is_empty() {
                    #[allow(clippy::cast_possible_truncation)]
                    {
                        self.vector_f32 = self.vector.iter().map(|&x| x as f32).collect();
                    }
                    self.vector = Vec::new();
                }
                self
            }
        }
    )*};
}

impl_compact_vector!(InsertRequest, VectorData, SearchRequest);

impl Clone for Client {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
            #[cfg(feature = "embedders")]
            embedder: None,
            collection_keys: self.collection_keys.clone(),
            encryption_contexts: self.encryption_contexts.clone(),
            collection_metrics: self.collection_metrics.clone(),
            collection_noise_sigmas: self.collection_noise_sigmas.clone(),
            collection_schemas: self.collection_schemas.clone(),
            compact_vectors: self.compact_vectors,
        }
    }
}

impl Client {
    #[inline]
    fn vec_f32_to_f64(vector: &[f32]) -> Vec<f64> {
        vector.iter().map(|&x| f64::from(x)).collect()
    }

    /// Connects to the `HyperspaceDB` server.
    ///
    /// # Errors
    /// Returns error if connection fails.
    pub async fn connect(
        dst: String,
        api_key: Option<String>,
        user_id: Option<String>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let effective_dst = if let Ok(uri) = dst.parse::<tonic::transport::Uri>() {
            if let Some(host) = uri.host() {
                let port = uri.port_u16().unwrap_or(50051);
                if let Ok(mut addrs) = tokio::net::lookup_host(format!("{}:{}", host, port)).await {
                    if let Some(ipv4) = addrs.find(|a| a.is_ipv4()) {
                        let scheme = uri.scheme_str().unwrap_or("http");
                        format!("{}://{}", scheme, ipv4)
                    } else {
                        dst
                    }
                } else {
                    dst
                }
            } else {
                dst
            }
        } else {
            dst
        };

        let channel = Channel::from_shared(effective_dst)?
            .tcp_keepalive(Some(std::time::Duration::from_secs(30)))
            .tcp_nodelay(true)
            .keep_alive_while_idle(true)
            .connect_timeout(std::time::Duration::from_secs(10))
            .connect()
            .await?;

        let interceptor = AuthInterceptor { api_key, user_id };
        let client = DatabaseClient::with_interceptor(channel, interceptor)
            .max_decoding_message_size(64 * 1024 * 1024) // 64MB
            .max_encoding_message_size(64 * 1024 * 1024); // 64MB

        Ok(Self {
            inner: client,
            #[cfg(feature = "embedders")]
            embedder: None,
            collection_keys: std::sync::Arc::new(parking_lot::RwLock::new(
                std::collections::HashMap::new(),
            )),
            encryption_contexts: std::sync::Arc::new(parking_lot::RwLock::new(
                std::collections::HashMap::new(),
            )),
            collection_metrics: std::sync::Arc::new(parking_lot::RwLock::new(
                std::collections::HashMap::new(),
            )),
            collection_noise_sigmas: std::sync::Arc::new(parking_lot::RwLock::new(
                std::collections::HashMap::new(),
            )),
            collection_schemas: std::sync::Arc::new(parking_lot::RwLock::new(
                std::collections::HashMap::new(),
            )),
            compact_vectors: false,
        })
    }

    /// Sends vectors as compact `repeated float` (`vector_f32`) instead of `repeated double`
    /// (half the wire size and decode cost). Requires HyperspaceDB server >= 4.2.5.
    #[must_use]
    pub fn with_compact_vectors(mut self, enabled: bool) -> Self {
        self.compact_vectors = enabled;
        self
    }

    #[cfg(feature = "embedders")]
    pub fn set_embedder(&mut self, embedder: Box<dyn Embedder>) {
        self.embedder = Some(embedder);
    }
}

#[cfg(test)]
mod tests;
