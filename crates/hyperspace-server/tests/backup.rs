//! Backups of a running server and their restoration.

mod common;

use common::{batch, contents, create, with_key, Server, KEY};
use hyperspace_proto::hyperspace::DeleteRequest;
use serde_json::{json, Value};
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

async fn neighbors(server: &Server, collection: &str, id: u32) -> Vec<u64> {
    let path = format!("/api/collections/{collection}/graph/neighbors?id={id}");
    let body = server.http("GET", &path, KEY, json!({})).await.1;
    let list: Vec<Value> = serde_json::from_str(&body).unwrap_or_default();
    list.iter().filter_map(|n| n["id"].as_u64()).collect()
}

async fn back_up(server: &Server) -> String {
    let path = "/api/admin/backups?wait=true";
    let (status, body) = server.http("POST", path, KEY, json!({})).await;
    assert_eq!(status, 200, "{body}");
    let info: Value = serde_json::from_str(&body).unwrap();
    info["name"].as_str().unwrap().to_string()
}

async fn run(env: &[(&str, &str)], chunked: bool) {
    let dir = tempfile::tempdir().unwrap();
    let mut env = env.to_vec();
    env.push(("HYPERSPACE_API_KEY", KEY));
    let server = Server::start(dir.path(), &env, &[]);
    let mut c = server.client().await;
    c.create_collection(with_key(KEY, create("docs")))
        .await
        .unwrap();
    c.create_collection(with_key(KEY, create("busy")))
        .await
        .unwrap();
    c.batch_insert(with_key(KEY, batch("docs", 0..900, "a")))
        .await
        .unwrap();
    let edge = json!({"source_id": 1, "target_id": 7, "relation": "references", "weight": 1.0});
    let link = "/api/collections/docs/graph/link";
    assert_eq!(server.http("POST", link, KEY, edge).await.0, 200);
    let links = "/api/collections/docs/graph/links?id=7";
    let (_, listed) = server.http("GET", links, KEY, json!({})).await;
    let listed: Value = serde_json::from_str(&listed).unwrap();
    assert_eq!(listed["edges"][0]["source_id"], 1);
    assert_eq!(listed["edges"][0]["relation"], "REFERENCES");
    let (_, issued) = server.issue_key("alice", "readwrite").await;

    // Somebody writes all the time.
    let stop = Arc::new(AtomicBool::new(false));
    let writer = {
        let (stop, mut c) = (Arc::clone(&stop), server.client().await);
        tokio::spawn(async move {
            let mut n = 0;
            while !stop.load(Ordering::Relaxed) {
                c.batch_insert(with_key(KEY, batch("busy", n..n + 20, "w")))
                    .await
                    .unwrap();
                n += 20;
                // An unoptimized indexer has to keep up.
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            n as usize
        })
    };
    tokio::time::sleep(Duration::from_millis(300)).await;
    let has_chunk = |dir: &Path| {
        let shard = dir.join("default_admin_docs/shard_0");
        let mut entries = std::fs::read_dir(shard).unwrap().flatten();
        entries.any(|e| e.path().is_dir() && e.file_name().to_string_lossy().starts_with("chunk_"))
    };
    let data_dir = dir.path().join("data");
    for _ in 0..200 {
        if !chunked || has_chunk(&data_dir) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let before = contents(&server, "busy").await.unwrap().len();
    let name = back_up(&server).await;
    stop.store(true, Ordering::Relaxed);
    let after = writer.await.unwrap();
    let copy = data_dir.join(".backups").join(&name);
    assert_eq!(has_chunk(&copy), chunked);
    let encrypted = env.iter().any(|e| e.0 == "HS_BACKUP_KEY");
    assert_eq!(copy.join("files.enc").exists(), encrypted);
    assert_eq!(copy.join("security.db").exists(), !encrypted);
    assert!(!data_dir.join(".backup-staging").exists());
    let saved = contents(&server, "docs").await.unwrap();
    assert_eq!(saved.len(), 900);

    // Damage done after the backup.
    for id in 0..50 {
        let collection = "docs".to_string();
        c.delete(with_key(KEY, DeleteRequest { id, collection }))
            .await
            .unwrap();
    }

    // One collection comes back beside the damaged one.
    let path = format!("/api/admin/backups/{name}/restore");
    let request = json!({"collection": "default_admin_docs", "new_name": "docs_restored"});
    let (status, body) = server.http("POST", &path, KEY, request.clone()).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(contents(&server, "docs_restored").await.unwrap(), saved);
    assert_eq!(neighbors(&server, "docs_restored", 1).await, [7]);
    assert_eq!(contents(&server, "docs").await.unwrap().len(), 850);
    let taken = server.http("POST", &path, KEY, request).await;
    assert_eq!(taken.0, 400, "{}", taken.1);
    // The owner may be left out, and a wrong name gets the list.
    let request = json!({"collection": "docs", "new_name": "docs_again"});
    let (status, body) = server.http("POST", &path, KEY, request).await;
    assert_eq!(status, 200, "{body}");
    let request = json!({"collection": "dosc"});
    let (status, body) = server.http("POST", &path, KEY, request).await;
    assert!(
        status == 400 && body.contains("default_admin_docs"),
        "{body}"
    );

    // Only administrators, only names of backups.
    let list = "/api/admin/backups";
    assert_eq!(server.http("GET", list, &issued, json!({})).await.0, 403);
    let outside = "/api/admin/backups/..%2F..%2Fdata";
    assert_eq!(server.http("DELETE", outside, KEY, json!({})).await.0, 404);

    // Everything, with the server stopped.
    let data = |command: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_hyperspace-server"))
            .current_dir(dir.path())
            .env("HS_DATA_DIR", dir.path().join("data"))
            .env_remove("HS_BACKUP_DIR")
            .env_remove("HS_BACKUP_KEY")
            .envs(env.iter().copied().filter(|e| e.0 == "HS_BACKUP_KEY"))
            .arg("data")
            .args(command)
            .output()
            .unwrap();
        let text = [output.stdout, output.stderr].concat();
        let text = String::from_utf8_lossy(&text).into_owned();
        (output.status.success(), text)
    };
    let running = data(&["restore", &name]);
    assert!(
        !running.0 && running.1.contains("Stop the server"),
        "{}",
        running.1
    );
    drop(server);
    assert!(data(&["backups"]).1.contains(&name));
    let restored = data(&["restore", &name]);
    assert!(restored.0, "{}", restored.1);
    let server = Server::start(dir.path(), &env, &[]);
    assert_eq!(contents(&server, "docs").await.unwrap(), saved);
    assert_eq!(neighbors(&server, "docs", 1).await, [7]);
    assert!(contents(&server, "docs_restored").await.is_none());
    // A state from while the backup ran, without gaps: ids were written in order.
    let busy = contents(&server, "busy").await.unwrap();
    assert!((before.min(1000)..=after.min(1000)).contains(&busy.len()));
    // Issued keys are part of it.
    let mine = server.http("GET", "/api/collections", &issued, json!({}));
    assert_eq!(mine.await.0, 200);

    let path = format!("/api/admin/backups/{name}");
    assert_eq!(server.http("DELETE", &path, KEY, json!({})).await.0, 204);
    let listed = server.http("GET", list, KEY, json!({})).await.1;
    assert!(!listed.contains(&name), "{listed}");
}

#[tokio::test(flavor = "multi_thread")]
async fn sharded_collections_come_back() {
    run(&[("HS_SHARDS", "4")], false).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn encrypted_backups_come_back() {
    let key = "0f".repeat(32);
    run(&[("HS_SHARDS", "2"), ("HS_BACKUP_KEY", &key)], false).await;
}

/// With a tiny memtable budget the points are spread over immutable chunks.
#[tokio::test(flavor = "multi_thread")]
async fn chunked_collections_come_back() {
    run(
        &[
            ("HS_SHARDS", "1"),
            ("HYPERSPACE_SNAPSHOT_INTERVAL_SEC", "1"),
            ("HS_MAX_RAM_GB", "0"),
            ("HS_SEAL_MIN_VECTORS", "100"),
        ],
        true,
    )
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn scheduled_backups_replace_old_ones() {
    let dir = tempfile::tempdir().unwrap();
    let env = [
        ("HYPERSPACE_API_KEY", KEY),
        ("HS_BACKUP_INTERVAL_HOURS", "0.0003"),
        ("HS_BACKUP_KEEP", "2"),
    ];
    let server = Server::start(dir.path(), &env, &[]);
    let mut first = None;
    for _ in 0..100 {
        let body = server.http("GET", "/api/admin/backups", KEY, json!({}));
        let body: Value = serde_json::from_str(&body.await.1).unwrap();
        assert_eq!(body["last_error"], Value::Null, "{body}");
        let list = body["backups"].as_array().unwrap().clone();
        let names: Vec<String> = list
            .iter()
            .map(|b| b["name"].as_str().unwrap().to_string())
            .collect();
        first = first.or_else(|| names.last().cloned());
        if names.len() == 2 && !names.contains(first.as_ref().unwrap()) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    panic!("the first backup was not replaced");
}
