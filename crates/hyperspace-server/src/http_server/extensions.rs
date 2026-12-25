//! Plugins: calls, installation and activation.

#[allow(clippy::wildcard_imports)] // one module, split over files
use super::*;

pub(super) async fn list_extensions_http(
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
) -> impl IntoResponse {
    Json(manager.plugins.schema_catalog_json()).into_response()
}

pub(super) async fn enable_extension_http(
    Path(plugin): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
) -> impl IntoResponse {
    match manager.plugins.set_plugin_enabled(&plugin, true) {
        Ok(manifest) => Json(serde_json::json!({
            "success": true,
            "plugin": manifest
        }))
        .into_response(),
        Err(err) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({
                "success": false,
                "error": err
            })),
        )
            .into_response(),
    }
}

pub(super) async fn disable_extension_http(
    Path(plugin): Path<String>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
) -> impl IntoResponse {
    match manager.plugins.set_plugin_enabled(&plugin, false) {
        Ok(manifest) => Json(serde_json::json!({
            "success": true,
            "plugin": manifest
        }))
        .into_response(),
        Err(err) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({
                "success": false,
                "error": err
            })),
        )
            .into_response(),
    }
}

pub(super) async fn reload_extensions_http(
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
) -> impl IntoResponse {
    match manager.plugins.reload_external_plugins() {
        Ok(loaded) => Json(serde_json::json!({
            "success": true,
            "loaded": loaded,
            "catalog": manager.plugins.schema_catalog_json()
        }))
        .into_response(),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "success": false,
                "error": err
            })),
        )
            .into_response(),
    }
}

pub(super) async fn call_extension_global_http(
    Path((plugin, method)): Path<(String, String)>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    body: Option<Json<serde_json::Value>>,
) -> impl IntoResponse {
    let args = body.map_or_else(|| serde_json::json!({}), |Json(v)| v);
    let col_from_args = args
        .get("collection")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let (owner, resolved_col) = if let Some(ref c) = col_from_args {
        match resolve_http_collection(&ctx, c, crate::security::UserRole::ReadWrite) {
            Ok((o, cn)) => (o, Some(cn)),
            Err(status) => return status.into_response(),
        }
    } else {
        (ctx.user_id.clone(), None)
    };
    match manager
        .call_extension(&owner, resolved_col.as_deref(), &plugin, &method, args)
        .await
    {
        Ok(res) => Json(serde_json::json!({
            "success": true,
            "result": res
        }))
        .into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "success": false,
                "error": err
            })),
        )
            .into_response(),
    }
}

pub(super) async fn call_extension_collection_http(
    Path((name, plugin, method)): Path<(String, String, String)>,
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Extension(ctx): Extension<RequestContext>,
    body: Option<Json<serde_json::Value>>,
) -> impl IntoResponse {
    let (owner, col_name) =
        match resolve_http_collection(&ctx, &name, crate::security::UserRole::ReadWrite) {
            Ok(res) => res,
            Err(status) => return status.into_response(),
        };
    let args = body.map_or_else(|| serde_json::json!({}), |Json(v)| v);
    match manager
        .call_extension(&owner, Some(&col_name), &plugin, &method, args)
        .await
    {
        Ok(res) => Json(serde_json::json!({
            "success": true,
            "result": res
        }))
        .into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "success": false,
                "error": err
            })),
        )
            .into_response(),
    }
}

