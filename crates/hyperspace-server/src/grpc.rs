//! The gRPC API (`hyperspace.Database`).

use crate::manager::CollectionManager;
#[allow(clippy::wildcard_imports)] // one module, split over files
use crate::*;

use hyperspace_pdk::embed::MultiVectorizer;
use hyperspace_proto::hyperspace::database_server::Database;
use hyperspace_proto::hyperspace::{
    metadata_value, BatchInsertRequest, BatchSearchRequest, BatchSearchResponse,
    CollectionStatsRequest, CollectionStatsResponse, ConfigUpdate, CountRequest, CountResponse,
    CreateCollectionRequest, DeleteCollectionRequest, DeleteRequest, DeleteResponse, DiffBucket,
    DigestRequest, DigestResponse, EventMessage, EventSubscriptionRequest, EventType,
    ExtensionInfo, ExtensionProcedureInfo, ExtensionRequest, ExtensionResponse, Filter,
    FindSemanticClustersRequest, FindSemanticClustersResponse, GetConceptParentsRequest,
    GetConceptParentsResponse, GetNeighborsRequest, GetNeighborsResponse, GetNodeRequest,
    GetPointsRequest, GetPointsResponse, GetSubsumptionTreeRequest, GetSubsumptionTreeResponse,
    GraphCluster, GraphNode, HealthCheckResponse, InduceEdgesRequest, InduceEdgesResponse,
    InsertRequest, InsertResponse, InsertTextRequest, LinkBatchRequest, LinkBatchResponse,
    LinkRequest, ListCollectionsResponse, ListExtensionsResponse, MetadataValue, MonitorRequest,
    ScrollRequest, ScrollResponse, SearchMultiCollectionRequest, SearchMultiCollectionResponse,
    SearchRequest, SearchResponse, SearchResult, SearchTextRequest, SyncHandshakeRequest,
    SyncHandshakeResponse, SyncPullRequest, SyncPushResponse, SyncVectorData, SystemStats,
    TraverseRequest, TraverseResponse, UnlinkRequest, UpdatePayloadRequest, VectorData,
    VectorDeletedEvent, VectorInsertedEvent, VectorizeRequest, VectorizeResponse,
    VerifyGenerationRequest, VerifyGenerationResponse,
};
use hyperspace_proto::hyperspace::{replication_log, Empty, ReplicationLog};
use hyperspace_proto::F32Vector;
use tonic::Streaming;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::OnceLock;
use tokio::sync::broadcast;
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tonic::{Request, Response, Status};

mod admin;
mod collections;
mod convert;
mod graph;
mod reads;
mod search;
mod sync;
mod writes;

#[allow(clippy::wildcard_imports)]
use convert::*;
pub(crate) use convert::{build_filters, create_collection_hints};

#[derive(Clone, Debug)]
pub struct GrpcRequestContext {
    pub user_id: String,
    pub is_admin: bool,
    pub role: security::UserRole,
}

fn get_user_id<T>(req: &Request<T>) -> String {
    if let Some(ctx) = req.extensions().get::<GrpcRequestContext>() {
        ctx.user_id.clone()
    } else {
        req.metadata()
            .get("x-hyperspace-user-id")
            .and_then(|v| v.to_str().ok())
            .map_or_else(
                || "default_admin".to_string(),
                std::string::ToString::to_string,
            )
    }
}

fn get_grpc_ctx<T>(req: &Request<T>) -> GrpcRequestContext {
    req.extensions()
        .get::<GrpcRequestContext>()
        .cloned()
        .unwrap_or_else(|| GrpcRequestContext {
            user_id: get_user_id(req),
            is_admin: true,
            role: security::UserRole::Admin,
        })
}

fn resolve_collection(
    ctx: &GrpcRequestContext,
    req_col: &str,
    required: security::UserRole,
) -> Result<(String, String), Status> {
    let col_raw = if req_col.is_empty() {
        "default"
    } else {
        req_col
    };
    let (owner, col_name) = if let Some((o, c)) = col_raw.split_once('/') {
        (o.to_string(), c.to_string())
    } else {
        (ctx.user_id.clone(), col_raw.to_string())
    };

    if !security::check_access(&ctx.user_id, &owner, &col_name, required) {
        return Err(Status::permission_denied(format!(
            "Access denied to collection '{owner}/{col_name}'"
        )));
    }

    Ok((owner, col_name))
}

