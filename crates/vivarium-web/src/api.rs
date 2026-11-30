use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use vivarium_core::{doctor, Orchestrator};

pub struct ApiState {
    pub orchestrator: Arc<Orchestrator>,
    pub read_only: bool,
}

#[derive(Debug, Serialize)]
pub struct ApiError {
    pub error: String,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct StartRun {
    pub sample: String,
    #[serde(default)]
    pub profile: Option<String>,
    #[serde(default)]
    pub timeout_s: Option<u32>,
    #[serde(default)]
    pub triage_only: bool,
}

pub fn router(state: Arc<ApiState>) -> Router {
    Router::new()
        .route("/api/health", get(health))
        .route("/api/profiles", get(profiles))
        .route("/api/runs", get(list_runs).post(start_run))
        .route("/api/runs/:id", get(get_run))
        .route("/api/runs/:id/events", get(run_events))
        .route("/api/runs/:id/stop", post(stop_run))
        .route("/api/labs", get(list_labs))
        .route("/api/labs/:id", delete(destroy_lab))
        .route("/api/rules", get(rules_installed))
        .route("/api/rules/sources", get(rules_sources))
        .route("/api/rules/:id/install", post(rules_install))
        .route("/api/rules/:id", delete(rules_remove))
        .with_state(state)
}

async fn health() -> impl IntoResponse {
    Json(doctor())
}

async fn profiles(State(state): State<Arc<ApiState>>) -> impl IntoResponse {
    let dir = state.orchestrator.paths().profiles();
    match vivarium_core::list_profiles(&dir) {
        Ok(names) => Json(names).into_response(),
        Err(err) => error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    }
}

async fn list_runs() -> impl IntoResponse {
    Json(Vec::<String>::new())
}

async fn start_run(
    State(state): State<Arc<ApiState>>,
    Json(_body): Json<StartRun>,
) -> impl IntoResponse {
    if state.read_only {
        return error(StatusCode::FORBIDDEN, "the interface is read only".into());
    }
    error(StatusCode::NOT_IMPLEMENTED, "runs are not wired up yet".into())
}

async fn get_run(Path(_id): Path<String>) -> impl IntoResponse {
    error(StatusCode::NOT_FOUND, "unknown run".into())
}

async fn run_events(Path(_id): Path<String>) -> impl IntoResponse {
    error(StatusCode::NOT_IMPLEMENTED, "event stream is not wired up yet".into())
}

async fn stop_run(Path(_id): Path<String>) -> impl IntoResponse {
    error(StatusCode::NOT_IMPLEMENTED, "stop is not wired up yet".into())
}

async fn rules_sources() -> impl IntoResponse {
    Json(vivarium_rules::Catalog::all())
}

async fn rules_installed(State(state): State<Arc<ApiState>>) -> impl IntoResponse {
    let store = vivarium_core::rule_store(state.orchestrator.paths());
    match store.installed() {
        Ok(packs) => Json(packs).into_response(),
        Err(err) => error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
    }
}

async fn rules_install(
    State(state): State<Arc<ApiState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    if state.read_only {
        return error(StatusCode::FORBIDDEN, "the interface is read only".into());
    }
    let store = vivarium_core::rule_store(state.orchestrator.paths());
    match vivarium_rules::install(&store, &id).await {
        Ok(outcome) => Json(serde_json::json!({
            "id": outcome.id,
            "files": outcome.files,
            "bytes": outcome.bytes,
        }))
        .into_response(),
        Err(err) => error(StatusCode::BAD_GATEWAY, err.to_string()),
    }
}

async fn rules_remove(
    State(state): State<Arc<ApiState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    if state.read_only {
        return error(StatusCode::FORBIDDEN, "the interface is read only".into());
    }
    let store = vivarium_core::rule_store(state.orchestrator.paths());
    match store.forget(&id) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(err) => error(StatusCode::NOT_FOUND, err.to_string()),
    }
}

async fn list_labs() -> impl IntoResponse {
    Json(Vec::<String>::new())
}

async fn destroy_lab(Path(_id): Path<String>) -> impl IntoResponse {
    error(StatusCode::NOT_IMPLEMENTED, "lab teardown is not wired up yet".into())
}

fn error(status: StatusCode, message: String) -> axum::response::Response {
    (status, Json(ApiError { error: message })).into_response()
}
