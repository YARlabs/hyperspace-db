//! Creating, listing and removing collections.

#[allow(clippy::wildcard_imports)] // one module, split over files
use super::*;

impl HyperspaceService {
    pub(super) async fn create_collection(
        &self,
        request: Request<CreateCollectionRequest>,
    ) -> Result<Response<hyperspace_proto::hyperspace::StatusResponse>, Status> {
        let ctx = get_grpc_ctx(&request);
        if ctx.role == security::UserRole::ReadOnly {
            return Err(Status::permission_denied(
                "ReadOnly API key cannot create collections",
            ));
        }
        let client_ip = request
            .remote_addr()
            .map(|addr| addr.ip().to_string())
            .unwrap_or_else(|| "unknown".to_string());
        // The SDKs send the quantization level (and optionally the expected collection size,
        // which sets the shard count) as metadata: CreateCollectionRequest has no fields
        // for them. Before 4.2.5 the gRPC path ignored the header.
        let (quantization, expected_vectors) = create_collection_hints(request.metadata());
        let req = request.into_inner();
        let name = req.name.clone();

        let result = async {
            if name.is_empty() {
                return Err(Status::invalid_argument("Collection name cannot be empty"));
            }
            if name.contains('/') {
                return Err(Status::invalid_argument(
                    "Collection name cannot contain slashes",
                ));
            }
            let Some(schema) = req.schema else {
                return Err(Status::invalid_argument("CollectionSchema is required"));
            };
            self.manager
                .create_collection_with_options(
                    &ctx.user_id,
                    &name,
                    schema,
                    quantization,
                    expected_vectors,
                )
                .await
                .map_err(Status::already_exists)
        }
        .await;

        let audit_status = match &result {
            Ok(_) => Ok(()),
            Err(e) => Err(e.message()),
        };
        crate::audit_log::log_action(
            crate::audit_log::AuditLogLevel::Low,
            &ctx.user_id,
            "CREATE_COLLECTION",
            Some(&name),
            audit_status,
            &client_ip,
        );

        result.map(|_| {
            Response::new(hyperspace_proto::hyperspace::StatusResponse {
                status: format!("Collection '{}' created.", name),
            })
        })
    }

    pub(super) async fn delete_collection(
        &self,
        request: Request<DeleteCollectionRequest>,
    ) -> Result<Response<hyperspace_proto::hyperspace::StatusResponse>, Status> {
        let ctx = get_grpc_ctx(&request);
        if ctx.role == security::UserRole::ReadOnly {
            return Err(Status::permission_denied(
                "ReadOnly API key cannot delete collections",
            ));
        }
        let client_ip = request
            .remote_addr()
            .map(|addr| addr.ip().to_string())
            .unwrap_or_else(|| "unknown".to_string());
        let req = request.into_inner();
        let name = req.name.clone();

        let (owner, col_name) = resolve_collection(&ctx, &name, security::UserRole::Admin)?;
        let result = self.manager.delete_collection(&owner, &col_name).await;

        let audit_status = match &result {
            Ok(_) => Ok(()),
            Err(e) => Err(e.as_str()),
        };
        crate::audit_log::log_action(
            crate::audit_log::AuditLogLevel::Low,
            &ctx.user_id,
            "DELETE_COLLECTION",
            Some(&name),
            audit_status,
            &client_ip,
        );

        result
            .map(|_| {
                Response::new(hyperspace_proto::hyperspace::StatusResponse {
                    status: format!("Collection '{}' deleted.", name),
                })
            })
            .map_err(Status::not_found)
    }

