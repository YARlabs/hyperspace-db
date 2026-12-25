//! Kills a process that is writing with `SIGKILL`, reopens its data and checks that every
//! acknowledged operation survived: for each WAL mode, engine and shard count, with
//! checkpoints, chunk sealing, rebuilds and compactions running all the time.

use hyperspace_core::{Collection, Durability, SearchParams};
use hyperspace_proto::hyperspace::{CollectionSchema, VectorComponent};
use hyperspace_server::manager::CollectionManager;
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

const DIM: usize = 16;
const IDS: u32 = 1_500;
const DATA_ENV: &str = "HS_CRASH_TEST_DATA";
const SEED_ENV: &str = "HS_CRASH_TEST_SEED";

struct Rng(u64);

impl Rng {
    fn next(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) % n
    }
}

/// Vector `version` of a point; exact in f32.
fn vector(id: u32, version: u64) -> Vec<f64> {
    let mut rng = Rng(u64::from(id) * 7_919 + version * 104_729 + 1);
    rng.next(2);
    (0..DIM)
        .map(|_| (rng.next(20_000) as f64 - 10_000.0) / 1_024.0)
        .collect()
}

#[derive(Clone, Debug, PartialEq)]
enum Op {
    /// `count` consecutive ids starting at `id`.
    Insert {
        id: u32,
        count: u32,
        version: u64,
    },
    Delete {
        id: u32,
    },
    Patch {
        id: u32,
        value: u64,
    },
    Payload {
        id: u32,
        value: u64,
    },
    Snapshot,
    Rebuild,
    Compact,
}

