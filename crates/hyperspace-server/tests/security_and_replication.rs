//! Black-box checks of the server binary: who may call what, key rotation, and a follower
//! that stays a copy of its leader.

mod common;

use common::{batch, contents, create, with_key, Server, KEY};
use hyperspace_proto::hyperspace::{
    CountRequest, DeleteCollectionRequest, DeleteRequest, Empty, GetPointsRequest,
    ReplicationRequest, UpdatePayloadRequest,
};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tonic::Code;

#[tokio::test(flavor = "multi_thread")]
async fn roles_tenants_and_rotation() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::start(dir.path(), &[("HYPERSPACE_API_KEY", KEY)], &[]);

    // Nothing but health answers without a valid key.
    for (method, path) in [
        ("GET", "/api/collections"),
        ("GET", "/v1/extensions/schema"),
        ("POST", "/v1/extensions/reload"),
        ("POST", "/v1/extensions/upload"),
        ("POST", "/v1/hub/install"),
        ("GET", "/metrics"),
        ("POST", "/api/admin/keys"),
    ] {
        for key in ["", "wrong"] {
            assert_eq!(
                server.http(method, path, key, json!({})).await.0,
                401,
                "{path}"
            );
        }
    }
    assert_eq!(server.http("GET", "/health", "", json!({})).await.0, 200);

    let (_, writer) = server.issue_key("alice", "readwrite").await;
    let (reader_id, reader) = server.issue_key("alice", "readonly").await;
    let (_, other) = server.issue_key("bob", "readwrite").await;

    // Plugins are native code: administrators only, and only signed.
    let upload = (
        "POST",
        "/v1/extensions/upload",
        json!({"package_base64": "AAAA"}),
    );
    assert_eq!(
        server
            .http(upload.0, upload.1, &writer, upload.2.clone())
            .await
            .0,
        403
    );
    assert_eq!(server.http(upload.0, upload.1, KEY, upload.2).await.0, 400);

    let mut c = server.client().await;
    c.create_collection(with_key(&writer, create("docs")))
        .await
        .unwrap();
    c.batch_insert(with_key(&writer, batch("docs", 0..10, "a")))
        .await
        .unwrap();
    let code = |r: Result<(), tonic::Status>| r.err().map(|s| s.code());
    let insert = |key: &str| with_key(key, batch("docs", 10..11, "a"));
    assert_eq!(
        code(c.batch_insert(insert(&reader)).await.map(drop)),
        Some(Code::PermissionDenied)
    );
    assert_eq!(
        code(c.batch_insert(insert("")).await.map(drop)),
        Some(Code::Unauthenticated)
    );
    for key in [&writer, &reader] {
        assert_eq!(
            code(c.trigger_snapshot(with_key(key, Empty {})).await.map(drop)),
            Some(Code::PermissionDenied)
        );
        let request = ReplicationRequest {
            last_logical_clock: 0,
        };
        assert_eq!(
            code(c.replicate(with_key(key, request)).await.map(drop)),
            Some(Code::PermissionDenied)
        );
    }
    let count = |collection: &str| CountRequest {
        collection: collection.into(),
        ..Default::default()
    };
    assert_eq!(
        c.count(with_key(&reader, count("docs")))
            .await
            .unwrap()
            .into_inner()
            .count,
        10
    );

    // Another tenant cannot reach the data, not even through path tricks.
    c.create_collection(with_key(&other, create("own")))
        .await
        .unwrap();
    for name in [
        "docs",
        "alice/docs",
        "own/../alice_docs",
        "bob/own/../alice_docs",
    ] {
        assert!(
            c.count(with_key(&other, count(name))).await.is_err(),
            "{name}"
        );
        let points = GetPointsRequest {
            collection: name.into(),
            ids: vec![1],
        };
        let points = c.get_points(with_key(&other, points)).await;
        assert!(
            points.map_or(true, |p| p.into_inner().points.is_empty()),
            "{name}"
        );
    }

    // Revoked keys stop working at once.
    let path = format!("/api/admin/keys/{reader_id}");
    assert_eq!(server.http("DELETE", &path, KEY, json!({})).await.0, 204);
    assert_eq!(
        server
            .http("GET", "/api/collections", &reader, json!({}))
            .await
            .0,
        401
    );

    // A new key in the environment replaces the old one; issued keys stay.
    drop(server);
    let server = Server::start(dir.path(), &[("HYPERSPACE_API_KEY", "rotated")], &[]);
    assert_eq!(
        server
            .http("GET", "/api/collections", KEY, json!({}))
            .await
            .0,
        401
    );
    assert_eq!(
        server
            .http("GET", "/api/collections", "rotated", json!({}))
            .await
            .0,
        200
    );
    assert_eq!(
        server
            .http("GET", "/api/collections", &writer, json!({}))
            .await
            .0,
        200
    );
}

