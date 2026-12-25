//! Leader/follower replication.
//!
//! The leader numbers its changes and keeps the latest ones in memory ([`Hub`]). A follower
//! that knows its position gets the changes after it; any other follower gets a full
//! snapshot first. Changes made while the snapshot is read are replayed after it: they carry
//! whole points, so applying one that the snapshot already contains is harmless.
//!
//! A follower that fails to apply something forgets its position and synchronizes again, so
//! it never silently diverges.

use crate::manager::{ClusterRole, CollectionManager};
use hyperspace_core::{Collection, Durability};
use hyperspace_proto::hyperspace::replication::{
    change::Change as ChangeKind, follow_event::Event as Message,
    replication_client::ReplicationClient, replication_server::Replication, Change, ChangeBatch,
    CollectionEnd, CollectionInfo, Edge, EdgeBatch, FollowEvent, FollowRequest, Payload,
    PayloadBatch, Point, PointBatch, Position, SnapshotBegin,
};
use hyperspace_proto::hyperspace::{replication_log::Operation, ReplicationLog};
use parking_lot::Mutex;
use prost::Message as _;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::Path;
use std::sync::{Arc, OnceLock, Weak};
use std::time::{Duration, Instant};
use tokio::sync::{broadcast, mpsc, watch};
use tokio_stream::wrappers::ReceiverStream;
use tonic::{Request, Response, Status};

/// Something that happened on this node, in the order it was logged.
#[derive(Clone, Debug)]
pub enum Event {
    Log(ReplicationLog),
    Created {
        info: CollectionInfo,
        clock: u64,
    },
    Payloads {
        collection: String,
        entries: Vec<(u32, Vec<u8>)>,
    },
    Edges {
        collection: String,
        linked: Vec<EdgeTuple>,
        unlinked: Vec<EdgeTuple>,
    },
    /// Something changed that events do not describe: followers start over.
    Resync,
}

/// `(source, target, relation, weight)`.
type EdgeTuple = (u32, u32, u16, f32);

fn to_edges(edges: &[EdgeTuple]) -> Vec<Edge> {
    edges
        .iter()
        .map(|&(source, target, relation, weight)| Edge {
            source,
            target,
            relation: u32::from(relation),
            weight,
        })
        .collect()
}

fn from_edges(edges: &[Edge]) -> Vec<EdgeTuple> {
    edges
        .iter()
        .map(|e| (e.source, e.target, e.relation as u16, e.weight))
        .collect()
}

const MESSAGE_BYTES: usize = 8 * 1024 * 1024;
/// A message may exceed [`MESSAGE_BYTES`] by one point with its payload.
const MAX_MESSAGE_BYTES: usize = 256 * 1024 * 1024;
const SNAPSHOT_BATCH: usize = 256;
const RETRY_DELAY: Duration = Duration::from_secs(2);
/// An idle leader reports its position this often.
const HEARTBEAT: Duration = Duration::from_secs(5);
const SNAPSHOT_EDGES: usize = 100_000;
/// In the data directory of a follower that completed a synchronization: whatever the leader
/// does not have may be deleted from it.
const REPLICA_MARKER: &str = "replica.json";

// --- Progress ---

/// What this node knows about replication: as a leader about its followers, as a follower
/// about itself.
#[derive(Default)]
pub struct Progress {
    followers: Mutex<HashMap<String, FollowerProgress>>,
    own: Mutex<Option<OwnProgress>>,
}

struct FollowerProgress {
    since: Instant,
    synchronizing: bool,
    behind: u64,
}

struct OwnProgress {
    state: &'static str,
    error: Option<String>,
    behind: u64,
    last_message: Option<Instant>,
    /// When nothing was missing for the last time.
    caught_up: Option<Instant>,
}

/// A follower as its leader sees it.
#[derive(serde::Serialize)]
pub struct FollowerStatus {
    pub address: String,
    pub state: &'static str,
    /// Changes that were not sent to it yet.
    pub changes_behind: u64,
    pub connected_secs: u64,
}

/// This follower.
#[derive(serde::Serialize)]
pub struct OwnStatus {
    /// `connecting`, `synchronizing` (a full copy is under way) or `following`.
    pub state: &'static str,
    pub error: Option<String>,
    /// Changes of the leader that are not applied here yet, as of its last message.
    pub changes_behind: u64,
    /// Seconds since this node had everything the leader had; `None` before the first time.
    pub seconds_behind: Option<u64>,
    pub last_contact_secs: Option<u64>,
}

