//! Server state, events, synchronization, verification and extensions.

use crate::{Client, VerificationResult};
use hyperspace_proto::hyperspace::{
    EventMessage, EventSubscriptionRequest, EventType, VerifyGenerationRequest,
};

/// Scoped client for calling procedures on a specific Hyperspace PDK plugin.
pub struct ExtensionClient<'a> {
    pub(crate) client: &'a mut Client,
    pub(crate) plugin: &'a str,
}

impl<'a> ExtensionClient<'a> {
    /// Invokes `method` on the bound plugin with an optional target `collection` and JSON `payload`.
    pub async fn call(
        &mut self,
        method: &str,
        collection: Option<&str>,
        payload: &serde_json::Value,
    ) -> Result<serde_json::Value, tonic::Status> {
        self.client
            .call_extension(self.plugin, method, collection, payload)
            .await
    }
}

impl Client {
    /// Subscribes to CDC event stream (`VectorInserted`/`VectorDeleted`).
    ///
    /// # Errors
    /// Returns error if stream initialization fails.
    pub async fn subscribe_to_events(
        &mut self,
        types: Vec<EventType>,
        collection: Option<String>,
    ) -> Result<tonic::Streaming<EventMessage>, tonic::Status> {
        let req = EventSubscriptionRequest {
            types: types.into_iter().map(|t| t as i32).collect(),
            collection,
        };
        let resp = self.inner.subscribe_to_events(req).await?;
        Ok(resp.into_inner())
    }

    /// Configures collection parameters.
    ///
    /// # Errors
    /// Returns error if configuration fails.
    pub async fn configure(
        &mut self,
        ef_search: Option<u32>,
        ef_construction: Option<u32>,
        m: Option<u32>,
        collection: Option<String>,
    ) -> Result<String, tonic::Status> {
        let req = hyperspace_proto::hyperspace::ConfigUpdate {
            ef_search,
            ef_construction,
            collection: collection.unwrap_or_default(),
            m,
        };
        let resp = self.inner.configure(req).await?;
        Ok(resp.into_inner().status)
    }

    /// Gets collection digest (hash and count).
    ///
    /// # Errors
    /// Returns error if retrieval fails.
    pub async fn get_digest(
        &mut self,
        collection: Option<String>,
    ) -> Result<hyperspace_proto::hyperspace::DigestResponse, tonic::Status> {
        let req = hyperspace_proto::hyperspace::DigestRequest {
            collection: collection.unwrap_or_default(),
        };
        let resp = self.inner.get_digest(req).await?;
        Ok(resp.into_inner())
    }

    /// Performs Delta Sync Handshake with the server.
    ///
    /// # Errors
    /// Returns error on network failure.
    pub async fn sync_handshake(
        &mut self,
        collection: String,
        client_buckets: Vec<u64>,
        client_logical_clock: u64,
        client_count: u64,
    ) -> Result<hyperspace_proto::hyperspace::SyncHandshakeResponse, tonic::Status> {
        if client_buckets.len() != 256 {
            return Err(tonic::Status::invalid_argument(
                "client_buckets must contain exactly 256 elements",
            ));
        }
        let req = hyperspace_proto::hyperspace::SyncHandshakeRequest {
            collection,
            client_buckets,
            client_logical_clock,
            client_count,
        };
        let resp = self.inner.sync_handshake(req).await?;
        Ok(resp.into_inner())
    }

    /// Pulls differing subset of vectors from server bucket indices.
    ///
    /// # Errors
    /// Returns error if stream initialization fails.
    pub async fn sync_pull(
        &mut self,
        collection: String,
        bucket_indices: Vec<u32>,
    ) -> Result<tonic::Streaming<hyperspace_proto::hyperspace::SyncVectorData>, tonic::Status> {
        let req = hyperspace_proto::hyperspace::SyncPullRequest {
            collection,
            bucket_indices,
        };
        let resp = self.inner.sync_pull(req).await?;
        Ok(resp.into_inner())
    }

    /// Pushes offline delta back to the server.
    ///
    /// # Errors
    /// Returns error if push stream initialization fails.
    pub async fn sync_push(
        &mut self,
        stream: impl tonic::IntoStreamingRequest<Message = hyperspace_proto::hyperspace::SyncVectorData>,
    ) -> Result<hyperspace_proto::hyperspace::SyncPushResponse, tonic::Status> {
        let resp = self.inner.sync_push(stream).await?;
        Ok(resp.into_inner())
    }

    /// Triggers a snapshot of the database.
    ///
    /// # Errors
    /// Returns error if the RPC call fails.
    pub async fn trigger_snapshot(&mut self) -> Result<String, tonic::Status> {
        let req = hyperspace_proto::hyperspace::Empty {};
        let resp = self.inner.trigger_snapshot(req).await?;
        Ok(resp.into_inner().status)
    }

    /// Checks if a collection exists.
    ///
    /// # Errors
    /// Returns error if the RPC call fails.
    pub async fn exists(&mut self, name: String) -> Result<bool, tonic::Status> {
        match self.get_collection_stats(name).await {
            Ok(_) => Ok(true),
            Err(s) if s.code() == tonic::Code::NotFound => Ok(false),
            Err(s) => Err(s),
        }
    }

