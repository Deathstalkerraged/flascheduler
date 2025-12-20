use chrono::Utc;
use common::db::psql::init_pg_pool;
use common::repository::psql_repo::TaskRepository;
use common::utils::normalize_ts;
use dotenv;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::Semaphore;
use tokio::time::{sleep, Duration};
use tracing::{error, info, debug};
use tracing_subscriber::{fmt, EnvFilter};
use uuid::Uuid;

const BATCH_SIZE: i64 = 1000;
const MAX_WORKERS: usize = 8;
const TICK_MS: i64 = 20;

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info"));

    fmt()
        .with_env_filter(filter)
        .with_target(false)
        .with_level(true)
        .init();
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv::dotenv().ok();
    init_tracing();

    let pool = init_pg_pool().await;
    let repo = Arc::new(TaskRepository::new(pool));
    let semaphore = Arc::new(Semaphore::new(MAX_WORKERS));

    let mut cur_ts = normalize_ts(Utc::now().timestamp_millis());

    loop {
        let permit = semaphore.clone().acquire_owned().await.unwrap();
        let repo = repo.clone();
        let timestamp = cur_ts;

        tokio::spawn(async move {
            let _permit = permit;
            let started_at = Instant::now();
            let mut total_tasks = 0;
            let mut last_event_id: Option<Uuid> = None;

            info!(
                timestamp = timestamp,
                "started processing timestamp"
            );

            loop {
                let mut tx = match repo.pool.begin().await {
                    Ok(tx) => tx,
                    Err(e) => {
                        error!(
                            timestamp = timestamp,
                            error = ?e,
                            "failed to begin transaction"
                        );
                        return;
                    }
                };

                let batch_start = Instant::now();

                let tasks = match repo
                    .fetch_batch_tx(
                        &mut tx,
                        timestamp,
                        last_event_id,
                        BATCH_SIZE,
                    )
                    .await
                {
                    Ok(tasks) => tasks,
                    Err(e) => {
                        error!(
                            timestamp = timestamp,
                            error = ?e,
                            "failed to fetch batch"
                        );
                        let _ = tx.rollback().await;
                        return;
                    }
                };

                if tasks.is_empty() {
                    let _ = tx.commit().await;
                    break;
                }

                debug!(
                    timestamp = timestamp,
                    batch_size = tasks.len(),
                    batch_fetch_ms = batch_start.elapsed().as_millis(),
                    "fetched batch"
                );

                // Execute tasks
                for task in &tasks {
                    info!(
                        timestamp = timestamp,
                        event_id = %task.event_id,
                        "executing task"
                    );
                    // actual task execution here
                }

                let ids: Vec<Uuid> = tasks.iter().map(|t| t.event_id).collect();

                if let Err(e) = repo.mark_completed_batch(&mut tx, &ids).await {
                    error!(
                        timestamp = timestamp,
                        error = ?e,
                        "failed to update task status"
                    );
                    let _ = tx.rollback().await;
                    return;
                }

                last_event_id = Some(tasks.last().unwrap().event_id);
                total_tasks += tasks.len();

                if let Err(e) = tx.commit().await {
                    error!(
                        timestamp = timestamp,
                        error = ?e,
                        "failed to commit transaction"
                    );
                    return;
                }
            }

            info!(
                timestamp = timestamp,
                total_tasks = total_tasks,
                duration_ms = started_at.elapsed().as_millis(),
                "finished processing timestamp"
            );
        });

        cur_ts += TICK_MS;
        sleep(Duration::from_millis(TICK_MS as u64)).await;
    }
}
