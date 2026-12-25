//! Creating, listing and maintaining collections.

use crate::options::{create_collection_metadata, CollectionSchemaBuilder};
use crate::Client;
use hyperspace_proto::hyperspace::{CollectionSchema, CollectionSummary};

impl Client {
    /// Creates a new collection.
    ///
    /// # Errors
    /// Returns error if the collection already exists or if network fails.
    pub async fn create_collection(
        &mut self,
        name: String,
        schema: CollectionSchema,
    ) -> Result<String, tonic::Status> {
        let req = hyperspace_proto::hyperspace::CreateCollectionRequest {
            name,
            schema: Some(schema),
        };
        let resp = self.inner.create_collection(req).await?;
        Ok(resp.into_inner().status)
    }

    /// Creates a new collection with a specific quantization level override (`none`, `medium`,
    /// `medium_plus`, `turbo`, `ternary`, `extreme`, `rabitq`, `rabitq4`, `rabitq2`, `pq4`,
    /// `pq`, `opq`).
    ///
    /// Sends the quantization level to HyperspaceDB via the `x-quantization-level` gRPC metadata header.
    ///
    /// # Errors
    /// Returns error if the collection already exists or if network fails.
    pub async fn create_collection_with_quantization(
        &mut self,
        name: String,
        schema: CollectionSchema,
        quantization: String,
    ) -> Result<String, tonic::Status> {
        let req = hyperspace_proto::hyperspace::CreateCollectionRequest {
            name,
            schema: Some(schema),
        };
        let mut tonic_req = tonic::Request::new(req);
        if let Ok(val) = quantization.parse() {
            tonic_req.metadata_mut().insert("x-quantization-level", val);
        }
        let resp = self.inner.create_collection(tonic_req).await?;
        Ok(resp.into_inner().status)
    }

    /// Creates a collection with an optional quantization level and an optional expected size.
    ///
    /// `expected_vectors` (server >= 4.2.5, `x-expected-vectors` metadata) sizes the shard
    /// count at creation: one shard per `HS_SHARD_TARGET_VECTORS` (2M by default). Only
    /// collections expected to reach millions of vectors need it; the layout is fixed once
    /// created. Older servers ignore the header.
    ///
    /// # Errors
    /// Returns error if the collection already exists or if network fails.
    pub async fn create_collection_with_options(
        &mut self,
        name: String,
        schema: CollectionSchema,
        quantization: Option<String>,
        expected_vectors: Option<u64>,
    ) -> Result<String, tonic::Status> {
        let req = hyperspace_proto::hyperspace::CreateCollectionRequest {
            name,
            schema: Some(schema),
        };
        let mut tonic_req = tonic::Request::new(req);
        for (key, value) in create_collection_metadata(quantization.as_deref(), expected_vectors) {
            if let Ok(val) = value.parse() {
                tonic_req.metadata_mut().insert(key, val);
            }
        }
        let resp = self.inner.create_collection(tonic_req).await?;
        Ok(resp.into_inner().status)
    }

    /// Convenience helper to create a simple single-component collection without cascade pipeline.
    pub async fn create_collection_simple(
        &mut self,
        name: String,
        dimension: u32,
        metric: impl Into<String>,
    ) -> Result<String, tonic::Status> {
        let schema = CollectionSchemaBuilder::simple(dimension, metric);
        self.create_collection(name, schema).await
    }

    /// Convenience helper to create a simple single-component collection with quantization.
    pub async fn create_collection_simple_with_quantization(
        &mut self,
        name: String,
        dimension: u32,
        metric: impl Into<String>,
        quantization: String,
    ) -> Result<String, tonic::Status> {
        let schema = CollectionSchemaBuilder::simple(dimension, metric);
        self.create_collection_with_quantization(name, schema, quantization)
            .await
    }

    /// Convenience helper to create an MRL (Matryoshka Representation Learning) cascade collection.
    /// `mrl_cutoffs` is a slice of `(cutoff_dimension, rerank_top_k)` tuples.
    pub async fn create_collection_mrl(
        &mut self,
        name: String,
        dimension: u32,
        metric: impl Into<String>,
        mrl_cutoffs: &[(u32, u32)],
        quantization: Option<String>,
    ) -> Result<String, tonic::Status> {
        let schema = CollectionSchemaBuilder::mrl(dimension, metric, mrl_cutoffs);
        if let Some(q) = quantization {
            self.create_collection_with_quantization(name, schema, q)
                .await
        } else {
            self.create_collection(name, schema).await
        }
    }

