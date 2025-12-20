use std::sync::Arc;
use std::time::Instant;
use tracing::{info, error, debug};
use uuid::Uuid;

use common::repository::psql_repo::TaskRepository;
use crate::app::config::BATCH_SIZE;

pub async fn process_timestamp(
    repo: Arc<TaskRepository>,
    timestamp: i64,
) {
    let started_at = Instant::now();
    let mut total_tasks = 0;
    let mut last_event_id: Option<Uuid> = None;

    info!(timestamp, "started processing timestamp");

    loop {
        let mut tx = match repo.pool.begin().await {
            Ok(tx) => tx,
            Err(e) => {
                error!(timestamp, error=?e, "failed to begin transaction");
                return;
            }
        };

        let batch_start = Instant::now();

        let tasks = match repo
            .fetch_batch_tx(&mut tx, timestamp, last_event_id, BATCH_SIZE)
            .await
        {
            Ok(tasks) => tasks,
            Err(e) => {
                error!(timestamp, error=?e, "failed to fetch batch");
                let _ = tx.rollback().await;
                return;
            }
        };

        if tasks.is_empty() {
            let _ = tx.commit().await;
            break;
        }

        debug!(
            timestamp,
            batch_size = tasks.len(),
            batch_fetch_ms = batch_start.elapsed().as_millis(),
            "fetched batch"
        );

        for task in &tasks {
            info!(timestamp, event_id=%task.event_id, "executing task");
        }

        let ids: Vec<Uuid> = tasks.iter().map(|t| t.event_id).collect();

        if let Err(e) = repo.mark_completed_batch(&mut tx, &ids).await {
            error!(timestamp, error=?e, "failed to update task status");
            let _ = tx.rollback().await;
            return;
        }

        last_event_id = Some(tasks.last().unwrap().event_id);
        total_tasks += tasks.len();

        if let Err(e) = tx.commit().await {
            error!(timestamp, error=?e, "failed to commit transaction");
            return;
        }
    }

    info!(
        timestamp,
        total_tasks,
        duration_ms = started_at.elapsed().as_millis(),
        "finished processing timestamp"
    );
}
