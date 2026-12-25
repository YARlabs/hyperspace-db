//! Authentication and per-route authorization shared by the HTTP and gRPC servers.
//!
//! Every request resolves to an [`Identity`] before a handler runs, and every route has a
//! required role. Tenant scoping (which collections a user reaches) stays with the handlers.

use crate::security::{self, UserRole};
use axum::http::Method;
use std::net::{IpAddr, Ipv4Addr};
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll};
use tonic::Status;

#[derive(Clone, Debug)]
pub struct Identity {
    pub user_id: String,
    pub role: UserRole,
}

impl Identity {
    pub fn is_admin(&self) -> bool {
        self.role == UserRole::Admin
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Denied {
    MissingKey,
    InvalidKey,
}

/// Whether requests without a key are refused. Once a key has existed this stays true until
/// the server restarts, so revoking the last key never opens a public address.
fn key_required() -> bool {
    static REQUIRED: AtomicBool = AtomicBool::new(false);
    if REQUIRED.load(Ordering::Relaxed) {
        return true;
    }
    let required = security::has_keys();
    if required {
        REQUIRED.store(true, Ordering::Relaxed);
    }
    required
}

/// Published in examples and older compose files.
const EXAMPLE_KEY: &str = "I_LOVE_HYPERSPACEDB";

fn env_flag(name: &str) -> bool {
    std::env::var(name).is_ok_and(|v| {
        matches!(
            v.trim().to_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        )
    })
}

/// Address to listen on. Without an API key the server only listens on the loopback
/// interface: anyone who can reach it is an administrator. `HS_ALLOW_ANONYMOUS=true` opts
/// out for networks that are protected otherwise.
pub fn bind_address() -> Result<IpAddr, String> {
    if std::env::var("HYPERSPACE_API_KEY").is_ok_and(|k| k == EXAMPLE_KEY) {
        tracing::warn!(
            "HYPERSPACE_API_KEY is the key from the public examples: anyone can use it. Set your \
             own, for example from `openssl rand -hex 32`"
        );
    }
    let requested = std::env::var("HS_BIND_ADDR")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .map(|v| {
            v.trim()
                .parse::<IpAddr>()
                .map_err(|e| format!("HS_BIND_ADDR '{v}': {e}"))
        })
        .transpose()?;
    choose_address(requested, key_required() || env_flag("HS_ALLOW_ANONYMOUS"))
}

fn choose_address(requested: Option<IpAddr>, protected: bool) -> Result<IpAddr, String> {
    match requested {
        Some(ip) if protected || ip.is_loopback() => Ok(ip),
        Some(ip) => Err(format!(
            "Refusing to listen on {ip} without authentication: set HYPERSPACE_API_KEY, or \
             HS_ALLOW_ANONYMOUS=true if the network is trusted"
        )),
        None if protected => Ok(IpAddr::V4(Ipv4Addr::UNSPECIFIED)),
        None => {
            tracing::warn!(
                "HYPERSPACE_API_KEY is not set: listening on 127.0.0.1 only. Set a key (or \
                 HS_ALLOW_ANONYMOUS=true) to accept connections from other hosts"
            );
            Ok(IpAddr::V4(Ipv4Addr::LOCALHOST))
        }
    }
}

/// Resolves the caller. An administrator may act for another tenant through
/// `x-hyperspace-user-id`; for everyone else the key alone decides. Without any keys the
/// caller is the main administrator, so setting a key later changes nothing for them.
fn authenticate(key: Option<&str>, act_as: Option<&str>) -> Result<Identity, Denied> {
    let act_as = act_as.filter(|u| !u.is_empty() && *u != "anonymous");
    let Some(key) = key else {
        if key_required() {
            return Err(Denied::MissingKey);
        }
        return Ok(Identity {
            user_id: act_as.unwrap_or("default_admin").to_string(),
            role: UserRole::Admin,
        });
    };
    let (user_id, role) = security::validate_raw_key(key).ok_or(Denied::InvalidKey)?;
    Ok(Identity {
        user_id: match act_as {
            Some(other) if role == UserRole::Admin => other.to_string(),
            _ => user_id,
        },
        role,
    })
}

pub fn authenticate_headers(headers: &axum::http::HeaderMap) -> Result<Identity, Denied> {
    let text = |name: &str| headers.get(name).and_then(|v| v.to_str().ok());
    let bearer = text("authorization")
        .and_then(|v| v.split_once(' '))
        .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("bearer"))
        .map(|(_, token)| token.trim());
    authenticate(text("x-api-key").or(bearer), text("x-hyperspace-user-id"))
}

/// What a route needs. Anything not listed as a read needs write access, so a new route is
/// never open to read-only keys by accident.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Access {
    Public,
    Read,
    Write,
    Admin,
}

