use axum::{
    extract::State,
    Json,
    http::StatusCode,
    response::IntoResponse,
};
use axum::extract::{Query,};
use crate::AppState;
use serde::Deserialize;
use uuid::Uuid;
use common::task::Task;

#[derive(Deserialize)]
pub struct CreateTaskPayload {
    pub payload: String,
    pub event_type: String,
    pub timestamp: i64,
}

pub async fn create_task(
    State(state): State<AppState>,
    Json(payload): Json<CreateTaskPayload>,
) -> impl IntoResponse {
    let task = Task::new(payload.event_type, payload.payload, payload.timestamp);

    state
        .task_service
        .add_task(&task).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok::<_, StatusCode>((StatusCode::ACCEPTED, Json(task)))
}

#[derive(Deserialize)]
pub struct TaskQuery{
    pub event_id: Uuid,
}
pub async fn get_task(
    State(state): State<AppState>,
    Query(params): Query<TaskQuery>,
) -> impl IntoResponse {
    match state.task_service.get_task(params.event_id).await {
        Ok(task) => Ok((StatusCode::ACCEPTED, Json(Some(task)))),
        Err(_) => Err(StatusCode::NOT_FOUND),
    }
}