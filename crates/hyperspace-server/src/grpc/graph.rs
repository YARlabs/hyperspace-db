//! Graph navigation, user edges and generation checks.

#[allow(clippy::wildcard_imports)] // one module, split over files
use super::*;

impl HyperspaceService {
    pub(super) async fn get_node(
        &self,
        request: Request<GetNodeRequest>,
    ) -> Result<Response<GraphNode>, Status> {
        let user_id = get_user_id(&request);
        let req = request.into_inner();
        let col_name = if req.collection.is_empty() {
            "default".to_string()
        } else {
            req.collection
        };
        let layer = req.layer as usize;
        let Some(col) = self.manager.get(&user_id, &col_name).await else {
            return Err(Status::not_found(format!(
                "Collection '{col_name}' not found"
            )));
        };
        let node = build_graph_node(&col, req.id, layer);
        Ok(Response::new(node))
    }

    pub(super) async fn get_neighbors(
        &self,
        request: Request<GetNeighborsRequest>,
    ) -> Result<Response<GetNeighborsResponse>, Status> {
        let ctx = get_grpc_ctx(&request);
        let req = request.into_inner();
        let (owner, col_name) =
            resolve_collection(&ctx, &req.collection, security::UserRole::ReadOnly)?;
        let layer = req.layer as usize;
        let limit = if req.limit == 0 {
            64
        } else {
            req.limit as usize
        };
        let offset = req.offset as usize;
        let Some(col) = self.manager.get(&owner, &col_name).await else {
            return Err(Status::not_found(format!(
                "Collection '{col_name}' not found"
            )));
        };
        let fetch_limit = limit.saturating_add(offset);
        let mut ids = col
            .graph_neighbors(req.id, layer, fetch_limit)
            .map_err(Status::invalid_argument)?;
        if offset > 0 {
            ids = ids.into_iter().skip(offset).collect();
        }
        if ids.len() > limit {
            ids.truncate(limit);
        }
        let edge_weights = col
            .graph_neighbor_distances(req.id, &ids)
            .map_err(Status::internal)?;
        let neighbors = ids
            .into_iter()
            .map(|id| build_graph_node(&col, id, layer))
            .collect();
        Ok(Response::new(GetNeighborsResponse {
            neighbors,
            edge_weights,
        }))
    }

    pub(super) async fn get_concept_parents(
        &self,
        request: Request<GetConceptParentsRequest>,
    ) -> Result<Response<GetConceptParentsResponse>, Status> {
        let user_id = get_user_id(&request);
        let req = request.into_inner();
        let col_name = if req.collection.is_empty() {
            "default".to_string()
        } else {
            req.collection
        };
        let layer = req.layer as usize;
        let limit = if req.limit == 0 {
            32
        } else {
            req.limit as usize
        };
        let Some(col) = self.manager.get(&user_id, &col_name).await else {
            return Err(Status::not_found(format!(
                "Collection '{col_name}' not found"
            )));
        };
        let parents = col
            .graph_parents(req.id, layer, limit)
            .map_err(Status::invalid_argument)?
            .into_iter()
            .map(|id| build_graph_node(&col, id, layer))
            .collect();
        Ok(Response::new(GetConceptParentsResponse { parents }))
    }

