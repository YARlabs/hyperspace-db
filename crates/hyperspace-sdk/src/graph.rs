//! Graph links and traversal.

use crate::{Client, EgoGraph, EgoGraphNode};
use hyperspace_proto::hyperspace::{
    EdgeItem, FindSemanticClustersRequest, FindSemanticClustersResponse, GetConceptParentsRequest,
    GetConceptParentsResponse, GetNeighborsRequest, GetNeighborsResponse, GetNodeRequest,
    GetSubsumptionTreeRequest, GraphNode, InduceEdgesRequest, LinkBatchRequest, LinkRequest,
    MetadataInductionRuleProto, TraverseRequest, TraverseResponse, UnlinkRequest,
};

impl Client {
    /// Returns a graph node with adjacency on a specific layer.
    ///
    /// # Errors
    /// Returns error if request fails.
    pub async fn get_node(
        &mut self,
        id: u32,
        layer: u32,
        collection: Option<String>,
    ) -> Result<GraphNode, tonic::Status> {
        let req = GetNodeRequest {
            collection: collection.unwrap_or_default(),
            id,
            layer,
        };
        let resp = self.inner.get_node(req).await?;
        Ok(resp.into_inner())
    }

    /// Returns neighbors for a node with pagination.
    ///
    /// # Errors
    /// Returns error if request fails.
    pub async fn get_neighbors(
        &mut self,
        id: u32,
        layer: u32,
        limit: u32,
        offset: u32,
        collection: Option<String>,
    ) -> Result<GetNeighborsResponse, tonic::Status> {
        let req = GetNeighborsRequest {
            collection: collection.unwrap_or_default(),
            id,
            layer,
            limit,
            offset,
        };
        let resp = self.inner.get_neighbors(req).await?;
        Ok(resp.into_inner())
    }

    /// Returns neighbors with aligned edge weights (distance to source).
    ///
    /// # Errors
    /// Returns error if request fails.
    pub async fn get_neighbors_with_weights(
        &mut self,
        id: u32,
        layer: u32,
        limit: u32,
        offset: u32,
        collection: Option<String>,
    ) -> Result<Vec<(GraphNode, f64)>, tonic::Status> {
        let resp = self
            .get_neighbors(id, layer, limit, offset, collection)
            .await?;
        let mut out = Vec::with_capacity(resp.neighbors.len());
        for (idx, node) in resp.neighbors.into_iter().enumerate() {
            let w = resp.edge_weights.get(idx).copied().unwrap_or_default();
            out.push((node, w));
        }
        Ok(out)
    }

    /// Traverses graph from a start node with depth and node guards.
    ///
    /// # Errors
    /// Returns error if request fails.
    pub async fn traverse(
        &mut self,
        req: TraverseRequest,
    ) -> Result<TraverseResponse, tonic::Status> {
        let resp = self.inner.traverse(req).await?;
        Ok(resp.into_inner())
    }

    /// Finds connected components as semantic clusters.
    ///
    /// # Errors
    /// Returns error if request fails.
    pub async fn find_semantic_clusters(
        &mut self,
        req: FindSemanticClustersRequest,
    ) -> Result<FindSemanticClustersResponse, tonic::Status> {
        let resp = self.inner.find_semantic_clusters(req).await?;
        Ok(resp.into_inner())
    }

    /// Returns parent-like neighbors for concept-style traversals.
    ///
    /// # Errors
    /// Returns error if request fails.
    pub async fn get_concept_parents(
        &mut self,
        id: u32,
        layer: u32,
        limit: u32,
        collection: Option<String>,
    ) -> Result<GetConceptParentsResponse, tonic::Status> {
        let req = GetConceptParentsRequest {
            collection: collection.unwrap_or_default(),
            id,
            layer,
            limit,
        };
        let resp = self.inner.get_concept_parents(req).await?;
        Ok(resp.into_inner())
    }

