//! Writing, reading and deleting points.

use crate::{math, Client, CompactVector};
use hyperspace_proto::hyperspace::{
    BatchInsertRequest, CountRequest, DurabilityLevel, GetPointsRequest, InsertRequest,
    InsertTextRequest, ScrollRequest, UpdatePayloadRequest, VectorData, VectorizeRequest,
};

impl Client {
    /// Inserts a vector into the collection.
    ///
    /// # Errors
    /// Returns error if insertion fails.
    pub async fn insert(
        &mut self,
        id: u32,
        vector: Vec<f64>,
        metadata: std::collections::HashMap<String, String>,
        collection: Option<String>,
    ) -> Result<bool, tonic::Status> {
        self.insert_secure(id, vector, metadata, None, collection)
            .await
    }

    /// Inserts a vector with an optional payload, supporting client-side ZK-privacy.
    ///
    /// # Errors
    /// Returns error if insertion fails.
    pub async fn insert_secure(
        &mut self,
        id: u32,
        vector: Vec<f64>,
        metadata: std::collections::HashMap<String, String>,
        payload: Option<Vec<u8>>,
        collection: Option<String>,
    ) -> Result<bool, tonic::Status> {
        let coll = collection.unwrap_or_default();
        let metric = {
            let metrics = self.collection_metrics.read();
            metrics
                .get(&coll)
                .cloned()
                .unwrap_or_else(|| "l2".to_string())
        };

        let context = self
            .get_encryption_context(&coll, vector.len(), &metric)
            .await;

        let mut final_vector = vector;
        let mut final_metadata = metadata;
        let mut final_payload = payload;

        if let Some(ref ctx) = context {
            // 1. Noise injection
            let sigma = {
                let sigmas = self.collection_noise_sigmas.read();
                *sigmas.get(&coll).unwrap_or(&0.02)
            };
            if sigma > 0.0 {
                final_vector = math::inject_anisotropic_noise(&final_vector, &ctx.hmac_key, sigma);
            }

            // 2. Vector projection
            final_vector = self.project_collection_vector(&coll, &final_vector, ctx, &metric);

            // 3. Encrypt payload
            if let Some(p) = final_payload {
                final_payload = Some(
                    self.encrypt_payload(&p, &ctx.aes_key)
                        .map_err(tonic::Status::internal)?,
                );
            }

            // 4. Hash metadata
            let mut hashed_meta = std::collections::HashMap::new();
            for (k, v) in final_metadata {
                let ek = self.hash_metadata_key(&k, &ctx.hmac_key);
                let ev = self.hash_metadata_value(&v, &ctx.hmac_key);
                hashed_meta.insert(ek, ev);
            }
            final_metadata = hashed_meta;
        }

        let req = InsertRequest {
            vector_f32: Vec::new(),
            id,
            vector: final_vector,
            metadata: final_metadata,
            typed_metadata: std::collections::HashMap::new(),
            collection: coll,
            origin_node_id: String::new(),
            logical_clock: 0,
            durability: 0,
            payload: final_payload,
        }
        .compact(self.compact_vectors);
        let resp = self.inner.insert(req).await?;
        Ok(resp.into_inner().success)
    }

    /// Inserts a vector from f32 input (client-side conversion to protocol f64).
    ///
    /// # Errors
    /// Returns error if insertion fails.
    pub async fn insert_f32(
        &mut self,
        id: u32,
        vector: &[f32],
        metadata: std::collections::HashMap<String, String>,
        collection: Option<String>,
    ) -> Result<bool, tonic::Status> {
        self.insert(id, Self::vec_f32_to_f64(vector), metadata, collection)
            .await
    }

    /// Inserts text that will be vectorized on the server side.
    ///
    /// # Errors
    /// Returns error if insertion/vectorization fails.
    pub async fn insert_text(
        &mut self,
        id: u32,
        text: String,
        metadata: std::collections::HashMap<String, String>,
        collection: Option<String>,
    ) -> Result<bool, tonic::Status> {
        let req = InsertTextRequest {
            id,
            text,
            metadata,
            collection: collection.unwrap_or_default(),
            durability: 0,
        };
        let resp = self.inner.insert_text(req).await?;
        Ok(resp.into_inner().success)
    }

