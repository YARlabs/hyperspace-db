//! Event streams and delta synchronization.

#[allow(clippy::wildcard_imports)] // one module, split over files
use super::*;

impl HyperspaceService {
    pub(super) async fn get_digest(
        &self,
        request: Request<DigestRequest>,
    ) -> Result<Response<DigestResponse>, Status> {
        let user_id = get_user_id(&request);
        let req = request.into_inner();
        let name = if req.collection.is_empty() {
            "default"
        } else {
            &req.collection
        };

        if let Some(col) = self.manager.get(&user_id, name).await {
            let clock = self.manager.get_cluster_clock();
            Ok(Response::new(DigestResponse {
                logical_clock: clock,
                state_hash: col.state_hash(),
                buckets: col.buckets(),
                count: col.count() as u64,
            }))
        } else {
            Err(Status::not_found("Collection not found"))
        }
    }

    pub(super) async fn replicate(
        &self,
        request: Request<hyperspace_proto::hyperspace::ReplicationRequest>,
    ) -> Result<Response<<Self as Database>::ReplicateStream>, Status> {
        if !self.replication_allowed {
            return Err(Status::permission_denied("Replication export is disabled on this node. Set HS_REPLICATION_ALLOWED=true to enable."));
        }

        if self.role == "follower" {
            return Err(Status::failed_precondition(
                "I am a follower, cannot replicate from me",
            ));
        }

        // Extract peer address
        let peer_addr = request
            .remote_addr()
            .map_or_else(|| "unknown".to_string(), |addr| addr.to_string());

        let req = request.into_inner();
        tracing::info!(
            "📡 Follower connected: {peer_addr} (Last clock: {})",
            req.last_logical_clock
        );

        // Register follower
        {
            let mut state = self.manager.cluster_state.write().await;
            if !state.downstream_peers.contains(&peer_addr) {
                state.downstream_peers.push(peer_addr.clone());
            }
        }

        let mut rx = self.replication_tx.subscribe();
        let (tx, out_rx) = mpsc::channel(100);
        let manager = self.manager.clone();
        let peer_addr_clone = peer_addr.clone();

        tokio::spawn(async move {
            loop {
                let event = match rx.recv().await {
                    Ok(event) => event,
                    Err(broadcast::error::RecvError::Lagged(skipped)) => {
                        // Never skip silently: the client has to know its copy is incomplete.
                        let _ = tx
                            .send(Err(Status::data_loss(format!(
                                "The reader is too slow: {skipped} changes were lost"
                            ))))
                            .await;
                        break;
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                };
                let log = match event {
                    replication::Event::Log(log) => log,
                    replication::Event::Created { info, clock } => ReplicationLog {
                        logical_clock: clock,
                        origin_node_id: String::new(),
                        collection: info.name,
                        operation: Some(replication_log::Operation::CreateCollection(
                            hyperspace_proto::hyperspace::CreateCollectionOp {
                                schema: info.schema,
                            },
                        )),
                    },
                    replication::Event::Payloads { .. }
                    | replication::Event::Edges { .. }
                    | replication::Event::Resync => continue,
                };
                if tx.send(Ok(log)).await.is_err() {
                    break;
                }
            }
            // Unregister on disconnect
            let mut state = manager.cluster_state.write().await;
            state.downstream_peers.retain(|p| p != &peer_addr_clone);
            tracing::info!("📡 Follower disconnected: {peer_addr_clone}");
        });

        Ok(Response::new(ReceiverStream::new(out_rx)))
    }

    pub(super) async fn subscribe_to_events(
        &self,
        request: Request<EventSubscriptionRequest>,
    ) -> Result<Response<<Self as Database>::SubscribeToEventsStream>, Status> {
        let ctx = get_grpc_ctx(&request);
        let req = request.into_inner();
        let wanted: HashSet<i32> = req.types.into_iter().collect();
        let mut filter = req.collection.unwrap_or_default();
        // Events carry internal names, `{user}_{collection}`. A caller sees its own
        // collections, those shared with it when it names them, and everything as the
        // main administrator.
        let own_prefix = format!("{}_", ctx.user_id);
        let sees_all = ctx.user_id == "default_admin";
        if filter.contains('/') {
            let (owner, name) = resolve_collection(&ctx, &filter, security::UserRole::ReadOnly)?;
            filter = format!("{owner}_{name}");
        } else if !filter.is_empty() && !sees_all && !filter.starts_with(&own_prefix) {
            filter = format!("{own_prefix}{filter}");
        }
        let allowed = move |collection: &str| {
            if filter.is_empty() {
                sees_all || collection.starts_with(&own_prefix)
            } else {
                collection == filter
                    || (sees_all && collection.strip_prefix(&own_prefix) == Some(filter.as_str()))
            }
        };
        let mut rx = self.replication_tx.subscribe();
        let (tx, out_rx) = mpsc::channel(100);

        tokio::spawn(async move {
            loop {
                let log = match rx.recv().await {
                    Ok(replication::Event::Log(log)) => log,
                    Ok(_) => continue,
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(skipped)) => {
                        tracing::warn!("⚠️ Event stream lagged, skipped {skipped} messages");
                        continue;
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                };

                if !allowed(&log.collection) {
                    continue;
                }

                let event = match log.operation {
                    Some(replication_log::Operation::Insert(op)) => {
                        let ty = EventType::VectorInserted as i32;
                        if !wanted.is_empty() && !wanted.contains(&ty) {
                            continue;
                        }
                        let typed_metadata = if op.typed_metadata.is_empty() {
                            extract_typed_metadata(&op.metadata)
                        } else {
                            op.typed_metadata
                        };
                        let metadata = strip_internal_metadata(&op.metadata);
                        EventMessage {
                            r#type: ty,
                            payload: Some(hyperspace_proto::hyperspace::event_message::Payload::VectorInserted(
                                VectorInsertedEvent {
                                    id: op.id,
                                    collection: log.collection.clone(),
                                    logical_clock: log.logical_clock,
                                    origin_node_id: log.origin_node_id.clone(),
                                    metadata,
                                    typed_metadata,
                                },
                            )),
                        }
                    }
                    Some(replication_log::Operation::Delete(op)) => {
                        let ty = EventType::VectorDeleted as i32;
                        if !wanted.is_empty() && !wanted.contains(&ty) {
                            continue;
                        }
                        EventMessage {
                            r#type: ty,
                            payload: Some(
                                hyperspace_proto::hyperspace::event_message::Payload::VectorDeleted(
                                    VectorDeletedEvent {
                                        id: op.id,
                                        collection: log.collection.clone(),
                                        logical_clock: log.logical_clock,
                                        origin_node_id: log.origin_node_id.clone(),
                                    },
                                ),
                            ),
                        }
                    }
                    _ => continue,
                };

                if tx.send(Ok(event)).await.is_err() {
                    break;
                }
            }
        });

        Ok(Response::new(ReceiverStream::new(out_rx)))
    }

    pub(super) async fn sync_handshake(
        &self,
        request: Request<SyncHandshakeRequest>,
    ) -> Result<Response<SyncHandshakeResponse>, Status> {
        let user_id = get_user_id(&request);
        let req = request.into_inner();
        let col_name = if req.collection.is_empty() {
            "default"
        } else {
            &req.collection
        };

        let col = self
            .manager
            .get(&user_id, col_name)
            .await
            .ok_or_else(|| Status::not_found(format!("Collection '{col_name}' not found")))?;

        let server_buckets = col.buckets();
        let server_clock = self.manager.get_cluster_clock();
        let server_count = col.count() as u64;

        if let Some(reason) = crate::sync::CollectionDigest::untracked(col.count(), &server_buckets)
        {
            return Err(Status::failed_precondition(reason));
        }

        // Compare bucket hashes to find diffs
        let client_buckets = &req.client_buckets;
        if client_buckets.len() != server_buckets.len() {
            return Err(Status::invalid_argument(format!(
                "Bucket count mismatch: client={}, server={}",
                client_buckets.len(),
                server_buckets.len()
            )));
        }

        let mut diff_buckets = Vec::new();
        for (i, (client_hash, server_hash)) in
            client_buckets.iter().zip(server_buckets.iter()).enumerate()
        {
            if client_hash != server_hash {
                diff_buckets.push(DiffBucket {
                    bucket_index: i as u32,
                    server_hash: *server_hash,
                    client_hash: *client_hash,
                });
            }
        }

        let in_sync = diff_buckets.is_empty();
        if in_sync {
            tracing::info!("🔄 SyncHandshake: '{col_name}' is in sync (client clock={}, server clock={server_clock})", req.client_logical_clock);
        } else {
            tracing::info!(
                "🔄 SyncHandshake: '{col_name}' has {} dirty buckets (client clock={}, server clock={server_clock})",
                diff_buckets.len(),
                req.client_logical_clock
            );
        }

        Ok(Response::new(SyncHandshakeResponse {
            diff_buckets,
            server_logical_clock: server_clock,
            server_count,
            in_sync,
        }))
    }

    pub(super) async fn sync_pull(
        &self,
        request: Request<SyncPullRequest>,
    ) -> Result<Response<<Self as Database>::SyncPullStream>, Status> {
        let user_id = get_user_id(&request);
        let req = request.into_inner();
        let col_name = if req.collection.is_empty() {
            "default".to_string()
        } else {
            req.collection.clone()
        };

        let col = self
            .manager
            .get(&user_id, &col_name)
            .await
            .ok_or_else(|| Status::not_found(format!("Collection '{col_name}' not found")))?;

        let bucket_indices: Vec<u32> = req.bucket_indices;
        if bucket_indices.is_empty() {
            return Err(Status::invalid_argument("No bucket indices specified"));
        }

        tracing::info!(
            "📥 SyncPull: '{col_name}' pulling {} buckets: {:?}",
            bucket_indices.len(),
            &bucket_indices[..bucket_indices.len().min(10)]
        );

        // Extract vectors for the requested buckets
        let vectors = col.peek_buckets(&bucket_indices);
        let total = vectors.len();

        let (tx, rx) = mpsc::channel(256);
        let col_name_clone = col_name.clone();

        tokio::spawn(async move {
            for (id, vector, metadata) in vectors {
                let bucket_index = (id as usize % crate::sync::SYNC_BUCKETS) as u32;
                let data = SyncVectorData {
                    collection: col_name_clone.clone(),
                    id,
                    vector,
                    metadata,
                    bucket_index,
                };
                if tx.send(Ok(data)).await.is_err() {
                    break;
                }
            }
            tracing::info!("📥 SyncPull: Streamed {total} vectors for '{col_name}'");
        });

        Ok(Response::new(ReceiverStream::new(rx)))
    }

    pub(super) async fn sync_push(
        &self,
        request: Request<Streaming<SyncVectorData>>,
    ) -> Result<Response<SyncPushResponse>, Status> {
        let user_id = get_user_id(&request);
        let mut stream = request.into_inner();

        let mut accepted = 0u32;
        let mut rejected = 0u32;
        let mut duplicates = 0u32;
        let mut target_collection: Option<String> = None;

        let clock = self.manager.tick_cluster_clock();

        while let Some(data) = stream.message().await? {
            let col_name = if data.collection.is_empty() {
                "default"
            } else {
                &data.collection
            };

            if target_collection.is_none() {
                target_collection = Some(col_name.to_string());
            }

            let Some(col) = self.manager.get(&user_id, col_name).await else {
                rejected += 1;
                continue;
            };

            // Check dimension match
            if data.vector.len() != col.dimension() {
                rejected += 1;
                continue;
            }

            match col
                .insert(
                    &data.vector,
                    data.id,
                    data.metadata,
                    clock,
                    hyperspace_core::Durability::Batch,
                )
                .await
            {
                Ok(()) => accepted += 1,
                Err(_) => duplicates += 1,
            }
        }

        let col_display = target_collection.as_deref().unwrap_or("unknown");
        tracing::info!(
            "📤 SyncPush: '{col_display}' accepted={accepted}, rejected={rejected}, duplicates={duplicates}"
        );

        Ok(Response::new(SyncPushResponse {
            accepted,
            rejected,
            duplicates,
        }))
    }
}