    pub(super) async fn traverse(
        &self,
        request: Request<TraverseRequest>,
    ) -> Result<Response<TraverseResponse>, Status> {
        let user_id = get_user_id(&request);
        let req = request.into_inner();
        let col_name = if req.collection.is_empty() {
            "default".to_string()
        } else {
            req.collection
        };
        let layer = req.layer as usize;
        let max_depth = if req.max_depth == 0 {
            2
        } else {
            req.max_depth as usize
        };
        let max_nodes = if req.max_nodes == 0 {
            256
        } else {
            req.max_nodes as usize
        };
        let breadth_limit = req.breadth_limit as usize;

        let (exact_filter, complex_filters) =
            parse_graph_filters(req.filter.into_iter().collect(), req.filters);

        let Some(col) = self.manager.get(&user_id, &col_name).await else {
            return Err(Status::not_found(format!(
                "Collection '{col_name}' not found"
            )));
        };

        let mut ids;

        if req.traversal_mode == 1
        /* DIFFUSIVE */
        {
            let pts = col.get_points(&[req.start_id]);
            if pts.is_empty() {
                return Err(Status::not_found("Start ID not found"));
            }
            let query = &pts[0].1;

            let params = crate::wave::WaveInferenceParams {
                steps: max_depth,
                top_k: max_nodes,
                ..Default::default()
            };
            let results =
                crate::wave::WaveInferenceEngine::search_diffusive(col.clone(), query, params)
                    .await
                    .map_err(Status::internal)?;
            ids = results.into_iter().map(|(id, _, _)| id).collect();
        } else if req.traversal_mode == 2
        /* MOMENTUM */
        {
            return Err(Status::unimplemented("MOMENTUM mode requires a trajectory and is not supported in Traverse API. Use explore_graph/search_momentum"));
        } else {
            // GREEDY
            ids = col
                .graph_traverse(req.start_id, layer, max_depth, max_nodes, breadth_limit)
                .map_err(Status::invalid_argument)?;
        }

        if !exact_filter.is_empty() || !complex_filters.is_empty() {
            ids.retain(|id| {
                let meta = col.metadata_by_id(*id);
                matches_filter_exprs(&meta, &exact_filter, &complex_filters)
            });
        }
        let nodes = ids
            .into_iter()
            .map(|id| build_graph_node(&col, id, layer))
            .collect();
        Ok(Response::new(TraverseResponse { nodes }))
    }

    pub(super) async fn find_semantic_clusters(
        &self,
        request: Request<FindSemanticClustersRequest>,
    ) -> Result<Response<FindSemanticClustersResponse>, Status> {
        let user_id = get_user_id(&request);
        let req = request.into_inner();
        let col_name = if req.collection.is_empty() {
            "default".to_string()
        } else {
            req.collection
        };
        let layer = req.layer as usize;
        let min_cluster_size = if req.min_cluster_size == 0 {
            3
        } else {
            req.min_cluster_size as usize
        };
        let max_clusters = if req.max_clusters == 0 {
            32
        } else {
            req.max_clusters as usize
        };
        let max_nodes = if req.max_nodes == 0 {
            10_000
        } else {
            req.max_nodes as usize
        };
        let Some(col) = self.manager.get(&user_id, &col_name).await else {
            return Err(Status::not_found(format!(
                "Collection '{col_name}' not found"
            )));
        };
        let clusters = col
            .graph_clusters(layer, min_cluster_size, max_clusters, max_nodes)
            .map_err(Status::internal)?
            .into_iter()
            .map(|node_ids| GraphCluster { node_ids })
            .collect();
        Ok(Response::new(FindSemanticClustersResponse { clusters }))
    }

    pub(super) async fn get_subsumption_tree(
        &self,
        request: Request<GetSubsumptionTreeRequest>,
    ) -> Result<Response<GetSubsumptionTreeResponse>, Status> {
        let ctx = get_grpc_ctx(&request);
        let req = request.into_inner();
        let (owner, col_name) =
            resolve_collection(&ctx, &req.collection, security::UserRole::ReadOnly)?;
        let Some(col) = self.manager.get(&owner, &col_name).await else {
            return Err(Status::not_found(format!(
                "Collection '{col_name}' not found"
            )));
        };

        let max_depth = if req.max_depth == 0 {
            3
        } else {
            req.max_depth as usize
        };
        let ids = col
            .graph_traverse(req.root_id, 0, max_depth, 100, usize::MAX)
            .unwrap_or_default();

        let nodes = ids
            .into_iter()
            .map(|id| build_graph_node(&col, id, 0))
            .collect();
        Ok(Response::new(GetSubsumptionTreeResponse { nodes }))
    }

    pub(super) async fn link(
        &self,
        request: Request<LinkRequest>,
    ) -> Result<Response<hyperspace_proto::hyperspace::StatusResponse>, Status> {
        let ctx = get_grpc_ctx(&request);
        let req = request.into_inner();
        let (owner, col_name) =
            resolve_collection(&ctx, &req.collection, security::UserRole::ReadWrite)?;
        let Some(col) = self.manager.get(&owner, &col_name).await else {
            return Err(Status::not_found(format!(
                "Collection '{col_name}' not found"
            )));
        };
        let Some(edge) = req.edge else {
            return Err(Status::invalid_argument("Missing edge definition"));
        };
        let relation = hyperspace_core::graph::EdgeRelation::from_str_label(&edge.relation);
        col.graph_link(edge.source_id, edge.target_id, relation, edge.weight)
            .map_err(Status::internal)?;
        Ok(Response::new(
            hyperspace_proto::hyperspace::StatusResponse {
                status: "OK".to_string(),
            },
        ))
    }