impl Progress {
    pub fn followers(&self) -> Vec<FollowerStatus> {
        let mut list: Vec<FollowerStatus> = self
            .followers
            .lock()
            .iter()
            .map(|(address, f)| FollowerStatus {
                address: address.clone(),
                state: if f.synchronizing {
                    "synchronizing"
                } else {
                    "following"
                },
                changes_behind: f.behind,
                connected_secs: f.since.elapsed().as_secs(),
            })
            .collect();
        list.sort_by(|a, b| a.address.cmp(&b.address));
        list
    }

    /// `None` on a leader.
    pub fn own(&self) -> Option<OwnStatus> {
        self.own.lock().as_ref().map(|own| {
            let silence = own.last_message.map(|t| t.elapsed());
            let current = own.state == "following"
                && own.behind == 0
                && silence.is_some_and(|s| s < HEARTBEAT * 3);
            OwnStatus {
                state: own.state,
                error: own.error.clone(),
                changes_behind: own.behind,
                seconds_behind: if current {
                    Some(0)
                } else {
                    own.caught_up.map(|t| t.elapsed().as_secs())
                },
                last_contact_secs: silence.map(|s| s.as_secs()),
            }
        })
    }

    fn sent(&self, peer: &str, behind: u64) {
        if let Some(f) = self.followers.lock().get_mut(peer) {
            f.synchronizing = false;
            f.behind = behind;
        }
    }

    fn update(&self, change: impl FnOnce(&mut OwnProgress)) {
        change(self.own.lock().get_or_insert(OwnProgress {
            state: "connecting",
            error: None,
            behind: 0,
            last_message: None,
            caught_up: None,
        }));
    }
}

// --- Leader ---

#[derive(Default)]
struct Ring {
    first: u64,
    changes: VecDeque<(Arc<Change>, usize)>,
    bytes: usize,
}

impl Ring {
    fn next(&self) -> u64 {
        self.first + self.changes.len() as u64
    }

    fn push(&mut self, change: Change, limit: usize) {
        let size = change.encoded_len();
        self.changes.push_back((Arc::new(change), size));
        self.bytes += size;
        while self.bytes > limit {
            let Some((_, size)) = self.changes.pop_front() else {
                break;
            };
            self.bytes -= size;
            self.first += 1;
        }
    }

    /// Changes were lost: no position up to now can be continued.
    fn break_sequence(&mut self) {
        self.first = self.next() + 1;
        self.changes.clear();
        self.bytes = 0;
    }

    /// Changes from `position` on, up to about [`MESSAGE_BYTES`]; `None` if some are gone.
    fn read(&self, position: u64) -> Option<Vec<Arc<Change>>> {
        if position < self.first || position > self.next() {
            return None;
        }
        let mut bytes = 0;
        Some(
            self.changes
                .iter()
                .skip((position - self.first) as usize)
                .take_while(|(_, size)| {
                    let fits = bytes == 0 || bytes + size <= MESSAGE_BYTES;
                    bytes += size;
                    fits
                })
                .map(|(change, _)| Arc::clone(change))
                .collect(),
        )
    }
}

/// Numbered recent changes of the leader.
struct Hub {
    /// Identifies this run of the leader; positions of another run mean nothing.
    epoch: String,
    ring: Mutex<Ring>,
    next: watch::Sender<u64>,
}