#[cfg(feature = "depin")]
fn verify_grpc_ticket<T>(
    billing: &hyperspace_billing::BillingContext,
    req: &tonic::Request<T>,
) -> Result<(), tonic::Status> {
    // 1. Get the ticket from metadata
    let ticket_header = match req.metadata().get("x-hs-ticket") {
        Some(val) => match val.to_str() {
            Ok(s) => s,
            Err(_) => {
                return Err(tonic::Status::unauthenticated(
                    "x-hs-ticket metadata is not a valid string",
                ))
            }
        },
        None => {
            return Err(tonic::Status::unauthenticated(
                "Missing x-hs-ticket metadata",
            ))
        }
    };

    // 2. Decode the ticket from base64
    use base64::{engine::general_purpose::STANDARD, Engine};
    let ticket_bytes = match STANDARD.decode(ticket_header) {
        Ok(bytes) => bytes,
        Err(e) => {
            return Err(tonic::Status::unauthenticated(format!(
                "Failed to base64-decode x-hs-ticket: {e}"
            )))
        }
    };

    // 3. Deserialize JSON SignedTicket
    let ticket: hyperspace_billing::SignedTicket = match serde_json::from_slice(&ticket_bytes) {
        Ok(t) => t,
        Err(e) => {
            return Err(tonic::Status::unauthenticated(format!(
                "Failed to deserialize SignedTicket JSON: {e}"
            )))
        }
    };

    // 4. Verify the ticket
    let mut verifier = billing
        .ticket_verifier
        .lock()
        .map_err(|_| tonic::Status::internal("Internal error locking ticket verifier"))?;
    if let Err(e) = verifier.verify(&ticket) {
        return Err(tonic::Status::unauthenticated(format!(
            "Ticket verification failed: {e}"
        )));
    }

    // 5. Store verified ticket in PendingTicketStore
    if let Err(e) = billing.ticket_store.push(&ticket) {
        return Err(tonic::Status::internal(format!(
            "Failed to persist SignedTicket to redb queue: {e}"
        )));
    }

    Ok(())
}

pub struct HyperspaceService {
    pub(crate) manager: Arc<CollectionManager>,
    pub(crate) replication_tx: broadcast::Sender<replication::Event>,
    pub(crate) role: String,
    pub(crate) replication_allowed: bool,
    pub(crate) vectorizer: Option<Arc<MultiVectorizer>>,
    #[cfg(feature = "depin")]
    pub billing: Option<hyperspace_billing::BillingContext>,
    #[cfg(feature = "depin")]
    pub is_full: Arc<std::sync::atomic::AtomicBool>,
}

#[tonic::async_trait]
// Every method is implemented in the submodule of its area; a trait allows one impl block only.
impl Database for HyperspaceService {
    // --- Collection Management ---

    async fn create_collection(
        &self,
        request: Request<CreateCollectionRequest>,
    ) -> Result<Response<hyperspace_proto::hyperspace::StatusResponse>, Status> {
        Self::create_collection(self, request).await
    }

    async fn delete_collection(
        &self,
        request: Request<DeleteCollectionRequest>,
    ) -> Result<Response<hyperspace_proto::hyperspace::StatusResponse>, Status> {
        Self::delete_collection(self, request).await
    }

    async fn freeze_collection(
        &self,
        request: Request<hyperspace_proto::hyperspace::FreezeCollectionRequest>,
    ) -> Result<Response<hyperspace_proto::hyperspace::StatusResponse>, Status> {
        Self::freeze_collection(self, request).await
    }

    async fn unfreeze_collection(
        &self,
        request: Request<hyperspace_proto::hyperspace::UnfreezeCollectionRequest>,
    ) -> Result<Response<hyperspace_proto::hyperspace::StatusResponse>, Status> {
        Self::unfreeze_collection(self, request).await
    }