    /// Vectoize text using the server-side embedding engine.
    ///
    /// # Errors
    /// Returns error if vectorization fails.
    pub async fn vectorize(
        &mut self,
        text: String,
        metric: String,
    ) -> Result<Vec<f64>, tonic::Status> {
        let req = VectorizeRequest { text, metric };
        let resp = self.inner.vectorize(req).await?;
        Ok(resp.into_inner().vector)
    }

    /// Batch inserts multiple vectors.
    ///
    /// # Errors
    /// Returns error if insertion fails.
    pub async fn batch_insert(
        &mut self,
        items: Vec<(u32, Vec<f64>, std::collections::HashMap<String, String>)>,
        collection: Option<String>,
        durability: DurabilityLevel,
    ) -> Result<bool, tonic::Status> {
        let vectors = items
            .into_iter()
            .map(|(id, vector, metadata)| {
                VectorData {
                    vector_f32: Vec::new(),
                    id,
                    vector,
                    metadata,
                    typed_metadata: std::collections::HashMap::new(),
                }
                .compact(self.compact_vectors)
            })
            .collect();
        let req = BatchInsertRequest {
            collection: collection.unwrap_or_default(),
            vectors,
            origin_node_id: String::new(),
            logical_clock: 0,
            durability: durability as i32,
        };
        let resp = self.inner.batch_insert(req).await?;
        Ok(resp.into_inner().success)
    }

    /// Batch inserts multiple vectors from f32 input.
    ///
    /// # Errors
    /// Returns error if insertion fails.
    pub async fn batch_insert_f32(
        &mut self,
        items: Vec<(u32, Vec<f32>, std::collections::HashMap<String, String>)>,
        collection: Option<String>,
        durability: DurabilityLevel,
    ) -> Result<bool, tonic::Status> {
        let items_f64 = items
            .into_iter()
            .map(|(id, v, m)| (id, Self::vec_f32_to_f64(&v), m))
            .collect();
        self.batch_insert(items_f64, collection, durability).await
    }

    /// Deletes a vector by ID.
    ///
    /// # Errors
    /// Returns error if deletion fails.
    pub async fn delete(
        &mut self,
        id: u32,
        collection: Option<String>,
    ) -> Result<bool, tonic::Status> {
        let req = hyperspace_proto::hyperspace::DeleteRequest {
            id,
            collection: collection.unwrap_or_default(),
        };
        let resp = self.inner.delete(req).await?;
        Ok(resp.into_inner().success)
    }

    /// Bulk retrieval of vectors by ID.
    ///
    /// # Errors
    /// Returns error if the RPC call fails.
    pub async fn get_points(
        &mut self,
        ids: Vec<u32>,
        collection: String,
    ) -> Result<Vec<hyperspace_proto::hyperspace::VectorData>, tonic::Status> {
        let req = GetPointsRequest { ids, collection };
        let resp = self.inner.get_points(req).await?;
        Ok(resp.into_inner().points)
    }

    /// Thread-safe metadata patching without re-indexing.
    ///
    /// # Errors
    /// Returns error if the RPC call fails.
    pub async fn update_payload(
        &mut self,
        id: u32,
        metadata: std::collections::HashMap<String, String>,
        collection: String,
    ) -> Result<String, tonic::Status> {
        let req = UpdatePayloadRequest {
            id,
            metadata,
            collection,
            typed_metadata: std::collections::HashMap::new(),
        };
        let resp = self.inner.update_payload(req).await?;
        Ok(resp.into_inner().status)
    }

    /// Pagination/iteration for database scanning.
    ///
    /// # Errors
    /// Returns error if the RPC call fails.
    pub async fn scroll(
        &mut self,
        limit: u32,
        offset: u32,
        filters: Vec<hyperspace_proto::hyperspace::Filter>,
        collection: String,
    ) -> Result<Vec<hyperspace_proto::hyperspace::VectorData>, tonic::Status> {
        let req = ScrollRequest {
            limit,
            offset,
            filters,
            collection,
        };
        let resp = self.inner.scroll(req).await?;
        Ok(resp.into_inner().points)
    }

    /// Filtered counting of points.
    ///
    /// # Errors
    /// Returns error if the RPC call fails.
    pub async fn count(
        &mut self,
        filters: Vec<hyperspace_proto::hyperspace::Filter>,
        collection: String,
    ) -> Result<u64, tonic::Status> {
        let req = CountRequest {
            filters,
            collection,
        };
        let resp = self.inner.count(req).await?;
        Ok(resp.into_inner().count)
    }
}