impl Hub {
    fn start(mut events: broadcast::Receiver<Event>, limit: usize) -> Arc<Self> {
        let hub = Arc::new(Self {
            epoch: uuid::Uuid::new_v4().to_string(),
            ring: Mutex::default(),
            next: watch::channel(0).0,
        });
        let feed = Arc::clone(&hub);
        tokio::spawn(async move {
            loop {
                let change = match events.recv().await {
                    Ok(Event::Resync) => {
                        let next = {
                            let mut ring = feed.ring.lock();
                            ring.break_sequence();
                            ring.next()
                        };
                        feed.next.send_replace(next);
                        continue;
                    }
                    Ok(event) => to_change(event),
                    Err(broadcast::error::RecvError::Lagged(n)) => {
                        tracing::warn!(
                            "Replication fell {n} changes behind the writers: followers will \
                             synchronize again (raise HS_EVENT_STREAM_BUFFER)"
                        );
                        feed.ring.lock().break_sequence();
                        continue;
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                };
                let next = {
                    let mut ring = feed.ring.lock();
                    ring.push(change, limit);
                    ring.next()
                };
                feed.next.send_replace(next);
            }
        });
        hub
    }

    fn position(&self, next_sequence: u64) -> Position {
        Position {
            epoch: self.epoch.clone(),
            next_sequence,
        }
    }
}

fn to_change(event: Event) -> Change {
    let change = match event {
        Event::Resync => return Change { change: None },
        Event::Log(log) => ChangeKind::Log(log),
        Event::Created { info, .. } => ChangeKind::Created(info),
        Event::Payloads {
            collection,
            entries,
        } => ChangeKind::Payloads(PayloadBatch {
            collection,
            payloads: entries
                .into_iter()
                .map(|(id, data)| Payload { id, data })
                .collect(),
        }),
        Event::Edges {
            collection,
            linked,
            unlinked,
        } => ChangeKind::Edges(EdgeBatch {
            collection,
            linked: to_edges(&linked),
            unlinked: to_edges(&unlinked),
        }),
    };
    Change {
        change: Some(change),
    }
}

fn change_collection(change: &Change) -> &str {
    match &change.change {
        Some(ChangeKind::Log(log)) => &log.collection,
        Some(ChangeKind::Created(info)) => &info.name,
        Some(ChangeKind::Payloads(batch)) => &batch.collection,
        Some(ChangeKind::Edges(batch)) => &batch.collection,
        None => "",
    }
}

/// Serves followers.
pub struct ReplicationService {
    manager: Arc<CollectionManager>,
    events: broadcast::Sender<Event>,
    allowed: bool,
    /// Started by the first follower: without one, writers skip building events.
    hub: OnceLock<Arc<Hub>>,
}

impl ReplicationService {
    pub fn new(
        manager: Arc<CollectionManager>,
        events: broadcast::Sender<Event>,
        allowed: bool,
    ) -> Self {
        Self {
            manager,
            events,
            allowed,
            hub: OnceLock::new(),
        }
    }

    pub fn into_server(
        self,
    ) -> hyperspace_proto::hyperspace::replication::replication_server::ReplicationServer<Self>
    {
        hyperspace_proto::hyperspace::replication::replication_server::ReplicationServer::new(self)
            .max_encoding_message_size(MAX_MESSAGE_BYTES)
    }
}

#[tonic::async_trait]
impl Replication for ReplicationService {
    type FollowStream = ReceiverStream<Result<FollowEvent, Status>>;

