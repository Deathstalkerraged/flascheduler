use std::sync::Arc;
use dotenv;

use common::db::psql::init_pg_pool;
use common::repository::psql_repo::TaskRepository;

use crate::observability::tracing::init_tracing;
use crate::app::runner::run;

mod app;
mod observability;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv::dotenv().ok();
    init_tracing();

    let pool = init_pg_pool().await;
    let repo = Arc::new(TaskRepository::new(pool));

    run(repo).await;
    Ok(())
}
