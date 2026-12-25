//! API keys and collection grants.

#[allow(clippy::wildcard_imports)] // one module, split over files
use super::*;

#[derive(serde::Deserialize)]
pub(super) struct IssueKeyPayload {
    pub(super) user_id: String,
    /// `admin`, `readwrite` or `readonly`.
    pub(super) role: String,
}

pub(super) async fn issue_key_http(Json(payload): Json<IssueKeyPayload>) -> Response {
    let Some(role) = crate::security::UserRole::parse(&payload.role) else {
        return (
            StatusCode::BAD_REQUEST,
            "role must be admin, readwrite or readonly",
        )
            .into_response();
    };
    match crate::security::issue_api_key(&payload.user_id, role) {
        Ok((id, key)) => Json(serde_json::json!({
            "id": id,
            "key": key,
            "user_id": payload.user_id,
            "role": role.as_str(),
        }))
        .into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, e).into_response(),
    }
}

pub(super) async fn list_keys_http() -> Response {
    Json(crate::security::list_api_keys()).into_response()
}

pub(super) async fn revoke_key_http(Path(id): Path<String>) -> Response {
    match crate::security::revoke_api_key(&id) {
        Ok(true) => StatusCode::NO_CONTENT.into_response(),
        Ok(false) => (StatusCode::NOT_FOUND, "No such issued key").into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e).into_response(),
    }
}

#[derive(serde::Deserialize)]
pub(super) struct GrantAccessPayload {
    pub(super) grantee_id: String,
    pub(super) privilege: String,
}

pub(super) async fn grant_collection_access(
    Path(name): Path<String>,
    State((_manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Json(payload): Json<GrantAccessPayload>,
) -> impl IntoResponse {
    let (owner, col_name) = if let Some((o, c)) = name.split_once('/') {
        (o, c)
    } else {
        (ctx.user_id.as_str(), name.as_str())
    };

    if owner != ctx.user_id && ctx.user_id != "default_admin" {
        return (
            StatusCode::FORBIDDEN,
            "Only collection owner can grant access",
        )
            .into_response();
    }

    let Some(role) = crate::security::UserRole::parse(&payload.privilege) else {
        return (
            StatusCode::BAD_REQUEST,
            "privilege must be admin, readwrite or readonly",
        )
            .into_response();
    };
    match crate::security::grant_access(owner, col_name, &payload.grantee_id, role) {
        Ok(_) => (StatusCode::OK, "Access granted successfully").into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e).into_response(),
    }
}

#[derive(serde::Deserialize)]
pub(super) struct RevokeAccessPayload {
    pub(super) grantee_id: String,
}

pub(super) async fn revoke_collection_access(
    Path(name): Path<String>,
    State((_manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    Json(payload): Json<RevokeAccessPayload>,
) -> impl IntoResponse {
    let (owner, col_name) = if let Some((o, c)) = name.split_once('/') {
        (o, c)
    } else {
        (ctx.user_id.as_str(), name.as_str())
    };

    if owner != ctx.user_id && ctx.user_id != "default_admin" {
        return (
            StatusCode::FORBIDDEN,
            "Only collection owner can revoke access",
        )
            .into_response();
    }

    match crate::security::revoke_access(owner, col_name, &payload.grantee_id) {
        Ok(_) => (StatusCode::OK, "Access revoked successfully").into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e).into_response(),
    }
}

pub(super) async fn list_collection_grants(
    Path(name): Path<String>,
    State((_manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
) -> impl IntoResponse {
    let (owner, col_name) = if let Some((o, c)) = name.split_once('/') {
        (o, c)
    } else {
        (ctx.user_id.as_str(), name.as_str())
    };

    if owner != ctx.user_id && ctx.user_id != "default_admin" {
        return (StatusCode::FORBIDDEN, "Only owner can list grants").into_response();
    }

    let grants = crate::security::list_grants(owner, col_name);
    let list: Vec<serde_json::Value> = grants
        .into_iter()
        .map(|(grantee, role)| {
            serde_json::json!({
                "grantee_id": grantee,
                "privilege": role.as_str()
            })
        })
        .collect();

    Json(list).into_response()
}