impl Access {
    pub fn allows(self, role: UserRole) -> bool {
        match self {
            Access::Public | Access::Read => true,
            Access::Write => role != UserRole::ReadOnly,
            Access::Admin => role == UserRole::Admin,
        }
    }
}

pub fn http_access(method: &Method, path: &str) -> Access {
    let path = path.trim_end_matches('/');
    if matches!(path, "/health" | "/api/health") {
        return Access::Public;
    }
    let rest = path
        .strip_prefix("/api/")
        .or_else(|| path.strip_prefix("/v1/"))
        .unwrap_or(path);
    // Agent runs under /api/admin are per user; their handlers check ownership.
    let admin_area = rest.starts_with("admin/") && !rest.starts_with("admin/runs");
    let extension_admin =
        (rest.starts_with("extensions") || rest.starts_with("hub/")) && method != Method::GET;
    if admin_area || extension_admin {
        return Access::Admin;
    }
    if method == Method::GET || method == Method::HEAD || method == Method::OPTIONS {
        return Access::Read;
    }
    const READ_POSTS: [&str; 13] = [
        "/search",
        "/search/batch",
        "/peek",
        "/scroll",
        "/count",
        "/graph/traverse",
        "/graph/clusters",
        "/verify-generation",
        "/sync/handshake",
        "/sync/pull",
        "search/multi",
        "tribunal/verify",
        "analyze/geometry",
    ];
    let collection_route = rest
        .strip_prefix("collections/")
        .and_then(|r| r.find('/').map(|i| &r[i..]));
    // `/ext/{plugin}/search` must not match: compare whole routes, not suffixes.
    if method == Method::POST && READ_POSTS.contains(&collection_route.unwrap_or(rest)) {
        return Access::Read;
    }
    Access::Write
}

pub fn grpc_access(method: &str) -> Access {
    match method {
        "HealthCheck" => Access::Public,
        "ListCollections"
        | "GetCollectionStats"
        | "Vectorize"
        | "SearchText"
        | "GetPoints"
        | "Scroll"
        | "Count"
        | "Search"
        | "SearchBatch"
        | "SearchMultiCollection"
        | "GetNode"
        | "GetNeighbors"
        | "GetConceptParents"
        | "Traverse"
        | "FindSemanticClusters"
        | "GetSubsumptionTree"
        | "SubscribeToEvents"
        | "GetDigest"
        | "SyncHandshake"
        | "SyncPull"
        | "VerifyGeneration"
        | "Monitor"
        | "ListExtensions" => Access::Read,
        // These see or affect the data of every tenant.
        "TriggerSnapshot" | "TriggerVacuum" | "Replicate" | "Follow" => Access::Admin,
        _ => Access::Write,
    }
}

/// Wraps the gRPC service: authenticates every call and checks the role for its method.
#[derive(Clone)]
pub struct GuardedService<S> {
    inner: S,
    read_only_node: bool,
}

impl<S> GuardedService<S> {
    /// With `read_only_node` (a replication follower) only reads and administration pass.
    pub fn new(inner: S, read_only_node: bool) -> Self {
        Self {
            inner,
            read_only_node,
        }
    }