    async fn list_collections(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<ListCollectionsResponse>, Status> {
        Self::list_collections(self, _request).await
    }

    async fn get_collection_stats(
        &self,
        request: Request<CollectionStatsRequest>,
    ) -> Result<Response<CollectionStatsResponse>, Status> {
        Self::get_collection_stats(self, request).await
    }

    // --- Data Plane ---

    async fn insert(
        &self,
        request: Request<InsertRequest>,
    ) -> Result<Response<InsertResponse>, Status> {
        Self::insert(self, request).await
    }

    async fn batch_insert(
        &self,
        request: Request<BatchInsertRequest>,
    ) -> Result<Response<InsertResponse>, Status> {
        Self::batch_insert(self, request).await
    }

    async fn insert_text(
        &self,
        request: Request<InsertTextRequest>,
    ) -> Result<Response<InsertResponse>, Status> {
        Self::insert_text(self, request).await
    }

    async fn vectorize(
        &self,
        request: Request<VectorizeRequest>,
    ) -> Result<Response<VectorizeResponse>, Status> {
        Self::vectorize(self, request).await
    }

    async fn search_text(
        &self,
        request: Request<SearchTextRequest>,
    ) -> Result<Response<SearchResponse>, Status> {
        Self::search_text(self, request).await
    }

    async fn delete(
        &self,
        request: Request<DeleteRequest>,
    ) -> Result<Response<DeleteResponse>, Status> {
        Self::delete(self, request).await
    }

    async fn search(
        &self,
        request: Request<SearchRequest>,
    ) -> Result<Response<SearchResponse>, Status> {
        Self::search(self, request).await
    }

    async fn search_batch(
        &self,
        request: Request<BatchSearchRequest>,
    ) -> Result<Response<BatchSearchResponse>, Status> {
        Self::search_batch(self, request).await
    }

    async fn search_multi_collection(
        &self,
        request: Request<SearchMultiCollectionRequest>,
    ) -> Result<Response<SearchMultiCollectionResponse>, Status> {
        Self::search_multi_collection(self, request).await
    }

    async fn get_node(
        &self,
        request: Request<GetNodeRequest>,
    ) -> Result<Response<GraphNode>, Status> {
        Self::get_node(self, request).await
    }

    async fn get_neighbors(
        &self,
        request: Request<GetNeighborsRequest>,
    ) -> Result<Response<GetNeighborsResponse>, Status> {
        Self::get_neighbors(self, request).await
    }

    async fn get_concept_parents(
        &self,
        request: Request<GetConceptParentsRequest>,
    ) -> Result<Response<GetConceptParentsResponse>, Status> {
        Self::get_concept_parents(self, request).await
    }

    async fn traverse(
        &self,
        request: Request<TraverseRequest>,
    ) -> Result<Response<TraverseResponse>, Status> {
        Self::traverse(self, request).await
    }

    async fn find_semantic_clusters(
        &self,
        request: Request<FindSemanticClustersRequest>,
    ) -> Result<Response<FindSemanticClustersResponse>, Status> {
        Self::find_semantic_clusters(self, request).await
    }

    type MonitorStream = ReceiverStream<Result<SystemStats, Status>>;

    async fn monitor(
        &self,
        _request: Request<MonitorRequest>,
    ) -> Result<Response<Self::MonitorStream>, Status> {
        Self::monitor(self, _request).await
    }

    type ReplicateStream = ReceiverStream<Result<ReplicationLog, Status>>;
    type SubscribeToEventsStream = ReceiverStream<Result<EventMessage, Status>>;
    type SyncPullStream = ReceiverStream<Result<SyncVectorData, Status>>;

    async fn get_digest(
        &self,
        request: Request<DigestRequest>,
    ) -> Result<Response<DigestResponse>, Status> {
        Self::get_digest(self, request).await
    }

    async fn replicate(
        &self,
        request: Request<hyperspace_proto::hyperspace::ReplicationRequest>,
    ) -> Result<Response<Self::ReplicateStream>, Status> {
        Self::replicate(self, request).await
    }

    async fn subscribe_to_events(
        &self,
        request: Request<EventSubscriptionRequest>,
    ) -> Result<Response<Self::SubscribeToEventsStream>, Status> {
        Self::subscribe_to_events(self, request).await
    }

    async fn trigger_snapshot(
        &self,
        _request: Request<hyperspace_proto::hyperspace::Empty>,
    ) -> Result<Response<hyperspace_proto::hyperspace::StatusResponse>, Status> {
        Self::trigger_snapshot(self, _request).await
    }

    async fn trigger_vacuum(
        &self,
        _request: Request<hyperspace_proto::hyperspace::Empty>,
    ) -> Result<Response<hyperspace_proto::hyperspace::StatusResponse>, Status> {
        Self::trigger_vacuum(self, _request).await
    }

    async fn trigger_reconsolidation(
        &self,
        request: Request<hyperspace_proto::hyperspace::ReconsolidationRequest>,
    ) -> Result<Response<hyperspace_proto::hyperspace::StatusResponse>, Status> {
        Self::trigger_reconsolidation(self, request).await
    }

    async fn rebuild_index(
        &self,
        request: Request<hyperspace_proto::hyperspace::RebuildIndexRequest>,
    ) -> Result<Response<hyperspace_proto::hyperspace::StatusResponse>, Status> {
        Self::rebuild_index(self, request).await
    }

    async fn configure(
        &self,
        request: Request<ConfigUpdate>,
    ) -> Result<Response<hyperspace_proto::hyperspace::StatusResponse>, Status> {
        Self::configure(self, request).await
    }

    // ─── Delta Sync RPCs (Task 2.1) ─────────────────────────────────────────

    async fn sync_handshake(
        &self,
        request: Request<SyncHandshakeRequest>,
    ) -> Result<Response<SyncHandshakeResponse>, Status> {
        Self::sync_handshake(self, request).await
    }

    async fn sync_pull(
        &self,
        request: Request<SyncPullRequest>,
    ) -> Result<Response<Self::SyncPullStream>, Status> {
        Self::sync_pull(self, request).await
    }

    async fn sync_push(
        &self,
        request: Request<Streaming<SyncVectorData>>,
    ) -> Result<Response<SyncPushResponse>, Status> {
        Self::sync_push(self, request).await
    }

    // --- Extended Data Ops ---

    async fn get_points(
        &self,
        request: Request<GetPointsRequest>,
    ) -> Result<Response<GetPointsResponse>, Status> {
        Self::get_points(self, request).await
    }

    async fn update_payload(
        &self,
        request: Request<UpdatePayloadRequest>,
    ) -> Result<Response<hyperspace_proto::hyperspace::StatusResponse>, Status> {
        Self::update_payload(self, request).await
    }

    async fn scroll(
        &self,
        request: Request<ScrollRequest>,
    ) -> Result<Response<ScrollResponse>, Status> {
        Self::scroll(self, request).await
    }

    async fn count(
        &self,
        request: Request<CountRequest>,
    ) -> Result<Response<CountResponse>, Status> {
        Self::count(self, request).await
    }

    async fn get_subsumption_tree(
        &self,
        request: Request<GetSubsumptionTreeRequest>,
    ) -> Result<Response<GetSubsumptionTreeResponse>, Status> {
        Self::get_subsumption_tree(self, request).await
    }

    async fn link(
        &self,
        request: Request<LinkRequest>,
    ) -> Result<Response<hyperspace_proto::hyperspace::StatusResponse>, Status> {
        Self::link(self, request).await
    }

    async fn link_batch(
        &self,
        request: Request<LinkBatchRequest>,
    ) -> Result<Response<LinkBatchResponse>, Status> {
        Self::link_batch(self, request).await
    }

    async fn unlink(
        &self,
        request: Request<UnlinkRequest>,
    ) -> Result<Response<hyperspace_proto::hyperspace::StatusResponse>, Status> {
        Self::unlink(self, request).await
    }

    async fn induce_edges_from_metadata(
        &self,
        request: Request<InduceEdgesRequest>,
    ) -> Result<Response<InduceEdgesResponse>, Status> {
        Self::induce_edges_from_metadata(self, request).await
    }

    async fn health_check(
        &self,
        _request: Request<hyperspace_proto::hyperspace::Empty>,
    ) -> Result<Response<HealthCheckResponse>, Status> {
        Self::health_check(self, _request).await
    }

    async fn verify_generation(
        &self,
        request: Request<VerifyGenerationRequest>,
    ) -> Result<Response<VerifyGenerationResponse>, Status> {
        Self::verify_generation(self, request).await
    }

    async fn call_extension(
        &self,
        request: Request<ExtensionRequest>,
    ) -> Result<Response<ExtensionResponse>, Status> {
        Self::call_extension(self, request).await
    }

    async fn list_extensions(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<ListExtensionsResponse>, Status> {
        Self::list_extensions(self, _request).await
    }
}