    /// Operational status monitoring.
    ///
    /// # Errors
    /// Returns error if the RPC call fails.
    pub async fn health_check(&mut self) -> Result<String, tonic::Status> {
        let req = hyperspace_proto::hyperspace::Empty {};
        let resp = self.inner.health_check(req).await?;
        Ok(resp.into_inner().status)
    }

    /// Streams system metrics.
    ///
    /// # Errors
    /// Returns error if the RPC call fails.
    pub async fn monitor(
        &mut self,
    ) -> Result<tonic::Streaming<hyperspace_proto::hyperspace::SystemStats>, tonic::Status> {
        let req = hyperspace_proto::hyperspace::MonitorRequest {};
        let resp = self.inner.monitor(req).await?;
        Ok(resp.into_inner())
    }

    /// Mathematically verifies if the LLM's answer semantically breaks the topological/geometric
    /// boundaries of the source context.
    ///
    /// The server vectorizes the drafted LLM answer on the fly and evaluates geodesic paths
    /// and manifold boundaries relative to the provided source context chunks in the index.
    /// Geometric distance calculations and boundary verifications are performed opaquely
    /// by the server engine.
    ///
    /// # Arguments
    /// * `llm_answer` - The response text drafted by the LLM.
    /// * `context_ids` - Slice of source context chunk identifiers (string IDs or UUIDs) used to generate the answer.
    /// * `collection` - Name of the target collection.
    ///
    /// # Errors
    /// Returns `tonic::Status` if the gRPC RPC fails.
    pub async fn verify_generation(
        &mut self,
        llm_answer: &str,
        context_ids: &[String],
        collection: &str,
    ) -> Result<VerificationResult, tonic::Status> {
        self.verify_generation_with_options(llm_answer, context_ids, collection, None, None)
            .await
    }

    /// Mathematically verifies if the LLM's answer semantically breaks the topological/geometric
    /// boundaries of the source context, with customizable distance threshold and geodesic verification options.
    ///
    /// Geometric distance calculations and boundary verifications are performed opaquely
    /// by the server engine.
    ///
    /// # Arguments
    /// * `llm_answer` - The response text drafted by the LLM.
    /// * `context_ids` - Slice of source context chunk identifiers (string IDs or UUIDs) used to generate the answer.
    /// * `collection` - Name of the target collection.
    /// * `max_distance_threshold` - Optional maximum geometric distance threshold.
    /// * `check_geodesic` - Optional flag whether to verify graph geodesic paths (defaults to true on server).
    ///
    /// # Errors
    /// Returns `tonic::Status` if the gRPC RPC fails.
    pub async fn verify_generation_with_options(
        &mut self,
        llm_answer: &str,
        context_ids: &[String],
        collection: &str,
        max_distance_threshold: Option<f64>,
        check_geodesic: Option<bool>,
    ) -> Result<VerificationResult, tonic::Status> {
        let req = VerifyGenerationRequest {
            collection: collection.to_string(),
            llm_answer: llm_answer.to_string(),
            context_ids: context_ids.to_vec(),
            max_distance_threshold,
            check_geodesic,
        };
        let resp = self.inner.verify_generation(req).await?.into_inner();
        Ok(VerificationResult {
            trust_score: resp.trust_score,
            is_hallucination: !resp.is_valid,
            is_valid: resp.is_valid,
            min_distance: resp.min_distance,
            avg_distance: resp.avg_distance,
            geodesic_distance: resp.geodesic_distance,
            geodesic_hops: resp.geodesic_hops,
            cone_satisfied: resp.cone_satisfied,
            details: resp.details,
            resolved_context_ids: resp.resolved_context_ids,
        })
    }

    /// Lists all active server-side PDK extensions (`hs-embed`, `hs-git-ast`, `hs-shield`, etc.)
    /// along with their procedure schemas and lifecycle hooks.
    pub async fn list_extensions(
        &mut self,
    ) -> Result<hyperspace_proto::hyperspace::ListExtensionsResponse, tonic::Status> {
        let resp = self
            .inner
            .list_extensions(hyperspace_proto::hyperspace::Empty {})
            .await?;
        Ok(resp.into_inner())
    }

    /// Invokes a custom procedure on a registered server-side PDK plugin.
    pub async fn call_extension(
        &mut self,
        plugin: &str,
        method: &str,
        collection: Option<&str>,
        payload: &serde_json::Value,
    ) -> Result<serde_json::Value, tonic::Status> {
        let req = hyperspace_proto::hyperspace::ExtensionRequest {
            plugin: plugin.to_string(),
            method: method.to_string(),
            collection: collection.map(str::to_string),
            json_payload: serde_json::to_string(payload).unwrap_or_else(|_| "{}".to_string()),
        };
        let resp = self.inner.call_extension(req).await?.into_inner();
        if !resp.success {
            return Err(tonic::Status::internal(resp.error));
        }
        serde_json::from_str(&resp.json_result)
            .map_err(|e| tonic::Status::internal(format!("Invalid plugin JSON response: {e}")))
    }

    /// Returns an ergonomic scoped handle for invoking methods on a server-side plugin.
    pub fn ext<'a>(&'a mut self, plugin: &'a str) -> ExtensionClient<'a> {
        ExtensionClient {
            client: self,
            plugin,
        }
    }
}