    pub(super) async fn freeze_collection(
        &self,
        request: Request<hyperspace_proto::hyperspace::FreezeCollectionRequest>,
    ) -> Result<Response<hyperspace_proto::hyperspace::StatusResponse>, Status> {
        let ctx = get_grpc_ctx(&request);
        if ctx.role == security::UserRole::ReadOnly {
            return Err(Status::permission_denied(
                "ReadOnly API key cannot freeze collections",
            ));
        }
        let client_ip = request
            .remote_addr()
            .map(|addr| addr.ip().to_string())
            .unwrap_or_else(|| "unknown".to_string());
        let req = request.into_inner();
        let name = req.name.clone();

        let (owner, col_name) = resolve_collection(&ctx, &name, security::UserRole::Admin)?;

        let result = async {
            if col_name.is_empty() {
                return Err(Status::invalid_argument("Collection name cannot be empty"));
            }
            self.manager
                .freeze_collection(&owner, &col_name)
                .await
                .map_err(Status::not_found)
        }
        .await;

        let audit_status = match &result {
            Ok(_) => Ok(()),
            Err(e) => Err(e.message()),
        };
        crate::audit_log::log_action(
            crate::audit_log::AuditLogLevel::Low,
            &ctx.user_id,
            "FREEZE_COLLECTION",
            Some(&name),
            audit_status,
            &client_ip,
        );

        result.map(|_| {
            Response::new(hyperspace_proto::hyperspace::StatusResponse {
                status: format!("Collection '{}' frozen.", name),
            })
        })
    }

    pub(super) async fn unfreeze_collection(
        &self,
        request: Request<hyperspace_proto::hyperspace::UnfreezeCollectionRequest>,
    ) -> Result<Response<hyperspace_proto::hyperspace::StatusResponse>, Status> {
        let ctx = get_grpc_ctx(&request);
        if ctx.role == security::UserRole::ReadOnly {
            return Err(Status::permission_denied(
                "ReadOnly API key cannot unfreeze collections",
            ));
        }
        let client_ip = request
            .remote_addr()
            .map(|addr| addr.ip().to_string())
            .unwrap_or_else(|| "unknown".to_string());
        let req = request.into_inner();
        let name = req.name.clone();

        let (owner, col_name) = resolve_collection(&ctx, &name, security::UserRole::Admin)?;

        let result = async {
            if col_name.is_empty() {
                return Err(Status::invalid_argument("Collection name cannot be empty"));
            }
            self.manager
                .unfreeze_collection(&owner, &col_name)
                .await
                .map_err(Status::not_found)
        }
        .await;

        let audit_status = match &result {
            Ok(_) => Ok(()),
            Err(e) => Err(e.message()),
        };
        crate::audit_log::log_action(
            crate::audit_log::AuditLogLevel::Low,
            &ctx.user_id,
            "UNFREEZE_COLLECTION",
            Some(&name),
            audit_status,
            &client_ip,
        );

        result.map(|_| {
            Response::new(hyperspace_proto::hyperspace::StatusResponse {
                status: format!("Collection '{}' unfrozen.", name),
            })
        })
    }

    pub(super) async fn list_collections(
        &self,
        request: Request<Empty>,
    ) -> Result<Response<ListCollectionsResponse>, Status> {
        let ctx = get_grpc_ctx(&request);
        let mut collections = self.manager.list_detailed(&ctx.user_id).await;

        // Add shared collections
        let shared = security::list_shared_collections(&ctx.user_id);
        for (owner, name, _) in shared {
            if let Some(col) = self.manager.get(&owner, &name).await {
                let meta = self.manager.get_metadata(&owner, &name).await;
                let schema = meta.as_ref().and_then(|m| m.schema.clone());
                let encrypted = meta.map(|m| m.encrypted);
                collections.push(hyperspace_proto::hyperspace::CollectionSummary {
                    name: format!("{owner}/{name}"),
                    count: col.count() as u64,
                    schema,
                    encrypted,
                });
            }
        }

        Ok(Response::new(ListCollectionsResponse { collections }))
    }

    pub(super) async fn get_collection_stats(
        &self,
        request: Request<CollectionStatsRequest>,
    ) -> Result<Response<CollectionStatsResponse>, Status> {
        let user_id = get_user_id(&request);
        let req = request.into_inner();
        if let Some(col) = self.manager.get(&user_id, &req.name).await {
            let usage = col.get_usage();
            let meta = self.manager.get_metadata(&user_id, &req.name).await;
            let schema = meta.as_ref().and_then(|m| m.schema.clone());
            let encrypted = meta.map(|m| m.encrypted);
            Ok(Response::new(CollectionStatsResponse {
                count: col.count() as u64,
                indexing_queue: col.queue_size(),
                disk_usage_bytes: usage.disk_usage_bytes,
                ram_usage_bytes: usage.ram_usage_bytes,
                active_tasks: usage.active_indexing_tasks,
                schema,
                encrypted,
            }))
        } else {
            Err(Status::not_found("Collection not found"))
        }
    }
}