/// Air-Gap offline installation: unpacks a `.hsp` package into `./plugins/` and hot-loads it.
pub(super) async fn upload_extension_hsp_http(
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    multipart_or_body: axum::extract::Request,
) -> impl IntoResponse {
    let plugins_dir = manager.plugins.get_plugins_dir();

    let content_type = multipart_or_body
        .headers()
        .get(axum::http::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();

    let hsp_bytes: Vec<u8> = if content_type.starts_with("multipart/form-data") {
        use axum::extract::FromRequest;
        match axum::extract::Multipart::from_request(multipart_or_body, &()).await {
            Ok(mut mp) => {
                let mut data = Vec::new();
                while let Ok(Some(field)) = mp.next_field().await {
                    if field.name() == Some("file") || field.name() == Some("package") {
                        if let Ok(bytes) = field.bytes().await {
                            data = bytes.to_vec();
                            break;
                        }
                    }
                }
                data
            }
            Err(e) => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({ "success": false, "error": format!("Multipart error: {e}") })),
                )
                    .into_response();
            }
        }
    } else {
        let body_bytes = match axum::body::to_bytes(
            multipart_or_body.into_body(),
            100 * 1024 * 1024,
        )
        .await
        {
            Ok(b) => b,
            Err(e) => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({ "success": false, "error": format!("Failed reading body: {e}") })),
                )
                    .into_response();
            }
        };

        if let Ok(json_val) = serde_json::from_slice::<serde_json::Value>(&body_bytes) {
            if let Some(b64) = json_val.get("package_base64").and_then(|v| v.as_str()) {
                use base64::Engine;
                base64::engine::general_purpose::STANDARD
                    .decode(b64)
                    .unwrap_or_default()
            } else {
                body_bytes.to_vec()
            }
        } else {
            body_bytes.to_vec()
        }
    };

    if hsp_bytes.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "success": false, "error": "Empty or missing .hsp file payload" })),
        )
            .into_response();
    }

    let install_res = match crate::plugin_cli::install_package(&hsp_bytes, &plugins_dir) {
        Ok(res) => res,
        Err(err) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "success": false, "error": err })),
            )
                .into_response();
        }
    };

    match manager.plugins.load_dynamic_library(&install_res.library_path) {
        Ok(manifest) => Json(serde_json::json!({
            "success": true,
            "message": format!("Successfully installed plugin '{}' v{}", install_res.name, install_res.version),
            "install": install_res,
            "manifest": manifest,
            "catalog": manager.plugins.schema_catalog_json()
        }))
        .into_response(),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "success": false,
                "error": format!("Unpacked successfully but failed to dynamic-link: {err}")
            })),
        )
            .into_response(),
    }
}

/// Online installation from Hyperspace Hub (`the.yar.ink`): downloads `.hsp` from Cloudflare R2 and hot-loads it.
pub(super) async fn install_from_hub_http(
    State((manager, _, _)): State<(
        Arc<CollectionManager>,
        Arc<Instant>,
        Arc<Option<EmbeddingInfo>>,
    )>,
    Json(payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    let Some(plugin_name) = payload.get("plugin_name").and_then(|v| v.as_str()) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "success": false, "error": "Missing 'plugin_name' field" })),
        )
            .into_response();
    };

    let version = payload
        .get("version")
        .and_then(|v| v.as_str())
        .unwrap_or("latest");
    let is_name = |s: &str| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
            && !s.starts_with('.')
    };
    if !is_name(plugin_name) || !is_name(version) {
        return (
            StatusCode::BAD_REQUEST,
            Json(
                serde_json::json!({ "success": false, "error": "Invalid plugin name or version" }),
            ),
        )
            .into_response();
    }
    // Set by the operator, never by the request: this is where native code comes from.
    let hub_url = std::env::var("HS_HUB_URL").unwrap_or_else(|_| "https://the.yar.ink".into());
    let hub_url = hub_url.trim_end_matches('/');

    let download_url = crate::plugin_cli::hub_download_url(hub_url, plugin_name, version);

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_mins(1))
        .build()
        .unwrap_or_default();

    let resp = match client.get(&download_url).send().await {
        Ok(r) if r.status().is_success() => r,
        Ok(r) => {
            return (
                StatusCode::BAD_GATEWAY,
                Json(serde_json::json!({
                    "success": false,
                    "error": format!("Hub server returned HTTP {}: {}", r.status(), download_url)
                })),
            )
                .into_response();
        }
        Err(e) => {
            return (
                StatusCode::BAD_GATEWAY,
                Json(serde_json::json!({
                    "success": false,
                    "error": format!("Failed connecting to Hyperspace Hub at {}: {e}", hub_url)
                })),
            )
                .into_response();
        }
    };

    let hsp_bytes = match resp.bytes().await {
        Ok(b) => b.to_vec(),
        Err(e) => {
            return (
                StatusCode::BAD_GATEWAY,
                Json(serde_json::json!({ "success": false, "error": format!("Failed reading .hsp stream: {e}") })),
            )
                .into_response();
        }
    };

    let plugins_dir = manager.plugins.get_plugins_dir();
    let install_res = match crate::plugin_cli::install_package(&hsp_bytes, &plugins_dir) {
        Ok(res) => res,
        Err(err) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "success": false, "error": err })),
            )
                .into_response();
        }
    };

    match manager.plugins.load_dynamic_library(&install_res.library_path) {
        Ok(manifest) => Json(serde_json::json!({
            "success": true,
            "message": format!("Successfully installed from Hub: '{}' v{}", install_res.name, install_res.version),
            "install": install_res,
            "manifest": manifest,
            "catalog": manager.plugins.schema_catalog_json()
        }))
        .into_response(),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "success": false,
                "error": format!("Package unpacked but failed to dynamic-link: {err}")
            })),
        )
            .into_response(),
    }
}