async fn wait_equal(leader: &Server, follower: &Server, collection: &str) {
    let start = Instant::now();
    loop {
        let (a, b) = (
            contents(leader, collection).await,
            contents(follower, collection).await,
        );
        if a == b {
            return;
        }
        assert!(
            start.elapsed().as_secs() < 40,
            "'{collection}' differs: leader {:?} points, follower {:?}",
            a.map(|v| v.len()),
            b.map(|v| v.len())
        );
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

async fn link(server: &Server, method: &str, source: u32, target: u32) {
    let edge = json!({"source_id": source, "target_id": target, "relation": "references",
        "weight": 0.5});
    let path = "/api/collections/old/graph/link";
    assert_eq!(server.http(method, path, KEY, edge).await.0, 200);
}

/// Waits until `id` has exactly these outgoing edges on `server`.
async fn wait_edges(server: &Server, id: u32, want: &[u32]) {
    let path = format!("/api/collections/old/graph/neighbors?id={id}");
    let mut last = String::new();
    for _ in 0..200 {
        last = server.http("GET", &path, KEY, json!({})).await.1;
        let list: Value = serde_json::from_str(&last).unwrap_or_default();
        let list = list.as_array().cloned().unwrap_or_default();
        let mut ids: Vec<u64> = list.iter().filter_map(|n| n["id"].as_u64()).collect();
        ids.sort_unstable();
        if ids == want.iter().map(|w| u64::from(*w)).collect::<Vec<_>>() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("edges of {id}: {last}, want {want:?}");
}

async fn replication(shards: &str) {
    let dir = tempfile::tempdir().unwrap();
    let env = [
        ("HYPERSPACE_API_KEY", KEY),
        ("HS_SHARDS", shards),
        ("HS_REPLICATION_ALLOWED", "true"),
    ];
    let (leader_dir, follower_dir) = (dir.path().join("leader"), dir.path().join("follower"));
    let leader = Server::start(&leader_dir, &env, &[]);
    let mut c = leader.client().await;

    // Written before the follower exists.
    c.create_collection(with_key(KEY, create("old")))
        .await
        .unwrap();
    c.create_collection(with_key(KEY, create("doomed")))
        .await
        .unwrap();
    c.batch_insert(with_key(KEY, batch("old", 0..700, "a")))
        .await
        .unwrap();
    c.batch_insert(with_key(KEY, batch("doomed", 0..5, "a")))
        .await
        .unwrap();

    link(&leader, "POST", 1, 2).await;
    link(&leader, "POST", 1, 3).await;

    let address = format!("http://127.0.0.1:{}", leader.grpc);
    let args = ["--role", "follower", "--leader", &address];
    let follower = Server::start(&follower_dir, &env, &args);
    wait_equal(&leader, &follower, "old").await;
    wait_equal(&leader, &follower, "doomed").await;

    wait_edges(&follower, 1, &[2, 3]).await;

    // Both sides say how far the copy is.
    let status = |body: String| serde_json::from_str::<Value>(&body).unwrap();
    let mut own = Value::Null;
    for _ in 0..100 {
        let body = follower.http("GET", "/api/cluster/status", KEY, json!({}));
        own = status(body.await.1)["replication"].clone();
        if own["seconds_behind"] == 0 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert_eq!(own["state"], "following", "{own}");
    assert_eq!(own["changes_behind"], 0, "{own}");
    let body = leader.http("GET", "/api/cluster/status", KEY, json!({}));
    let seen = status(body.await.1);
    assert_eq!(seen["replication"], Value::Null);
    assert_eq!(seen["followers"][0]["state"], "following", "{seen}");
    let metrics = follower.http("GET", "/metrics", KEY, json!({})).await.1;
    assert!(
        metrics.contains("hyperspace_replication_lag_seconds 0"),
        "{metrics}"
    );

    // Live changes.
    link(&leader, "POST", 4, 5).await;
    link(&leader, "DELETE", 1, 3).await;
    wait_edges(&follower, 4, &[5]).await;
    wait_edges(&follower, 1, &[2]).await;
    let delete = |id| DeleteRequest {
        id,
        collection: "old".into(),
    };
    c.create_collection(with_key(KEY, create("new")))
        .await
        .unwrap();
    c.batch_insert(with_key(KEY, batch("new", 0..300, "a")))
        .await
        .unwrap();
    c.delete(with_key(KEY, delete(5))).await.unwrap();
    let patch = UpdatePayloadRequest {
        id: 6,
        collection: "old".into(),
        metadata: HashMap::from([("tag".to_string(), "patched".to_string())]),
        ..Default::default()
    };
    c.update_payload(with_key(KEY, patch)).await.unwrap();
    wait_equal(&leader, &follower, "new").await;
    wait_equal(&leader, &follower, "old").await;

    // A follower takes no writes of its own.
    let mut f = follower.client().await;
    let refused = f.delete(with_key(KEY, delete(7))).await.unwrap_err();
    assert_eq!(refused.code(), Code::PermissionDenied);
    let path = "/api/collections/old/points/7";
    assert_eq!(follower.http("DELETE", path, KEY, json!({})).await.0, 403);

    // Changes made while the follower is down.
    drop(follower);
    link(&leader, "DELETE", 1, 2).await;
    link(&leader, "POST", 1, 9).await;
    c.batch_insert(with_key(KEY, batch("old", 600..900, "b")))
        .await
        .unwrap();
    c.delete(with_key(KEY, delete(8))).await.unwrap();
    let request = DeleteCollectionRequest {
        name: "doomed".into(),
    };
    c.delete_collection(with_key(KEY, request)).await.unwrap();
    let follower = Server::start(&follower_dir, &env, &args);
    wait_equal(&leader, &follower, "old").await;
    wait_equal(&leader, &follower, "doomed").await;
    wait_edges(&follower, 1, &[9]).await;

    // A leader restart (new epoch).
    let (grpc, http) = (leader.grpc, leader.http);
    drop(leader);
    let leader = Server::start_on(&leader_dir, &env, &[], grpc, http);
    let mut c = leader.client().await;
    c.batch_insert(with_key(KEY, batch("new", 300..400, "c")))
        .await
        .unwrap();
    wait_equal(&leader, &follower, "new").await;
    assert_eq!(contents(&follower, "new").await.unwrap().len(), 400);
}

#[tokio::test(flavor = "multi_thread")]
async fn follower_stays_a_copy_one_shard() {
    replication("1").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn follower_stays_a_copy_four_shards() {
    replication("4").await;
}

/// Mistakes in a request are reported. They used to be ignored, and a misspelled filter matched
/// every point.
#[tokio::test(flavor = "multi_thread")]
async fn http_filters_and_durability() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::start(dir.path(), &[("HYPERSPACE_API_KEY", KEY)], &[]);
    let post = |path: &'static str, body: Value| server.http("POST", path, KEY, body);
    let body = json!({"name": "c", "dimension": 2, "metric": "l2"});
    assert_eq!(post("/api/collections", body).await.0, 201);
    let point = |id: u32, lang: &str| {
        json!({"id": id, "vector": [id, 0], "metadata": {"lang": lang},
               "typed_metadata": {"year": 2000 + id}})
    };
    let insert = |durability: &str| {
        post(
            "/api/collections/c/insert/batch",
            json!({"vectors": [point(1, "en"), point(2, "de"), point(3, "en")],
                   "durability": durability}),
        )
    };
    assert_eq!(insert("sometimes").await.0, 422);
    assert_eq!(insert("strict").await.0, 200);

    let count = |filter: Value| post("/api/collections/c/count", json!({"filters": [filter]}));
    let en = json!({"type": "match", "key": "lang", "value": "en"});
    let late = json!({"type": "range", "key": "year", "gte": 2002});
    for (filter, expected) in [
        (en.clone(), 2),
        (late.clone(), 2),
        (json!({"type": "and", "conditions": [en, late]}), 1),
        (json!({"type": "or", "conditions": [en, late]}), 3),
        (json!({"type": "not", "condition": en}), 1),
        (json!({"type": "prefix", "key": "lang", "prefix": "d"}), 1),
    ] {
        let (status, text) = count(filter.clone()).await;
        assert_eq!(
            (status, text),
            (200, json!({"count": expected}).to_string()),
            "{filter}"
        );
    }
    for wrong in [
        json!({"type": "matches", "key": "lang", "value": "en"}),
        json!({"type": "match", "key": "lang"}),
        json!({"match": {"key": "lang", "value": "en"}}),
    ] {
        assert_eq!(count(wrong.clone()).await.0, 422, "{wrong}");
    }

    let too_short = json!({"searches": [{"vector": [1, 0]}, {"vector": [1]}]});
    let (status, text) = post("/api/collections/c/search/batch", too_short).await;
    assert_eq!(status, 400, "{text}");
    let rules = json!({"rules": [{"field": "lang", "rule_type": "same", "relation": "OWNS"}]});
    assert_eq!(post("/api/collections/c/graph/induce", rules).await.0, 400);
    let edge = json!({"source_id": 2, "target_id": 1, "relation": "CONTAINS", "weight": 1.0});
    let neighbors = "/api/collections/c/graph/neighbors?id=1";
    let (status, text) = server.http("GET", neighbors, KEY, Value::Null).await;
    let found: Vec<Value> = serde_json::from_str(&text).unwrap();
    assert!(
        status == 200 && found.iter().all(|n| n["id"] != 1),
        "{text}"
    );
    assert_eq!(post("/api/collections/c/graph/link", edge).await.0, 200);
    let parents = "/api/collections/c/graph/parents?id=1";
    let (_, text) = server.http("GET", parents, KEY, Value::Null).await;
    let found: Vec<Value> = serde_json::from_str(&text).unwrap();
    assert!(found.len() == 1 && found[0]["id"] == 2, "{text}");
    let missing = json!({"collections": ["c", "nowhere"], "vector": [1, 0]});
    assert_eq!(post("/api/search/multi", missing).await.0, 404);
    let too_short = json!({"id": 9, "vector": [1]});
    let (status, text) = post("/api/collections/c/insert", too_short).await;
    assert_eq!(status, 400, "{text}");
}

/// Endpoints that used to answer without doing their work.
#[tokio::test]
async fn cache_digest_and_verification_say_what_they_did() {
    let create = json!({"name": "c", "dimension": 2, "metric": "l2"});
    let points = json!({"vectors": [{"id": 1, "vector": [1, 0], "typed_metadata": {"year": 2024}},
                                    {"id": 2, "vector": [0, 1]}]});
    let handshake =
        json!({"client_buckets": vec![0; 256], "client_logical_clock": 0, "client_count": 0});

    for (gossip, expected) in [("false", 409), ("true", 200)] {
        let dir = tempfile::tempdir().unwrap();
        let env = [("HYPERSPACE_API_KEY", KEY), ("HS_GOSSIP_ENABLED", gossip)];
        let server = Server::start(dir.path(), &env, &[]);
        let call = |method: &'static str, path: &'static str, body: Value| {
            server.http(method, path, KEY, body)
        };
        assert_eq!(
            call("POST", "/api/collections", create.clone()).await.0,
            201
        );
        let path = "/api/collections/c/insert/batch";
        assert_eq!(call("POST", path, points.clone()).await.0, 200);

        let path = "/api/collections/c/sync/handshake";
        let (status, text) = call("POST", path, handshake.clone()).await;
        assert_eq!(status, expected, "{text}");
        if gossip == "true" {
            let answer: Value = serde_json::from_str(&text).unwrap();
            assert_eq!(
                answer["diff_buckets"].as_array().unwrap().len(),
                2,
                "{text}"
            );
            continue;
        }

        let (status, text) = call("GET", "/api/collections/c/cache/stats", Value::Null).await;
        assert_eq!(status, 200, "{text}");
        assert!(text.contains("l1_size"), "{text}");
        for (path, body) in [
            ("/api/collections/c/cache/config", json!({"policy": "lfu"})),
            ("/api/collections/c/cache/clear", json!({})),
        ] {
            assert_eq!(call("POST", path, body).await.0, 200, "{path}");
        }

        let (_, text) = call("GET", "/api/collections/c/peek", Value::Null).await;
        assert!(
            text.contains("2024") && !text.contains("__hs_typed__"),
            "{text}"
        );

        let body = json!({"llm_answer": "text", "context_ids": ["1"]});
        let (_, text) = call("POST", "/api/collections/c/verify-generation", body).await;
        assert!(text.contains("No embedding model"), "{text}");
        let body = json!({"filter_query": {"key": "year", "op": "before", "value": 1.0}});
        assert_eq!(
            call("POST", "/api/collections/c/rebuild", body).await.0,
            422
        );
    }
}