    async fn follow(
        &self,
        request: Request<FollowRequest>,
    ) -> Result<Response<Self::FollowStream>, Status> {
        if !self.allowed {
            return Err(Status::permission_denied(
                "Replication is disabled on this node. Set HS_REPLICATION_ALLOWED=true to enable",
            ));
        }
        if self.manager.cluster_state.read().await.role == ClusterRole::Follower {
            return Err(Status::failed_precondition(
                "This node is a follower itself; follow its leader",
            ));
        }
        let peer = request
            .remote_addr()
            .map_or_else(|| "unknown".to_string(), |a| a.to_string());
        let request = request.into_inner();
        let hub = Arc::clone(self.hub.get_or_init(|| {
            let mb = std::env::var("HS_REPLICATION_BUFFER_MB")
                .ok()
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(64)
                .max(1);
            Hub::start(self.events.subscribe(), mb * 1024 * 1024)
        }));
        let manager = Arc::clone(&self.manager);
        let (tx, rx) = mpsc::channel(4);
        tokio::spawn(async move {
            tracing::info!("Follower {peer} connected");
            let peers = &manager.cluster_state;
            peers.write().await.downstream_peers.push(peer.clone());
            manager.replication.followers.lock().insert(
                peer.clone(),
                FollowerProgress {
                    since: Instant::now(),
                    synchronizing: true,
                    behind: 0,
                },
            );
            if let Err(status) = feed(&manager, &hub, request, &tx, &peer).await {
                tracing::warn!("Follower {peer}: {status}");
                let _ = tx.send(Err(status)).await;
            }
            peers.write().await.downstream_peers.retain(|p| *p != peer);
            manager.replication.followers.lock().remove(&peer);
            tracing::info!("Follower {peer} disconnected");
        });
        Ok(Response::new(ReceiverStream::new(rx)))
    }
}

type Outbox = mpsc::Sender<Result<FollowEvent, Status>>;

/// `false` when the follower is gone.
async fn send(tx: &Outbox, event: Message) -> bool {
    tx.send(Ok(FollowEvent { event: Some(event) }))
        .await
        .is_ok()
}

async fn feed(
    manager: &Arc<CollectionManager>,
    hub: &Hub,
    request: FollowRequest,
    tx: &Outbox,
    peer: &str,
) -> Result<(), Status> {
    let prefix = if request.user_id.is_empty() {
        String::new()
    } else {
        format!("{}_", request.user_id)
    };
    let mut next = hub.next.subscribe();
    let known = request.epoch == hub.epoch && hub.ring.lock().read(request.next_sequence).is_some();
    let mut position = if known {
        request.next_sequence
    } else {
        // Taken before anything is read, so no change can fall between the two.
        let position = hub.ring.lock().next();
        if !send_snapshot(manager, &prefix, tx).await?
            || !send(tx, Message::SnapshotEnd(hub.position(position))).await
        {
            return Ok(());
        }
        position
    };
    let mut announced = false;
    loop {
        next.borrow_and_update();
        let (batch, head) = {
            let ring = hub.ring.lock();
            (ring.read(position), ring.next())
        };
        let batch = batch.ok_or_else(|| {
            Status::data_loss(
                "The follower fell behind the changes kept in memory and has to synchronize \
                 again (raise HS_REPLICATION_BUFFER_MB if this repeats)",
            )
        })?;
        if batch.is_empty() && announced {
            tokio::select! {
                changed = next.changed() => if changed.is_err() { return Ok(()) },
                () = tx.closed() => return Ok(()),
                () = tokio::time::sleep(HEARTBEAT) => announced = false,
            }
            continue;
        }
        announced = batch.is_empty();
        position += batch.len() as u64;
        let changes = batch
            .iter()
            .filter(|c| change_collection(c).starts_with(&prefix))
            .map(|c| Change::clone(c))
            .collect();
        let message = Message::Changes(ChangeBatch {
            next: Some(hub.position(position)),
            changes,
            head,
        });
        manager
            .replication
            .sent(peer, head.saturating_sub(position));
        if !send(tx, message).await {
            return Ok(());
        }
    }
}

async fn send_snapshot(
    manager: &Arc<CollectionManager>,
    prefix: &str,
    tx: &Outbox,
) -> Result<bool, Status> {
    if !send(tx, Message::SnapshotBegin(SnapshotBegin {})).await {
        return Ok(false);
    }
    for name in manager.list_stored() {
        if !name.starts_with(prefix) {
            continue;
        }
        let Some(collection) = manager.get_internal(&name).await else {
            if manager.list_stored().contains(&name) {
                // The follower would take its absence for a deletion.
                return Err(Status::internal(format!(
                    "Collection '{name}' cannot be opened on the leader"
                )));
            }
            continue;
        };
        let Some(info) = manager.collection_info(&name) else {
            continue;
        };
        if !send(tx, Message::CollectionBegin(info)).await
            || !send_points(&collection, tx).await?
            || !send_edges(&collection, &name, tx).await?
            || !send(tx, Message::CollectionEnd(CollectionEnd {})).await
        {
            return Ok(false);
        }
    }
    Ok(true)
}

async fn send_edges(
    collection: &Arc<dyn Collection>,
    name: &str,
    tx: &Outbox,
) -> Result<bool, Status> {
    let reader = Arc::clone(collection);
    let edges = tokio::task::spawn_blocking(move || reader.graph_edges())
        .await
        .map_err(|e| Status::internal(format!("Snapshot failed: {e}")))?;
    // One message at least: it tells the follower that the leader sends edges at all.
    for part in edges
        .chunks(SNAPSHOT_EDGES)
        .chain(edges.is_empty().then_some(&[][..]))
    {
        let batch = EdgeBatch {
            collection: name.to_string(),
            linked: to_edges(part),
            unlinked: Vec::new(),
        };
        if !send(tx, Message::Edges(batch)).await {
            return Ok(false);
        }
    }
    Ok(true)
}

async fn send_points(collection: &Arc<dyn Collection>, tx: &Outbox) -> Result<bool, Status> {
    let failed = |e: tokio::task::JoinError| Status::internal(format!("Snapshot failed: {e}"));
    let reader = Arc::clone(collection);
    let ids = tokio::task::spawn_blocking(move || reader.point_ids())
        .await
        .map_err(failed)?;
    for chunk in ids.chunks(SNAPSHOT_BATCH) {
        let reader = Arc::clone(collection);
        let wanted = chunk.to_vec();
        let points = tokio::task::spawn_blocking(move || {
            let mut points = reader.get_points(&wanted);
            if points.len() < wanted.len() {
                // Deleted meanwhile, or being moved between segments: only a second miss
                // counts as deleted.
                let found: HashSet<u32> = points.iter().map(|p| p.0).collect();
                let missing: Vec<u32> = wanted
                    .into_iter()
                    .filter(|id| !found.contains(id))
                    .collect();
                points.extend(reader.get_points(&missing));
            }
            points
        })
        .await
        .map_err(failed)?;
        let found: Vec<u32> = points.iter().map(|p| p.0).collect();
        let payloads = collection.fetch_payloads(&found).await;
        let logical_clock = collection.last_clock();
        let mut batch = Vec::with_capacity(points.len());
        let mut bytes = 0;
        for ((id, vector, metadata), payload) in points.into_iter().zip(payloads) {
            let point = Point {
                id,
                vector,
                metadata,
                payload,
            };
            bytes += point.encoded_len();
            batch.push(point);
            if bytes >= MESSAGE_BYTES {
                bytes = 0;
                let points = std::mem::take(&mut batch);
                let message = PointBatch {
                    logical_clock,
                    points,
                };
                if !send(tx, Message::Points(message)).await {
                    return Ok(false);
                }
            }
        }
        let message = PointBatch {
            logical_clock,
            points: batch,
        };
        if !message.points.is_empty() && !send(tx, Message::Points(message)).await {
            return Ok(false);
        }
    }
    Ok(true)
}

/// A node that starts as a leader takes its own writes: it is no longer a mere replica.
pub fn forget_replica(data_dir: &Path) {
    let _ = std::fs::remove_file(data_dir.join(REPLICA_MARKER));
}

// --- Follower ---

#[derive(Clone)]
pub struct FollowerConfig {
    pub leader: String,
    pub api_key: Option<String>,
    pub user_id: Option<String>,
}

/// Keeps this node a copy of the leader until the manager is dropped.
pub async fn run_follower(manager: Weak<CollectionManager>, config: FollowerConfig) {
    let mut position = Position::default();
    if let Some(manager) = manager.upgrade() {
        manager.replication.update(|_| {});
    }
    loop {
        if let Err(e) = follow(&manager, &config, &mut position).await {
            tracing::error!("Replication from {}: {e}", config.leader);
            if let Some(manager) = manager.upgrade() {
                manager.replication.update(|own| {
                    own.state = "connecting";
                    own.error = Some(e);
                });
            }
        }
        if manager.strong_count() == 0 {
            return;
        }
        tokio::time::sleep(RETRY_DELAY).await;
    }
}

async fn connect(leader: &str) -> Result<tonic::transport::Channel, String> {
    let mut endpoint = tonic::transport::Channel::from_shared(leader.to_string())
        .map_err(|e| format!("invalid address: {e}"))?
        .connect_timeout(Duration::from_secs(10))
        .http2_keep_alive_interval(Duration::from_secs(10))
        .keep_alive_timeout(Duration::from_secs(20))
        .keep_alive_while_idle(true);
    if leader.starts_with("https://") {
        let mut tls = tonic::transport::ClientTlsConfig::new();
        let ca = std::env::var("HS_LEADER_CA")
            .map_err(|_| "HS_LEADER_CA (a PEM file) is needed for an https:// leader")?;
        let pem = std::fs::read(&ca).map_err(|e| format!("cannot read {ca}: {e}"))?;
        tls = tls.ca_certificate(tonic::transport::Certificate::from_pem(pem));
        endpoint = endpoint.tls_config(tls).map_err(|e| e.to_string())?;
    }
    endpoint
        .connect()
        .await
        .map_err(|e| format!("cannot connect: {e}"))
}

async fn follow(
    manager: &Weak<CollectionManager>,
    config: &FollowerConfig,
    position: &mut Position,
) -> Result<(), String> {
    let channel = connect(&config.leader).await?;
    let mut client = ReplicationClient::new(channel).max_decoding_message_size(MAX_MESSAGE_BYTES);
    let mut request = Request::new(FollowRequest {
        epoch: position.epoch.clone(),
        next_sequence: position.next_sequence,
        user_id: config.user_id.clone().unwrap_or_default(),
    });
    if let Some(key) = &config.api_key {
        let key = key.parse().map_err(|_| "invalid API key format")?;
        request.metadata_mut().insert("x-api-key", key);
    }
    let mut stream = client
        .follow(request)
        .await
        .map_err(|s| s.to_string())?
        .into_inner();
    let mut snapshot: Option<SnapshotState> = None;
    while let Some(message) = stream.message().await.map_err(|s| {
        if s.code() == tonic::Code::DataLoss {
            *position = Position::default();
        }
        s.to_string()
    })? {
        let Some(manager) = manager.upgrade() else {
            return Ok(());
        };
        let Some(event) = message.event else { continue };
        // Until this message is applied the position is unknown: any failure below leads to
        // a full synchronization.
        let before = std::mem::take(position);
        manager.replication.update(|own| {
            own.error = None;
            own.last_message = Some(Instant::now());
        });
        *position = apply(&manager, event, &mut snapshot, config)
            .await?
            .unwrap_or(before);
    }
    Err("the leader closed the stream".into())
}

#[derive(Default)]
struct SnapshotState {
    collections: HashSet<String>,
    current: Option<Current>,
}

/// The collection that a snapshot is filling.
struct Current {
    collection: Arc<dyn Collection>,
    points: roaring::RoaringBitmap,
    /// `None` from leaders that do not send edges.
    edges: Option<Vec<EdgeTuple>>,
}

/// Applies one message; returns the new position if it changed.
async fn apply(
    manager: &CollectionManager,
    event: Message,
    snapshot: &mut Option<SnapshotState>,
    config: &FollowerConfig,
) -> Result<Option<Position>, String> {
    const OUT_OF_ORDER: &str = "unexpected message in the replication stream";
    match event {
        Message::SnapshotBegin(_) => {
            tracing::info!("Synchronizing all data from {}", config.leader);
            *snapshot = Some(SnapshotState::default());
            manager
                .replication
                .update(|own| own.state = "synchronizing");
        }
        Message::CollectionBegin(info) => {
            let state = snapshot.as_mut().ok_or(OUT_OF_ORDER)?;
            state.collections.insert(info.name.clone());
            let collection = ensure_collection(manager, info).await?;
            state.current = Some(Current {
                collection,
                points: roaring::RoaringBitmap::new(),
                edges: None,
            });
        }
        Message::Points(batch) => {
            let current = snapshot
                .as_mut()
                .and_then(|s| s.current.as_mut())
                .ok_or(OUT_OF_ORDER)?;
            current.points.extend(batch.points.iter().map(|p| p.id));
            manager.merge_cluster_clock(batch.logical_clock);
            store_points(&current.collection, batch).await?;
        }
        Message::Edges(batch) => {
            let current = snapshot
                .as_mut()
                .and_then(|s| s.current.as_mut())
                .ok_or(OUT_OF_ORDER)?;
            let edges = current.edges.get_or_insert_default();
            edges.extend(from_edges(&batch.linked));
        }
        Message::CollectionEnd(_) => {
            let current = snapshot
                .as_mut()
                .and_then(|s| s.current.take())
                .ok_or(OUT_OF_ORDER)?;
            for id in current.collection.point_ids() {
                if !current.points.contains(id) {
                    current.collection.delete(id).await?;
                }
            }
            if let Some(edges) = current.edges {
                replace_edges(current.collection.as_ref(), &edges)?;
            }
        }
        Message::SnapshotEnd(position) => {
            let state = snapshot.take().ok_or(OUT_OF_ORDER)?;
            drop_unknown_collections(manager, &state.collections, config).await?;
            tracing::info!(
                "Synchronized {} collections from {}",
                state.collections.len(),
                config.leader
            );
            return Ok(Some(position));
        }
        Message::Changes(batch) => {
            apply_changes(manager, batch.changes).await?;
            let applied = batch.next.as_ref().map_or(0, |p| p.next_sequence);
            manager.replication.update(|own| {
                own.state = "following";
                own.behind = batch.head.saturating_sub(applied);
                if own.behind == 0 {
                    own.caught_up = Some(Instant::now());
                }
            });
            return Ok(batch.next);
        }
    }
    Ok(None)
}

/// The collection with the leader's settings; one with other settings is replaced.
async fn ensure_collection(
    manager: &CollectionManager,
    info: CollectionInfo,
) -> Result<Arc<dyn Collection>, String> {
    if let Some(existing) = manager.collection_info(&info.name) {
        if existing.schema != info.schema || existing.quantization != info.quantization {
            tracing::warn!(
                "Collection '{}' differs from the leader's: replaced",
                info.name
            );
            manager
                .delete_collection_from_replication(&info.name)
                .await?;
        }
    }
    let name = info.name.clone();
    if manager.collection_info(&name).is_none() {
        manager.create_collection_from_replication(info).await?;
    }
    manager
        .get_internal(&name)
        .await
        .ok_or_else(|| format!("collection '{name}' cannot be opened"))
}

/// Writes the points of a snapshot that differ from the local ones.
async fn store_points(collection: &Arc<dyn Collection>, batch: PointBatch) -> Result<(), String> {
    let ids: Vec<u32> = batch.points.iter().map(|p| p.id).collect();
    let mut local_payloads = collection.fetch_payloads(&ids).await;
    let reader = Arc::clone(collection);
    let wanted = ids.clone();
    let local: HashMap<u32, (Vec<f64>, HashMap<String, String>)> =
        tokio::task::spawn_blocking(move || reader.get_points(&wanted))
            .await
            .map_err(|e| e.to_string())?
            .into_iter()
            .map(|(id, vector, metadata)| (id, (vector, metadata)))
            .collect();
    let mut points = Vec::new();
    let mut payloads = Vec::new();
    for (point, local_payload) in batch.points.into_iter().zip(local_payloads.iter_mut()) {
        if point.payload.is_none() && local_payload.is_some() {
            // The only way to remove a payload.
            collection.delete(point.id).await?;
        } else if local.get(&point.id).is_some_and(|(vector, metadata)| {
            *metadata == point.metadata && same_vector(vector, &point.vector)
        }) {
            if point.payload != *local_payload {
                payloads.extend(point.payload.map(|p| (point.id, p)));
            }
            continue;
        }
        if point.payload != *local_payload {
            payloads.extend(point.payload.map(|p| (point.id, p)));
        }
        points.push((point.vector, point.id, point.metadata));
    }
    if !points.is_empty() {
        collection
            .insert_batch(points, batch.logical_clock, Durability::Default)
            .await?;
    }
    if !payloads.is_empty() {
        collection.insert_payload_batch(payloads).await?;
    }
    Ok(())
}

/// Makes the edges of `collection` equal to `wanted`.
fn replace_edges(collection: &dyn Collection, wanted: &[EdgeTuple]) -> Result<(), String> {
    let key = |e: &EdgeTuple| (e.0, e.1, e.2);
    let local: HashMap<_, f32> = collection
        .graph_edges()
        .iter()
        .map(|e| (key(e), e.3))
        .collect();
    let known: HashSet<_> = wanted.iter().map(key).collect();
    for (source, target, relation) in local.keys().filter(|k| !known.contains(k)) {
        collection.graph_unlink(*source, *target, *relation)?;
    }
    let missing: Vec<EdgeTuple> = wanted
        .iter()
        .filter(|e| local.get(&key(e)).map(|w| w.to_bits()) != Some(e.3.to_bits()))
        .copied()
        .collect();
    if !missing.is_empty() {
        collection.graph_link_batch(&missing)?;
    }
    Ok(())
}

/// Vectors are usually stored as `f32`.
fn same_vector(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(x, y)| (*x as f32).to_bits() == (*y as f32).to_bits())
}

