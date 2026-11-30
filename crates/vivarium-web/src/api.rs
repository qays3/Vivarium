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

async fn list_labs() -> impl IntoResponse {
    Json(Vec::<String>::new())
}

async fn destroy_lab(Path(_id): Path<String>) -> impl IntoResponse {
    error(StatusCode::NOT_IMPLEMENTED, "lab teardown is not wired up yet".into())
}

fn error(status: StatusCode, message: String) -> axum::response::Response {
    (status, Json(ApiError { error: message })).into_response()
}
