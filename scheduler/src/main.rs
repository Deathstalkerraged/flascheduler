mod api;
mod service;

use std::sync::Arc;
use axum::{Router, routing::post};
use axum::routing::get;
use common::{db::psql, repository::psql_repo::TaskRepository};
use crate::api::task_handler::{create_task, get_task};
use crate::service::task_service::TaskService;


#[derive(Clone)]
pub struct AppState {
    task_service: Arc<TaskService>,
}

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();

    let host = std::env::var("SCHEDULER_PORT").expect("HOST is not set");
    let db = psql::init_pg_pool().await;


    let repository = TaskRepository::new(db);

    let task_service = Arc::new(TaskService::new(repository));

    let state = AppState {
        task_service
    };

    let listener = tokio::net::TcpListener::bind(host).await.unwrap();

    let app = Router::new()
        .route("/task", post(create_task))
        .route("/task", get(get_task))
        .with_state(state);

    axum::serve(listener, app).await.unwrap();
}