    /// Deletes a collection.
    ///
    /// # Errors
    /// Returns error if the collection does not exist cancellation.
    pub async fn delete_collection(&mut self, name: String) -> Result<String, tonic::Status> {
        let req = hyperspace_proto::hyperspace::DeleteCollectionRequest { name };
        let resp = self.inner.delete_collection(req).await?;
        Ok(resp.into_inner().status)
    }

    /// Freezes a collection manually (unloads HNSW from memory).
    ///
    /// # Errors
    /// Returns error if the collection does not exist or network fails.
    pub async fn freeze_collection(&mut self, name: String) -> Result<String, tonic::Status> {
        let req = hyperspace_proto::hyperspace::FreezeCollectionRequest { name };
        let resp = self.inner.freeze_collection(req).await?;
        Ok(resp.into_inner().status)
    }

    /// Unfreezes a collection manually (lazy-loads HNSW back into memory).
    ///
    /// # Errors
    /// Returns error if the collection does not exist or network fails.
    pub async fn unfreeze_collection(&mut self, name: String) -> Result<String, tonic::Status> {
        let req = hyperspace_proto::hyperspace::UnfreezeCollectionRequest { name };
        let resp = self.inner.unfreeze_collection(req).await?;
        Ok(resp.into_inner().status)
    }

    /// Lists all collections with their metadata (dimension, metric, count).
    ///
    /// # Errors
    /// Returns error on network failure.
    pub async fn list_collections(&mut self) -> Result<Vec<CollectionSummary>, tonic::Status> {
        let req = hyperspace_proto::hyperspace::Empty {};
        let resp = self.inner.list_collections(req).await?;
        Ok(resp.into_inner().collections)
    }

    /// Gets statistics for a collection.
    ///
    /// # Errors
    /// Returns error if the collection does not exist or network fails.
    pub async fn get_collection_stats(
        &mut self,
        name: String,
    ) -> Result<hyperspace_proto::hyperspace::CollectionStatsResponse, tonic::Status> {
        let req = hyperspace_proto::hyperspace::CollectionStatsRequest { name };
        let resp = self.inner.get_collection_stats(req).await?;
        Ok(resp.into_inner())
    }

    /// Rebuilds the index for a collection. This is a resource-intensive operation.
    ///
    /// # Errors
    /// Returns error if the collection does not exist or operation fails.
    pub async fn rebuild_index(&mut self, name: String) -> Result<String, tonic::Status> {
        let req = hyperspace_proto::hyperspace::RebuildIndexRequest {
            name,
            filter_query: None,
        };
        let resp = self.inner.rebuild_index(req).await?;
        Ok(resp.into_inner().status)
    }

    /// Rebuilds index with optional metadata-based pruning filter.
    ///
    /// # Errors
    /// Returns error if operation fails.
    pub async fn rebuild_index_with_filter(
        &mut self,
        name: String,
        key: String,
        op: String,
        value: f64,
    ) -> Result<String, tonic::Status> {
        let req = hyperspace_proto::hyperspace::RebuildIndexRequest {
            name,
            filter_query: Some(hyperspace_proto::hyperspace::VacuumFilterQuery { key, op, value }),
        };
        let resp = self.inner.rebuild_index(req).await?;
        Ok(resp.into_inner().status)
    }

    /// Triggers memory cleanup (Vacuum).
    ///
    /// # Errors
    /// Returns error if the operation fails.
    pub async fn trigger_vacuum(&mut self) -> Result<String, tonic::Status> {
        let req = hyperspace_proto::hyperspace::Empty {};
        let resp = self.inner.trigger_vacuum(req).await?;
        Ok(resp.into_inner().status)
    }

    /// Triggers background memory reconsolidation (AI Sleep Mode / Flow Matching SGD).
    ///
    /// # Errors
    /// Returns error if the operation fails.
    pub async fn trigger_reconsolidation(
        &mut self,
        collection: String,
        target_vector: Vec<f64>,
        learning_rate: f64,
    ) -> Result<String, tonic::Status> {
        let req = hyperspace_proto::hyperspace::ReconsolidationRequest {
            collection,
            target_vector,
            learning_rate,
        };
        let resp = self.inner.trigger_reconsolidation(req).await?;
        Ok(resp.into_inner().status)
    }
}
