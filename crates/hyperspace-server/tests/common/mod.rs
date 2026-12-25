//! Starts the server binary and talks to it.
#![allow(dead_code)] // every test uses its own part

use hyperspace_proto::hyperspace::{
    database_client::DatabaseClient, BatchInsertRequest, CollectionSchema, CreateCollectionRequest,
    GetPointsRequest, VectorComponent, VectorData,
};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use tonic::{transport::Channel, Request};

pub const DIM: usize = 16;
pub const KEY: &str = "main-test-key";

/// A port below the range from which systems pick ports for outgoing connections: such a
/// connection of another test could take it before the server does.
pub fn free_port() -> u16 {
    static NEXT: std::sync::atomic::AtomicU16 = std::sync::atomic::AtomicU16::new(0);
    // Test binaries running at the same time start in different places.
    let first = std::process::id() % 10_000;
    for _ in 0..10_000 {
        let step = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let port = 20_000 + ((first + u32::from(step)) % 10_000) as u16;
        if std::net::TcpListener::bind(("0.0.0.0", port)).is_ok() {
            return port;
        }
    }
    panic!("no free port");
}

pub struct Server {
    pub child: Child,
    pub grpc: u16,
    pub http: u16,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Server {
    pub fn start(dir: &Path, env: &[(&str, &str)], args: &[&str]) -> Self {
        Self::start_on(dir, env, args, free_port(), free_port())
    }

    pub fn start_on(dir: &Path, env: &[(&str, &str)], args: &[&str], grpc: u16, http: u16) -> Self {
        std::fs::create_dir_all(dir).unwrap();
        let log = std::fs::File::options()
            .create(true)
            .append(true)
            .open(dir.join("log.txt"))
            .unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_hyperspace-server"));
        for (name, _) in std::env::vars() {
            if name.starts_with("HS_") || name.starts_with("HYPERSPACE_") {
                command.env_remove(name);
            }
        }
        let child = command
            .current_dir(dir)
            .env("HS_DATA_DIR", dir.join("data"))
            .env("HYPERSPACE_PLUGINS_DIR", dir.join("plugins"))
            .env("HS_DIMENSION", "16")
            .env("HS_METRIC", "l2")
            .envs(env.iter().copied())
            .args([
                "--port",
                &grpc.to_string(),
                "--http-port",
                &http.to_string(),
            ])
            .args(args)
            .stdout(Stdio::null())
            .stderr(log)
            .spawn()
            .unwrap();
        let mut server = Self { child, grpc, http };
        let start = Instant::now();
        for port in [grpc, http] {
            while std::net::TcpStream::connect(("127.0.0.1", port)).is_err() {
                if server.child.try_wait().unwrap().is_some() || start.elapsed().as_secs() > 60 {
                    let log = std::fs::read_to_string(dir.join("log.txt")).unwrap();
                    panic!("server did not start:\n{log}");
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        }
        server
    }

    pub async fn client(&self) -> DatabaseClient<Channel> {
        DatabaseClient::connect(format!("http://127.0.0.1:{}", self.grpc))
            .await
            .unwrap()
    }

    pub async fn http(&self, method: &str, path: &str, key: &str, body: Value) -> (u16, String) {
        let url = format!("http://127.0.0.1:{}{path}", self.http);
        let mut request = reqwest::Client::new()
            .request(method.parse().unwrap(), url)
            .json(&body);
        if !key.is_empty() {
            request = request.header("x-api-key", key);
        }
        let response = request.send().await.unwrap();
        (response.status().as_u16(), response.text().await.unwrap())
    }

    pub async fn issue_key(&self, user: &str, role: &str) -> (String, String) {
        let body = json!({"user_id": user, "role": role});
        let (status, text) = self.http("POST", "/api/admin/keys", KEY, body).await;
        assert_eq!(status, 200, "{text}");
        let v: Value = serde_json::from_str(&text).unwrap();
        let field = |name: &str| v[name].as_str().unwrap().to_string();
        (field("id"), field("key"))
    }
}

pub fn with_key<T>(key: &str, message: T) -> Request<T> {
    let mut request = Request::new(message);
    if !key.is_empty() {
        request
            .metadata_mut()
            .insert("x-api-key", key.parse().unwrap());
    }
    request
}

pub fn create(name: &str) -> CreateCollectionRequest {
    CreateCollectionRequest {
        name: name.into(),
        schema: Some(CollectionSchema {
            components: vec![VectorComponent {
                name: "default".into(),
                metric: "l2".into(),
                full_dimension: DIM as u32,
                weight: 1.0,
            }],
            cascade_pipeline: vec![],
            encrypted: Some(false),
        }),
    }
}

pub fn vector(id: u32) -> Vec<f64> {
    (0..DIM as u32)
        .map(|d| f64::from((id * 31 + d * 17) % 101) / 50.0 - 1.0)
        .collect()
}

pub fn batch(collection: &str, ids: impl Iterator<Item = u32>, tag: &str) -> BatchInsertRequest {
    BatchInsertRequest {
        collection: collection.into(),
        vectors: ids
            .map(|id| VectorData {
                id,
                vector: vector(id),
                metadata: HashMap::from([("tag".to_string(), tag.to_string())]),
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    }
}

/// Everything a client can read from a collection.
pub async fn contents(server: &Server, collection: &str) -> Option<Vec<(u32, Vec<f64>, String)>> {
    let mut c = server.client().await;
    let request = GetPointsRequest {
        collection: collection.into(),
        ids: (0..1000).collect(),
    };
    let mut points: Vec<_> = c
        .get_points(with_key(KEY, request))
        .await
        .ok()?
        .into_inner()
        .points
        .into_iter()
        .map(|p| {
            let tag = p.metadata.get("tag").cloned().unwrap_or_default();
            (p.id, p.vector, tag)
        })
        .collect();
    points.sort_by_key(|p| p.0);
    Some(points)
}