    /// Creates an explicit directed labeled edge between two nodes in the collection topology.
    ///
    /// # Errors
    /// Returns error if request fails.
    pub async fn link(
        &mut self,
        source_id: u32,
        target_id: u32,
        relation: impl Into<String>,
        weight: f32,
        collection: impl Into<String>,
    ) -> Result<(), tonic::Status> {
        let req = LinkRequest {
            collection: collection.into(),
            edge: Some(EdgeItem {
                source_id,
                target_id,
                relation: relation.into(),
                weight,
            }),
        };
        self.inner.link(req).await?;
        Ok(())
    }

    /// Batch inserts multiple directed labeled edges into the collection topology.
    ///
    /// # Errors
    /// Returns error if request fails.
    pub async fn link_batch(
        &mut self,
        edges: Vec<EdgeItem>,
        collection: impl Into<String>,
    ) -> Result<u64, tonic::Status> {
        let req = LinkBatchRequest {
            collection: collection.into(),
            edges,
        };
        let resp = self.inner.link_batch(req).await?;
        Ok(resp.into_inner().edges_linked)
    }

    /// Deletes an explicit directed labeled edge with zero-lag invalidation.
    ///
    /// # Errors
    /// Returns error if request fails.
    pub async fn unlink(
        &mut self,
        source_id: u32,
        target_id: u32,
        relation: impl Into<String>,
        collection: impl Into<String>,
    ) -> Result<bool, tonic::Status> {
        let req = UnlinkRequest {
            collection: collection.into(),
            source_id,
            target_id,
            relation: relation.into(),
        };
        let resp = self.inner.unlink(req).await?;
        Ok(resp.into_inner().status == "OK")
    }

    /// Induces explicit edges from existing document metadata according to declarative rules.
    ///
    /// Supported rule types: `"path_hierarchy"`, `"foreign_key"`, `"exact_match"`.
    ///
    /// # Errors
    /// Returns error if request fails.
    pub async fn induce_edges_from_metadata(
        &mut self,
        rules: Vec<MetadataInductionRuleProto>,
        collection: impl Into<String>,
    ) -> Result<u64, tonic::Status> {
        let req = InduceEdgesRequest {
            collection: collection.into(),
            rules,
        };
        let resp = self.inner.induce_edges_from_metadata(req).await?;
        Ok(resp.into_inner().edges_created)
    }

    /// Returns the subsumption tree (directed hierarchy) starting from a root node.
    ///
    /// # Errors
    /// Returns error if the RPC call fails.
    pub async fn get_subsumption_tree(
        &mut self,
        root_id: u32,
        max_depth: u32,
        collection: Option<String>,
    ) -> Result<Vec<GraphNode>, tonic::Status> {
        let req = GetSubsumptionTreeRequest {
            collection: collection.unwrap_or_default(),
            root_id,
            max_depth,
        };
        let resp = self.inner.get_subsumption_tree(req).await?;
        Ok(resp.into_inner().nodes)
    }

    /// High-level wrapper that explores the graph and returns an ego-graph structure.
    ///
    /// # Errors
    /// Returns error if the RPC call fails.
    pub async fn explore_graph(
        &mut self,
        start_id: u32,
        max_depth: u32,
        max_nodes: u32,
        collection: Option<String>,
    ) -> Result<EgoGraph, tonic::Status> {
        let req = TraverseRequest {
            start_id,
            max_depth,
            max_nodes,
            layer: 0,
            collection: collection.unwrap_or_default(),
            traversal_mode: 1, // DIFFUSIVE
            breadth_limit: 10,
            filter: std::collections::HashMap::new(),
            filters: vec![],
        };
        let resp = self.traverse(req).await?;

        let nodes = resp
            .nodes
            .into_iter()
            .map(|n| EgoGraphNode {
                id: n.id,
                metadata: n.metadata,
                edge_types: n.edge_types,
            })
            .collect();

        Ok(EgoGraph {
            center_id: start_id,
            nodes,
        })
    }
}
