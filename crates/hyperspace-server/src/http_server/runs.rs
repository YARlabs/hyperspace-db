//! Recorded agent runs.

#[allow(clippy::wildcard_imports)] // one module, split over files
use super::*;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RunStep {
    pub x: f64,
    pub y: f64,
    pub timestamp: u64,
    pub metadata: serde_json::Value,
}

pub(super) fn default_user_id() -> String {
    "anonymous".to_string()
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AgentRun {
    pub session_id: String,
    #[serde(default = "default_user_id")]
    pub user_id: String,
    pub task_description: String,
    pub status: String,
    pub steps: Vec<RunStep>,
    pub created_at: u64,
    pub completed_at: Option<u64>,
    pub total_latency_ms: u64,
    pub lyapunov_stability: f64,
    pub trust_score: f64,
}

pub(super) static AGENT_RUNS_STORE: OnceLock<
    tokio::sync::RwLock<std::collections::HashMap<String, AgentRun>>,
> = OnceLock::new();

pub(super) fn get_runs_store(
) -> &'static tokio::sync::RwLock<std::collections::HashMap<String, AgentRun>> {
    AGENT_RUNS_STORE.get_or_init(|| {
        let mut runs = std::collections::HashMap::new();
        // Before 4.3.0 the file was in `data/` whatever HS_DATA_DIR said.
        if let Ok(content) = std::fs::read_to_string(runs_file())
            .or_else(|_| std::fs::read_to_string("data/agent_runs.json"))
        {
            if let Ok(parsed) = serde_json::from_str(&content) {
                runs = parsed;
            }
        }
        tokio::sync::RwLock::new(runs)
    })
}

pub(super) async fn save_runs_store(runs: &std::collections::HashMap<String, AgentRun>) {
    let saved = serde_json::to_vec(runs)
        .map_err(std::io::Error::other)
        .and_then(|bytes| {
            crate::storage_util::run_blocking(|| {
                crate::storage_util::write_atomic(&runs_file(), &bytes)
            })
        });
    if let Err(e) = saved {
        tracing::warn!("Agent runs were not saved: {e}");
    }
}

fn runs_file() -> std::path::PathBuf {
    crate::storage_util::data_dir().join("agent_runs.json")
}

#[derive(serde::Deserialize)]
pub struct StartRunPayload {
    pub session_id: String,
    pub task_description: String,
}

pub(super) async fn start_run_http(
    Extension(ctx): Extension<RequestContext>,
    Json(payload): Json<StartRunPayload>,
) -> impl IntoResponse {
    let mut store = get_runs_store().write().await;
    if store
        .get(&payload.session_id)
        .is_some_and(|run| run.user_id != ctx.user_id && !ctx.is_admin)
    {
        return (StatusCode::FORBIDDEN, "Access denied").into_response();
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;

    let run = AgentRun {
        session_id: payload.session_id.clone(),
        user_id: ctx.user_id.clone(),
        task_description: payload.task_description,
        status: "running".to_string(),
        steps: Vec::new(),
        created_at: now,
        completed_at: None,
        total_latency_ms: 0,
        lyapunov_stability: 0.0,
        trust_score: 0.0,
    };

    store.insert(payload.session_id, run);
    save_runs_store(&store).await;

    (StatusCode::OK, "Run started").into_response()
}

#[derive(serde::Deserialize)]
pub struct StepRunPayload {
    pub session_id: String,
    pub x: f64,
    pub y: f64,
    pub metadata: Option<serde_json::Value>,
}

pub(super) async fn step_run_http(
    Extension(ctx): Extension<RequestContext>,
    Json(payload): Json<StepRunPayload>,
) -> impl IntoResponse {
    let mut store = get_runs_store().write().await;
    if let Some(run) = store.get_mut(&payload.session_id) {
        if run.user_id != ctx.user_id && !ctx.is_admin {
            return (StatusCode::FORBIDDEN, "Access denied").into_response();
        }

        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;

        run.steps.push(RunStep {
            x: payload.x,
            y: payload.y,
            timestamp: now,
            metadata: payload.metadata.unwrap_or_else(|| serde_json::json!({})),
        });
        save_runs_store(&store).await;
        (StatusCode::OK, "Step recorded").into_response()
    } else {
        (StatusCode::NOT_FOUND, "Run session not found").into_response()
    }
}

#[derive(serde::Deserialize)]
pub struct EndRunPayload {
    pub session_id: String,
    pub status: String,
    pub final_score: Option<f64>,
    pub lyapunov_stability: Option<f64>,
}

pub(super) async fn end_run_http(
    Extension(ctx): Extension<RequestContext>,
    Json(payload): Json<EndRunPayload>,
) -> impl IntoResponse {
    let mut store = get_runs_store().write().await;
    if let Some(run) = store.get_mut(&payload.session_id) {
        if run.user_id != ctx.user_id && !ctx.is_admin {
            return (StatusCode::FORBIDDEN, "Access denied").into_response();
        }

        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;

        run.completed_at = Some(now);
        run.status = payload.status;
        run.total_latency_ms = now.saturating_sub(run.created_at);
        run.trust_score = payload.final_score.unwrap_or(0.0);
        run.lyapunov_stability = payload.lyapunov_stability.unwrap_or(0.0);

        save_runs_store(&store).await;
        (StatusCode::OK, "Run ended").into_response()
    } else {
        (StatusCode::NOT_FOUND, "Run session not found").into_response()
    }
}

pub(super) async fn get_runs_http(Extension(ctx): Extension<RequestContext>) -> impl IntoResponse {
    let store = get_runs_store().read().await;
    let list: Vec<AgentRun> = store
        .values()
        .filter(|run| run.user_id == ctx.user_id || ctx.is_admin)
        .cloned()
        .collect();
    Json(list).into_response()
}

pub(super) async fn get_run_by_id_http(
    Extension(ctx): Extension<RequestContext>,
    Path(session_id): Path<String>,
) -> impl IntoResponse {
    let store = get_runs_store().read().await;
    if let Some(run) = store.get(&session_id) {
        if run.user_id == ctx.user_id || ctx.is_admin {
            Json(run.clone()).into_response()
        } else {
            (StatusCode::FORBIDDEN, "Access denied").into_response()
        }
    } else {
        (StatusCode::NOT_FOUND, "Run session not found").into_response()
    }
}