impl Op {
    fn random(rng: &mut Rng, step: u64) -> Self {
        let id = rng.next(u64::from(IDS)) as u32;
        match rng.next(1_000) {
            0..=1 => Op::Rebuild,
            2 => Op::Compact,
            3..=6 => Op::Snapshot,
            7..=250 => Op::Delete { id },
            251..=450 => Op::Patch { id, value: step },
            451..=550 => Op::Payload { id, value: step },
            551..=600 => Op::Insert {
                id,
                count: 100,
                version: step,
            },
            _ => Op::Insert {
                id,
                count: 1,
                version: step,
            },
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Point {
    version: u64,
    patch: Option<u64>,
    payload: Option<u64>,
}

type Model = HashMap<u32, Point>;

fn apply_to_model(model: &mut Model, op: &Op) {
    match *op {
        Op::Insert { id, count, version } => {
            for id in id..id + count {
                let payload = model.get(&id).and_then(|p| p.payload);
                model.insert(
                    id,
                    Point {
                        version,
                        patch: None,
                        payload,
                    },
                );
            }
        }
        Op::Delete { id } => {
            model.remove(&id);
        }
        Op::Patch { id, value } => {
            if let Some(p) = model.get_mut(&id) {
                p.patch = Some(value);
            }
        }
        Op::Payload { id, value } => {
            if let Some(p) = model.get_mut(&id) {
                p.payload = Some(value);
            }
        }
        Op::Snapshot | Op::Rebuild | Op::Compact => {}
    }
}

async fn run_op(col: &Arc<dyn Collection>, model: &Model, op: &Op, clock: u64) {
    let meta = |v: u64| HashMap::from([("version".to_string(), v.to_string())]);
    match *op {
        Op::Insert {
            id,
            count: 1,
            version,
        } => col
            .insert(
                &vector(id, version),
                id,
                meta(version),
                clock,
                Durability::Default,
            )
            .await
            .unwrap(),
        Op::Insert { id, count, version } => col
            .insert_batch(
                (id..id + count)
                    .map(|i| (vector(i, version), i, meta(version)))
                    .collect(),
                clock,
                Durability::Default,
            )
            .await
            .unwrap(),
        Op::Delete { id } => col.delete(id).await.unwrap(),
        Op::Patch { id, value } => {
            let patch = HashMap::from([("patch".to_string(), value.to_string())]);
            let res = col.update_payload(id, patch).await;
            assert_eq!(res.is_ok(), model.contains_key(&id), "patch {id}: {res:?}");
        }
        Op::Payload { id, value } => {
            if model.contains_key(&id) {
                col.insert_payload(id, value.to_le_bytes().to_vec())
                    .await
                    .unwrap();
            }
        }
        Op::Snapshot => col.create_snapshot().await.unwrap(),
        Op::Rebuild => col.optimize().await.unwrap(),
        Op::Compact => {
            col.compact_semantic_chunks(4).await.unwrap();
        }
    }
}

fn open_manager(data: &Path) -> CollectionManager {
    let (replication, _) = tokio::sync::broadcast::channel(16);
    let (events, _) = tokio::sync::broadcast::channel(16);
    CollectionManager::new(data.to_path_buf(), replication, events)
}

/// Body of the process that gets killed; a no-op in a normal test run.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn child_writer() {
    let Ok(data) = std::env::var(DATA_ENV) else {
        return;
    };
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .init();
    let data = PathBuf::from(data);
    let seed: u64 = std::env::var(SEED_ENV).unwrap().parse().unwrap();
    let manager = open_manager(&data.join("db"));
    let round_file = data.join("rounds");
    let round: u64 = std::fs::read_to_string(&round_file).map_or(0, |s| s.len() as u64);
    if round == 0 {
        let schema = CollectionSchema {
            components: vec![VectorComponent {
                name: "default".into(),
                metric: "l2".into(),
                full_dimension: DIM as u32,
                weight: 1.0,
            }],
            cascade_pipeline: vec![],
            encrypted: Some(false),
        };
        manager.create_collection("u", "c", schema).await.unwrap();
    }
    std::fs::write(&round_file, "x".repeat(round as usize + 1)).unwrap();
    let col = manager.get("u", "c").await.unwrap();

    let mut acked = std::fs::File::options()
        .create(true)
        .append(true)
        .open(data.join("acked"))
        .unwrap();
    let mut model = read_model(&data, seed);
    let done = model.1;
    let mut step = done;
    loop {
        let op = op_at(seed, step);
        // The marker names the operation that may or may not have been applied.
        run_op(&col, &model.0, &op, step + 1).await;
        apply_to_model(&mut model.0, &op);
        acked.write_all(b".").unwrap();
        step += 1;
    }
}

fn op_at(seed: u64, step: u64) -> Op {
    let mut rng = Rng(seed * 1_000_003 + step * 65_537 + 1);
    rng.next(2);
    rng.next(2);
    // The start is all inserts, so there is something to work with.
    if step < 15 {
        return Op::Insert {
            id: step as u32 * 100,
            count: 100,
            version: step,
        };
    }
    Op::random(&mut rng, step)
}

/// Model after every acknowledged operation, and how many there are.
fn read_model(data: &Path, seed: u64) -> (Model, u64) {
    let done = std::fs::metadata(data.join("acked")).map_or(0, |m| m.len());
    let mut model = Model::new();
    for step in 0..done {
        apply_to_model(&mut model, &op_at(seed, step));
    }
    (model, done)
}

async fn stored(col: &Arc<dyn Collection>, id: u32) -> Option<Point> {
    let (_, coords, meta) = col.get_points(&[id]).into_iter().next()?;
    let version: u64 = meta["version"].parse().unwrap();
    assert_eq!(coords, vector(id, version), "vector of point {id}");
    let payload = col.fetch_payloads(&[id]).await.remove(0);
    Some(Point {
        version,
        patch: meta.get("patch").map(|v| v.parse().unwrap()),
        payload: payload.map(|b| u64::from_le_bytes(b.try_into().unwrap())),
    })
}

async fn verify(data: &Path, seed: u64, label: &str) {
    let (before, done) = read_model(data, seed);
    // The operation in flight when the process died may be there, partly for a batch.
    let mut after = before.clone();
    apply_to_model(&mut after, &op_at(seed, done));

    let manager = open_manager(&data.join("db"));
    let col = manager.get("u", "c").await.expect("collection opens");
    let mut live = Vec::new();
    for id in 0..IDS + 100 {
        let got = stored(&col, id).await;
        assert!(
            got.as_ref() == before.get(&id) || got.as_ref() == after.get(&id),
            "{label}: point {id} after {done} operations: got {got:?}, want {:?}; in flight: {:?}",
            before.get(&id),
            op_at(seed, done),
        );
        live.extend(got.map(|p| (id, p)));
    }
    assert_eq!(col.count(), live.len(), "{label}: count");
    let mut ids = col.point_ids();
    ids.sort_unstable();
    assert_eq!(ids, live.iter().map(|l| l.0).collect::<Vec<_>>(), "{label}");

    // Restored points are searchable, and only they.
    let params = SearchParams {
        top_k: 3,
        ef_search: 200,
        ..Default::default()
    };
    let mut found = 0;
    let sample: Vec<_> = live.iter().step_by(5).collect();
    for (id, point) in &sample {
        let hits = col
            .search(&vector(*id, point.version), &HashMap::new(), &[], &params)
            .await
            .unwrap();
        assert!(hits.iter().all(|h| live.iter().any(|l| l.0 == h.0)));
        found += usize::from(hits.first().is_some_and(|h| h.0 == *id));
    }
    assert!(
        found * 100 >= sample.len() * 98,
        "{label}: found {found} of {}",
        sample.len()
    );
}

fn has_chunk(dir: &Path) -> bool {
    std::fs::read_dir(dir).unwrap().flatten().any(|e| {
        e.path().join("chunk.manifest").exists() || (e.path().is_dir() && has_chunk(&e.path()))
    })
}

async fn crash_rounds(label: &str, seed: u64, env: &[(&str, &str)]) {
    // HS_CRASH_TEST_EXTRA_SEED varies the operations for long soak runs.
    let extra = std::env::var("HS_CRASH_TEST_EXTRA_SEED").map_or(0, |s| s.parse().unwrap());
    let seed = seed + extra * 100;
    let dir = tempfile::tempdir().unwrap();
    // A slow machine gets more and longer rounds until enough has happened.
    let covered = |dir: &Path| read_model(dir, seed).1 > 100 && has_chunk(&dir.join("db"));
    for round in 0..10u64 {
        if round >= 4 && covered(dir.path()) {
            break;
        }
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "child_writer", "--nocapture"])
            .env(DATA_ENV, dir.path())
            .env(SEED_ENV, seed.to_string())
            .env("HYPERSPACE_SNAPSHOT_INTERVAL_SEC", "1")
            .env("HS_SEAL_MIN_VECTORS", "200")
            .env("HS_MAX_RAM_GB", "0")
            .envs(env.iter().copied())
            .stdout(Stdio::null())
            .stderr(std::fs::File::create(dir.path().join("stderr")).unwrap())
            .spawn()
            .unwrap();
        // Counted from the moment the writer has opened the collection: that may take long
        // on a busy machine.
        let opened = || std::fs::metadata(dir.path().join("rounds")).is_ok_and(|m| m.len() > round);
        for _ in 0..1200 {
            if opened() || child.try_wait().unwrap().is_some() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        tokio::time::sleep(Duration::from_millis(
            700 + 700 * (round % 4) + seed * 37 % 500,
        ))
        .await;
        // Late rounds last until enough has happened.
        for _ in 0..600 {
            if round < 6 || covered(dir.path()) || child.try_wait().unwrap().is_some() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        let died = child.try_wait().unwrap();
        child.kill().unwrap();
        child.wait().unwrap();
        assert!(
            died.is_none(),
            "{label}: writer failed: {}",
            std::fs::read_to_string(dir.path().join("stderr")).unwrap()
        );
        verify(dir.path(), seed, &format!("{label}, round {round}")).await;
    }
    let done = read_model(dir.path(), seed).1;
    println!("{label}: {done} operations");
    assert!(
        covered(dir.path()),
        "{label}: {done} operations, or nothing was sealed; last writer:\n{}",
        std::fs::read_to_string(dir.path().join("stderr")).unwrap()
    );
}

macro_rules! crash_tests {
    ($($name:ident: $seed:literal, $sync:literal, $engine:literal, $shards:literal, $quant:literal;)*) => {$(
        #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
        async fn $name() {
            crash_rounds(stringify!($name), $seed, &[
                ("HYPERSPACE_WAL_SYNC_MODE", $sync),
                ("HS_V4_ENGINE", $engine),
                ("HS_SHARDS", $shards),
                ("HS_QUANTIZATION_LEVEL", $quant),
            ])
            .await;
        }
    )*};
}

crash_tests! {
    async_one_shard: 1, "async", "1", "1", "medium";
    async_four_shards: 2, "async", "1", "4", "medium";
    batch_one_shard: 3, "batch", "1", "1", "none";
    batch_four_shards: 4, "batch", "1", "4", "rabitq4";
    strict_one_shard: 5, "strict", "1", "1", "medium";
    strict_four_shards: 6, "strict", "1", "4", "none";
    async_classic_engine: 7, "async", "0", "1", "medium";
    strict_classic_engine: 8, "strict", "0", "1", "turbo";
}