    pub(super) async fn link_batch(
        &self,
        request: Request<LinkBatchRequest>,
    ) -> Result<Response<LinkBatchResponse>, Status> {
        let ctx = get_grpc_ctx(&request);
        let req = request.into_inner();
        let (owner, col_name) =
            resolve_collection(&ctx, &req.collection, security::UserRole::ReadWrite)?;
        let Some(col) = self.manager.get(&owner, &col_name).await else {
            return Err(Status::not_found(format!(
                "Collection '{col_name}' not found"
            )));
        };
        let edges: Vec<(u32, u32, u16, f32)> = req
            .edges
            .into_iter()
            .map(|e| {
                let rel = hyperspace_core::graph::EdgeRelation::from_str_label(&e.relation);
                (e.source_id, e.target_id, rel, e.weight)
            })
            .collect();
        let linked = col.graph_link_batch(&edges).map_err(Status::internal)?;
        Ok(Response::new(LinkBatchResponse {
            success: true,
            edges_linked: linked as u64,
        }))
    }

    pub(super) async fn unlink(
        &self,
        request: Request<UnlinkRequest>,
    ) -> Result<Response<hyperspace_proto::hyperspace::StatusResponse>, Status> {
        let ctx = get_grpc_ctx(&request);
        let req = request.into_inner();
        let (owner, col_name) =
            resolve_collection(&ctx, &req.collection, security::UserRole::ReadWrite)?;
        let Some(col) = self.manager.get(&owner, &col_name).await else {
            return Err(Status::not_found(format!(
                "Collection '{col_name}' not found"
            )));
        };
        let rel = hyperspace_core::graph::EdgeRelation::from_str_label(&req.relation);
        let removed = col
            .graph_unlink(req.source_id, req.target_id, rel)
            .map_err(Status::internal)?;
        Ok(Response::new(
            hyperspace_proto::hyperspace::StatusResponse {
                status: if removed {
                    "OK".to_string()
                } else {
                    "NOT_FOUND".to_string()
                },
            },
        ))
    }

    pub(super) async fn induce_edges_from_metadata(
        &self,
        request: Request<InduceEdgesRequest>,
    ) -> Result<Response<InduceEdgesResponse>, Status> {
        let ctx = get_grpc_ctx(&request);
        let req = request.into_inner();
        let (owner, col_name) =
            resolve_collection(&ctx, &req.collection, security::UserRole::ReadWrite)?;
        let Some(col) = self.manager.get(&owner, &col_name).await else {
            return Err(Status::not_found(format!(
                "Collection '{col_name}' not found"
            )));
        };
        let rules: Vec<hyperspace_core::graph::MetadataInductionRule> = req
            .rules
            .into_iter()
            .map(|r| hyperspace_core::graph::MetadataInductionRule {
                field: r.field,
                rule_type: r.rule_type,
                target_field: r.target_field,
                relation: r.relation,
                weight: r.weight,
            })
            .collect();
        let edges_created = col
            .graph_induce_from_metadata(&rules)
            .map_err(Status::invalid_argument)?;
        Ok(Response::new(InduceEdgesResponse {
            success: true,
            edges_created: edges_created as u64,
        }))
    }

    pub(super) async fn verify_generation(
        &self,
        request: Request<VerifyGenerationRequest>,
    ) -> Result<Response<VerifyGenerationResponse>, Status> {
        let ctx = get_grpc_ctx(&request);
        let req = request.into_inner();
        let (owner, col_name) =
            resolve_collection(&ctx, &req.collection, security::UserRole::ReadOnly)?;
        let Some(col) = self.manager.get(&owner, &col_name).await else {
            return Err(Status::not_found(format!(
                "Collection '{col_name}' not found"
            )));
        };

        let result = tribunal::verify_generation_against_context_with_vectorizer(
            &*col,
            req,
            self.vectorizer.as_ref(),
        )
        .await
        .map_err(|e| Status::internal(format!("Tribunal verification error: {e}")))?;

        Ok(Response::new(result))
    }
}