    fn check(&self, method: &str, headers: &axum::http::HeaderMap) -> Result<Identity, Status> {
        let access = grpc_access(method);
        let identity = match authenticate_headers(headers) {
            Ok(identity) => identity,
            Err(_) if access == Access::Public => Identity {
                user_id: "anonymous".to_string(),
                role: UserRole::ReadOnly,
            },
            Err(Denied::MissingKey) => return Err(Status::unauthenticated("Missing API Key")),
            Err(Denied::InvalidKey) => return Err(Status::unauthenticated("Invalid API Key")),
        };
        if !access.allows(identity.role) {
            return Err(Status::permission_denied(format!(
                "{} API key may not call {method}",
                identity.role.as_str()
            )));
        }
        if self.read_only_node && access == Access::Write {
            return Err(Status::permission_denied("Followers are read-only"));
        }
        Ok(identity)
    }
}

impl<S: tonic::server::NamedService> tonic::server::NamedService for GuardedService<S> {
    const NAME: &'static str = S::NAME;
}

impl<S, B> tower_service::Service<axum::http::Request<B>> for GuardedService<S>
where
    S: tower_service::Service<
        axum::http::Request<B>,
        Response = axum::http::Response<tonic::body::BoxBody>,
    >,
    S::Future: Send + 'static,
    S::Error: Send + 'static,
{
    type Response = S::Response;
    type Error = S::Error;
    type Future = futures::future::BoxFuture<'static, Result<Self::Response, Self::Error>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, mut request: axum::http::Request<B>) -> Self::Future {
        let method = request.uri().path().rsplit('/').next().unwrap_or_default();
        match self.check(method, request.headers()) {
            Ok(identity) => {
                request.extensions_mut().insert(crate::GrpcRequestContext {
                    is_admin: identity.is_admin(),
                    user_id: identity.user_id,
                    role: identity.role,
                });
                Box::pin(self.inner.call(request))
            }
            Err(status) => Box::pin(std::future::ready(Ok(status.into_http()))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_need_the_right_role() {
        let post = |p| http_access(&Method::POST, p);
        for path in [
            "/v1/extensions/upload",
            "/api/extensions/upload",
            "/v1/hub/install",
            "/api/extensions/reload",
            "/v1/extensions/x/enable",
            "/api/admin/keys",
            "/api/admin/snapshot",
        ] {
            assert_eq!(post(path), Access::Admin, "{path}");
        }
        assert_eq!(http_access(&Method::GET, "/api/admin/usage"), Access::Admin);
        assert_eq!(
            http_access(&Method::GET, "/v1/extensions/schema"),
            Access::Read
        );
        assert_eq!(http_access(&Method::GET, "/health"), Access::Public);
        assert_eq!(post("/api/collections/a/search"), Access::Read);
        assert_eq!(post("/api/collections/a/search/batch"), Access::Read);
        assert_eq!(post("/api/search/multi"), Access::Read);
        assert_eq!(post("/api/collections/a/insert"), Access::Write);
        assert_eq!(post("/api/collections/search"), Access::Write);
        assert_eq!(post("/api/collections/a/ext/p/search"), Access::Write);
        assert_eq!(post("/api/ext/p/search"), Access::Write);
        assert_eq!(
            http_access(&Method::DELETE, "/api/collections/a/points/1"),
            Access::Write
        );
        assert_eq!(grpc_access("Replicate"), Access::Admin);
        assert_eq!(grpc_access("Search"), Access::Read);
        assert_eq!(grpc_access("SomethingNew"), Access::Write);
        assert!(!Access::Write.allows(UserRole::ReadOnly));
        assert!(!Access::Admin.allows(UserRole::ReadWrite));
    }

    #[test]
    fn an_open_server_stays_on_loopback() {
        let any = IpAddr::V4(Ipv4Addr::UNSPECIFIED);
        let local = IpAddr::V4(Ipv4Addr::LOCALHOST);
        assert_eq!(choose_address(None, false).unwrap(), local);
        assert_eq!(choose_address(None, true).unwrap(), any);
        assert_eq!(choose_address(Some(any), true).unwrap(), any);
        assert_eq!(choose_address(Some(local), false).unwrap(), local);
        assert!(choose_address(Some(any), false).is_err());
    }
}