async fn drop_unknown_collections(
    manager: &CollectionManager,
    known: &HashSet<String>,
    config: &FollowerConfig,
) -> Result<(), String> {
    let marker = manager.base_path().join(REPLICA_MARKER);
    let was_replica = marker.exists();
    let prefix = config
        .user_id
        .as_ref()
        .map_or_else(String::new, |u| format!("{u}_"));
    for name in manager.list_stored() {
        if known.contains(&name) || !name.starts_with(&prefix) {
            continue;
        }
        if was_replica {
            tracing::info!("Collection '{name}' was deleted on the leader");
            manager.delete_collection_from_replication(&name).await?;
        } else {
            tracing::warn!(
                "Collection '{name}' does not exist on the leader; kept because this data \
                 directory was not a replica before"
            );
        }
    }
    let text = serde_json::json!({ "leader": config.leader }).to_string();
    crate::storage_util::write_atomic(&marker, text.as_bytes())
        .map_err(|e| format!("cannot write {REPLICA_MARKER}: {e}"))
}

/// Consecutive inserts into one collection, written together.
#[derive(Default)]
struct PendingInserts {
    collection: String,
    points: Vec<(Vec<f64>, u32, HashMap<String, String>)>,
    clock: u64,
}

impl PendingInserts {
    async fn flush(&mut self, manager: &CollectionManager) -> Result<(), String> {
        if self.points.is_empty() {
            return Ok(());
        }
        let points = std::mem::take(&mut self.points);
        if let Some(collection) = existing(manager, &self.collection).await? {
            collection
                .insert_batch(points, self.clock, Durability::Default)
                .await?;
        }
        Ok(())
    }
}

