//! Explicit (user-defined) graph of a collection, addressed by user ids.
//!
//! The graph engine needs small dense node ids, so user ids are numbered in order of first
//! use. Numbers are never reused or changed.
//!
//! Files: `graph.csr` + `graph_id_map.json` hold a snapshot, `graph.journal` every link and
//! unlink since. A change is in the journal before it is acknowledged. Journal records
//! carry user ids and are applied in order, so replaying records that a newer snapshot
//! already contains is harmless.

use crate::replication::Event;
use crate::storage_util::write_atomic;
use dashmap::DashMap;
use hyperspace_core::graph::{EdgeRelation, GraphConfig, GraphEngine, MetadataInductionRule};
use parking_lot::Mutex;
use std::collections::HashMap;
use std::fs::File;
use std::io::{Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use tokio::sync::broadcast;

const SNAPSHOT: &str = "graph.csr";
const ID_MAP: &str = "graph_id_map.json";
const JOURNAL: &str = "graph.journal";
/// Journal size that triggers a new snapshot.
const JOURNAL_LIMIT: u64 = 32 * 1024 * 1024;
const RECORD: usize = 19;

#[derive(Clone, Copy)]
struct Change {
    link: bool,
    source: u32,
    target: u32,
    relation: u16,
    weight: f32,
}

fn checksum(bytes: &[u8]) -> u32 {
    bytes.iter().fold(0x811c_9dc5, |h, b| {
        (h ^ u32::from(*b)).wrapping_mul(0x0100_0193)
    })
}

impl Change {
    fn encode(self, out: &mut Vec<u8>) {
        let start = out.len();
        out.push(u8::from(self.link));
        out.extend_from_slice(&self.source.to_le_bytes());
        out.extend_from_slice(&self.target.to_le_bytes());
        out.extend_from_slice(&self.relation.to_le_bytes());
        out.extend_from_slice(&self.weight.to_le_bytes());
        let sum = checksum(&out[start..]);
        out.extend_from_slice(&sum.to_le_bytes());
    }

    fn decode(r: &[u8]) -> Option<Self> {
        let u32_at = |i: usize| Some(u32::from_le_bytes(r.get(i..i + 4)?.try_into().ok()?));
        if u32_at(15)? != checksum(&r[..15]) {
            return None;
        }
        Some(Self {
            link: r[0] == 1,
            source: u32_at(1)?,
            target: u32_at(5)?,
            relation: u16::from_le_bytes([r[9], r[10]]),
            weight: f32::from_bits(u32_at(11)?),
        })
    }
}

struct Journal {
    file: Option<File>,
    len: u64,
}

pub struct UserGraph {
    dir: PathBuf,
    pub engine: GraphEngine,
    nodes: DashMap<u32, u32>,
    users: DashMap<u32, u32>,
    next: AtomicU32,
    journal: Mutex<Journal>,
    /// Changes that are not in the journal (induced edges) wait for a snapshot.
    unsaved: AtomicBool,
    fsync: bool,
    /// Where changes are announced, and under which collection name.
    followers: Option<(broadcast::Sender<Event>, String)>,
}

/// Edges in one replication event.
const EVENT_EDGES: usize = 50_000;

impl UserGraph {
    /// Opens the graph stored in `dir`. `numbering` supplies `(user id, node)` for graphs
    /// saved before the numbering was persisted.
    pub fn open(
        dir: &Path,
        config: GraphConfig,
        fsync: bool,
        numbering: impl FnOnce() -> Vec<(u32, u32)>,
    ) -> Result<Self, String> {
        let snapshot = dir.join(SNAPSHOT);
        let has_snapshot = snapshot.exists();
        let engine = if has_snapshot {
            GraphEngine::load_from_csr_file(config, &snapshot)
                .map_err(|e| format!("Cannot load {}: {e}", snapshot.display()))?
        } else {
            GraphEngine::new(config, 0)
        };
        let map_path = dir.join(ID_MAP);
        let pairs: Vec<(u32, u32)> = if map_path.exists() {
            let bytes = std::fs::read(&map_path)
                .map_err(|e| format!("Cannot read {}: {e}", map_path.display()))?;
            serde_json::from_slice(&bytes)
                .map_err(|e| format!("{} is damaged: {e}", map_path.display()))?
        } else if has_snapshot {
            numbering()
        } else {
            Vec::new()
        };
        let graph = Self {
            dir: dir.to_path_buf(),
            engine,
            next: AtomicU32::new(pairs.iter().map(|(_, n)| n + 1).max().unwrap_or(0)),
            users: pairs.iter().map(|&(u, n)| (n, u)).collect(),
            nodes: pairs.into_iter().collect(),
            journal: Mutex::new(Journal { file: None, len: 0 }),
            unsaved: AtomicBool::new(has_snapshot && !map_path.exists()),
            fsync,
            followers: None,
        };
        let journal_path = dir.join(JOURNAL);
        match std::fs::read(&journal_path) {
            Ok(bytes) => {
                let mut valid = 0u64;
                for change in bytes
                    .as_chunks::<RECORD>()
                    .0
                    .iter()
                    .map_while(|record| Change::decode(record))
                {
                    graph.apply(change);
                    valid += RECORD as u64;
                }
                if valid < bytes.len() as u64 {
                    tracing::warn!(
                        "{}: ignored {} bytes of an unfinished write",
                        journal_path.display(),
                        bytes.len() as u64 - valid
                    );
                }
                graph.journal.lock().len = valid;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("Cannot read {}: {e}", journal_path.display())),
        }
        Ok(graph)
    }

    /// Announces every change from now on to the followers of this node.
    pub fn announce_to(mut self, events: broadcast::Sender<Event>, collection: &str) -> Self {
        self.followers = Some((events, collection.to_string()));
        self
    }

    /// Called with the journal locked, so that events come in the order of the changes.
    fn announce(&self, linked: &[(u32, u32, u16, f32)], unlinked: &[(u32, u32, u16, f32)]) {
        let Some((events, collection)) = &self.followers else {
            return;
        };
        if events.receiver_count() == 0 {
            return;
        }
        let send = |linked: &[_], unlinked: &[_]| {
            let _ = events.send(Event::Edges {
                collection: collection.clone(),
                linked: linked.to_vec(),
                unlinked: unlinked.to_vec(),
            });
        };
        for part in linked.chunks(EVENT_EDGES) {
            send(part, &[]);
        }
        for part in unlinked.chunks(EVENT_EDGES) {
            send(&[], part);
        }
    }

    /// All edges: `(source, target, relation, weight)`.
    pub fn edges(&self) -> Vec<(u32, u32, u16, f32)> {
        let nodes: Vec<(u32, u32)> = self.nodes.iter().map(|e| (*e.key(), *e.value())).collect();
        let mut edges = Vec::with_capacity(self.engine.dynamic.total_edges());
        for (source, node) in nodes {
            for e in self.engine.edges_for(node) {
                if let Some(target) = self.user(e.target) {
                    edges.push((source, target, e.relation, e.weight));
                }
            }
        }
        edges
    }

    /// Edges from and to a point.
    pub fn edges_of(&self, user: u32) -> Vec<(u32, u32, u16, f32)> {
        let Some(node) = self.nodes.get(&user).map(|n| *n) else {
            return Vec::new();
        };
        let mut edges = Vec::new();
        for e in self.engine.edges_for(node) {
            if let Some(target) = self.user(e.target) {
                edges.push((user, target, e.relation, e.weight));
            }
        }
        for source in self.engine.dynamic.sources_of(node, |_| true) {
            // An edge to itself is there already.
            let Some(from) = self.user(source).filter(|_| source != node) else {
                continue;
            };
            let to_us = self.engine.edges_for(source);
            let to_us = to_us.into_iter().filter(|e| e.target == node);
            edges.extend(to_us.map(|e| (from, user, e.relation, e.weight)));
        }
        edges
    }

    fn node(&self, user: u32) -> u32 {
        if let Some(n) = self.nodes.get(&user) {
            return *n;
        }
        *self.nodes.entry(user).or_insert_with(|| {
            let n = self.next.fetch_add(1, Ordering::Relaxed);
            self.users.insert(n, user);
            n
        })
    }

    fn user(&self, node: u32) -> Option<u32> {
        self.users.get(&node).map(|u| *u)
    }

    fn apply(&self, c: Change) -> bool {
        if c.link {
            self.engine.insert_edge(
                self.node(c.source),
                self.node(c.target),
                c.relation,
                c.weight,
            );
            return true;
        }
        let (Some(s), Some(t)) = (self.nodes.get(&c.source), self.nodes.get(&c.target)) else {
            return false;
        };
        self.engine.delete_edge(*s, *t, c.relation)
    }

    /// Logs and applies changes in one step, so journal and memory agree on the order.
    fn change(&self, changes: &[Change]) -> Result<bool, String> {
        if !self.engine.config.enabled {
            return Ok(false);
        }
        let mut bytes = Vec::with_capacity(changes.len() * RECORD);
        for c in changes {
            c.encode(&mut bytes);
        }
        let mut journal = self.journal.lock();
        let start = journal.len;
        let file = match &mut journal.file {
            Some(f) => f,
            slot => slot.insert(
                File::options()
                    .create(true)
                    .truncate(false)
                    .write(true)
                    .open(self.dir.join(JOURNAL))
                    .map_err(|e| format!("Cannot open the graph journal: {e}"))?,
            ),
        };
        // Overwrites whatever a failed write left behind.
        file.set_len(start)
            .and_then(|()| file.seek(SeekFrom::Start(start)))
            .and_then(|_| file.write_all(&bytes))
            .and_then(|()| if self.fsync { file.sync_data() } else { Ok(()) })
            .map_err(|e| format!("Graph journal write failed: {e}"))?;
        journal.len += bytes.len() as u64;
        let mut changed = false;
        for &c in changes {
            changed |= self.apply(c);
        }
        let of = |link: bool| -> Vec<_> {
            changes
                .iter()
                .filter(|c| c.link == link)
                .map(|c| (c.source, c.target, c.relation, c.weight))
                .collect()
        };
        self.announce(&of(true), &of(false));
        if journal.len > JOURNAL_LIMIT {
            self.snapshot(&mut journal)?;
        }
        Ok(changed)
    }

    pub fn link(&self, edges: &[(u32, u32, u16, f32)]) -> Result<(), String> {
        let changes: Vec<Change> = edges
            .iter()
            .map(|&(source, target, relation, weight)| Change {
                link: true,
                source,
                target,
                relation,
                weight,
            })
            .collect();
        self.change(&changes).map(|_| ())
    }

    pub fn unlink(&self, source: u32, target: u32, relation: u16) -> Result<bool, String> {
        self.change(&[Change {
            link: false,
            source,
            target,
            relation,
            weight: 0.0,
        }])
    }

    /// Adds edges derived from point metadata.
    pub fn induce(
        &self,
        points: impl IntoIterator<Item = (u32, HashMap<String, String>)>,
        rules: &[MetadataInductionRule],
    ) -> Result<usize, String> {
        const TYPES: [&str; 3] = ["path_hierarchy", "foreign_key", "exact_match"];
        if let Some(rule) = rules.iter().find(|r| !TYPES.contains(&&*r.rule_type)) {
            return Err(format!(
                "Unknown rule_type '{}': expected one of {}",
                rule.rule_type,
                TYPES.join(", ")
            ));
        }
        let mut journal = self.journal.lock();
        let nodes: Vec<_> = points
            .into_iter()
            .map(|(user, meta)| (self.node(user), meta))
            .collect();
        let added = self.engine.induce_from_metadata(&nodes, rules);
        if added > 0 {
            self.unsaved.store(true, Ordering::Release);
            self.snapshot(&mut journal)?;
            if self
                .followers
                .as_ref()
                .is_some_and(|f| f.0.receiver_count() > 0)
            {
                self.announce(&self.edges(), &[]);
            }
        }
        Ok(added)
    }

    /// Whether user-defined edges exist (and answer graph queries instead of the index).
    pub fn is_active(&self) -> bool {
        self.engine.config.enabled && self.engine.dynamic.total_edges() > 0
    }

    pub fn neighbors(&self, user: u32, limit: usize) -> Vec<u32> {
        let Some(node) = self.nodes.get(&user).map(|n| *n) else {
            return Vec::new();
        };
        self.engine
            .edges_for(node)
            .into_iter()
            .filter_map(|e| self.user(e.target))
            .take(limit)
            .collect()
    }

    /// Points that own, contain or supersede `user`.
    pub fn parents(&self, user: u32, limit: usize) -> Vec<u32> {
        let Some(node) = self.nodes.get(&user).map(|n| *n) else {
            return Vec::new();
        };
        self.engine
            .dynamic
            .sources_of(node, |r| {
                r == EdgeRelation::Owns.as_u16() || EdgeRelation::from_u16(r).is_hierarchical()
            })
            .into_iter()
            .filter_map(|n| self.user(n))
            .take(limit)
            .collect()
    }

    pub fn traverse(&self, start: u32, max_depth: usize, max_nodes: usize) -> Vec<u32> {
        let Some(node) = self.nodes.get(&start).map(|n| *n) else {
            return Vec::new();
        };
        self.engine
            .get_reachability_mask(&[node], max_depth, None)
            .iter()
            .filter_map(|n| self.user(n))
            .take(max_nodes)
            .collect()
    }

    /// Points that outgoing edges connect to `start` within `depth` steps, without `start`,
    /// closest first.
    pub fn reachable(&self, start: &[u32], depth: usize, limit: usize) -> Vec<u32> {
        let mut seen: std::collections::HashSet<u32> = start.iter().copied().collect();
        let mut found = Vec::new();
        let mut level = start.to_vec();
        for _ in 0..depth {
            let mut next = Vec::new();
            for user in level {
                for id in self.neighbors(user, self.engine.config.max_fanout_per_node) {
                    if seen.insert(id) {
                        next.push(id);
                    }
                }
            }
            found.extend_from_slice(&next);
            if next.is_empty() || found.len() >= limit {
                break;
            }
            level = next;
        }
        found.truncate(limit);
        found
    }

    /// `(nodes, edges, bytes)`.
    pub fn stats(&self) -> (usize, usize, usize) {
        if !self.engine.config.enabled {
            return (0, 0, 0);
        }
        (
            self.nodes.len(),
            self.engine.dynamic.total_edges(),
            self.engine.memory_usage_bytes(),
        )
    }

    /// Saves a snapshot if anything changed since the last one.
    pub fn save(&self) -> Result<(), String> {
        let mut journal = self.journal.lock();
        if journal.len == 0 && !self.unsaved.load(Ordering::Acquire) {
            return Ok(());
        }
        self.snapshot(&mut journal)
    }

    /// Copies the files in one state.
    pub fn copy_to(&self, dir: &Path) -> Result<(), String> {
        let _journal = self.journal.lock();
        for name in [ID_MAP, SNAPSHOT, JOURNAL] {
            let from = self.dir.join(name);
            if from.exists() {
                crate::storage_util::copy_tree(&from, &dir.join(name))
                    .map_err(|e| format!("Cannot copy {}: {e}", from.display()))?;
            }
        }
        Ok(())
    }

    /// The numbering goes first: a snapshot must never use a node the map does not know.
    fn snapshot(&self, journal: &mut Journal) -> Result<(), String> {
        let pairs: Vec<(u32, u32)> = self.nodes.iter().map(|e| (*e.key(), *e.value())).collect();
        let bytes = serde_json::to_vec(&pairs).map_err(|e| e.to_string())?;
        write_atomic(&self.dir.join(ID_MAP), &bytes)
            .map_err(|e| format!("Cannot save the graph id map: {e}"))?;
        self.engine
            .save_to_csr_file(self.dir.join(SNAPSHOT))
            .map_err(|e| format!("Cannot save the graph: {e}"))?;
        self.unsaved.store(false, Ordering::Release);
        journal.file = None;
        journal.len = 0;
        match std::fs::remove_file(self.dir.join(JOURNAL)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                Err(format!("Cannot trim the graph journal: {e}"))
            }
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open(dir: &Path) -> UserGraph {
        UserGraph::open(dir, GraphConfig::from_env(), false, Vec::new).unwrap()
    }

    #[test]
    fn changes_survive_a_crash_with_and_without_a_snapshot() {
        let dir = tempfile::tempdir().unwrap();
        let g = open(dir.path());
        g.link(&[(1_000_000_000, 7, 1, 0.5), (7, 8, 1, 1.0)])
            .unwrap();
        assert!(g.unlink(7, 8, 1).unwrap());
        assert!(!g.unlink(7, 99, 1).unwrap());
        drop(g); // no save: like a kill

        let g = open(dir.path());
        assert_eq!(g.neighbors(1_000_000_000, 10), vec![7]);
        assert!(g.neighbors(7, 10).is_empty());
        g.save().unwrap();
        g.link(&[(8, 1_000_000_000, 2, 1.0)]).unwrap();
        drop(g);

        // A torn record at the end is ignored and overwritten.
        let path = dir.path().join(JOURNAL);
        let mut bytes = std::fs::read(&path).unwrap();
        bytes.extend_from_slice(&[1, 2, 3]);
        std::fs::write(&path, bytes).unwrap();
        let g = open(dir.path());
        g.link(&[(8, 7, 2, 1.0)]).unwrap();
        drop(g);
        let g = open(dir.path());
        assert_eq!(g.neighbors(8, 10), vec![1_000_000_000, 7]);
        assert_eq!(g.neighbors(1_000_000_000, 10), vec![7]);
    }
}