/// A missing collection is normal: a change can be older than the snapshot that no longer
/// contains its collection, and then the deletion follows.
async fn existing(
    manager: &CollectionManager,
    name: &str,
) -> Result<Option<Arc<dyn Collection>>, String> {
    match manager.get_internal(name).await {
        None if manager.collection_info(name).is_some() => {
            Err(format!("collection '{name}' cannot be opened"))
        }
        found => Ok(found),
    }
}

async fn apply_changes(manager: &CollectionManager, changes: Vec<Change>) -> Result<(), String> {
    let mut pending = PendingInserts::default();
    for change in changes {
        let Some(change) = change.change else {
            continue;
        };
        let log = match change {
            ChangeKind::Log(log) => log,
            ChangeKind::Created(info) => {
                pending.flush(manager).await?;
                ensure_collection(manager, info).await?;
                continue;
            }
            ChangeKind::Payloads(batch) => {
                pending.flush(manager).await?;
                if let Some(collection) = existing(manager, &batch.collection).await? {
                    let entries = batch.payloads.into_iter().map(|p| (p.id, p.data)).collect();
                    collection.insert_payload_batch(entries).await?;
                }
                continue;
            }
            ChangeKind::Edges(batch) => {
                pending.flush(manager).await?;
                if let Some(collection) = existing(manager, &batch.collection).await? {
                    if !batch.linked.is_empty() {
                        collection.graph_link_batch(&from_edges(&batch.linked))?;
                    }
                    for (source, target, relation, _) in from_edges(&batch.unlinked) {
                        collection.graph_unlink(source, target, relation)?;
                    }
                }
                continue;
            }
        };
        manager.merge_cluster_clock(log.logical_clock);
        match log.operation {
            Some(Operation::Insert(op)) => {
                if pending.collection != log.collection {
                    pending.flush(manager).await?;
                    pending.collection = log.collection;
                }
                pending.clock = pending.clock.max(log.logical_clock);
                pending.points.push((op.vector, op.id, op.metadata));
            }
            Some(Operation::Delete(op)) => {
                pending.flush(manager).await?;
                if let Some(collection) = existing(manager, &log.collection).await? {
                    collection.delete(op.id).await?;
                }
            }
            Some(Operation::DeleteCollection(_)) => {
                pending.flush(manager).await?;
                manager
                    .delete_collection_from_replication(&log.collection)
                    .await?;
            }
            Some(Operation::CreateCollection(_)) | None => {}
        }
    }
    pending.flush(manager).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn change(n: usize) -> Change {
        to_change(Event::Payloads {
            collection: "c".into(),
            entries: vec![(n as u32 + 1, vec![0; 100])],
        })
    }

    #[test]
    fn ring_serves_known_positions_only() {
        let mut ring = Ring::default();
        assert_eq!(ring.read(0).unwrap().len(), 0);
        assert!(ring.read(1).is_none());
        let limit = change(1).encoded_len() * 3;
        for n in 0..5 {
            ring.push(change(n), limit);
        }
        assert_eq!((ring.first, ring.next()), (2, 5));
        assert!(ring.read(1).is_none());
        assert_eq!(ring.read(2).unwrap().len(), 3);
        assert_eq!(ring.read(5).unwrap().len(), 0);
        ring.break_sequence();
        assert!(
            ring.read(5).is_none(),
            "a lost change must not go unnoticed"
        );
        assert_eq!(ring.read(ring.next()).unwrap().len(), 0);
    }
}
