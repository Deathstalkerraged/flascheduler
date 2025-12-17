use std::collections::HashMap;
use chrono::Utc;
use common::db::psql::init_pg_pool;
use common::repository::psql_repo::TaskRepository;
use common::utils::normalize_ts;
use std::sync::Arc;
use tokio::time::{sleep, Duration};
use dotenv;
struct AppState {
    repository: Arc<TaskRepository>,
}

const BATCH_SIZE: i64 = 1000;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv::dotenv().ok();
    let db_pool = init_pg_pool().await;
    let repo = Arc::new(TaskRepository::new(db_pool));

    let app_state = AppState { repository: repo };

    let mut cur_ts = normalize_ts(Utc::now().timestamp_millis());

    loop {
        let repo = app_state.repository.clone();
        let timestamp = cur_ts;

        tokio::spawn(async move {
            let start_time = Utc::now().timestamp_millis();
            let mut offset = 0;
            let mut total_tasks = 0;

            loop {
                let tasks = match repo
                    .get_by_timestamp_batch(timestamp, BATCH_SIZE, offset)
                    .await
                {
                    Ok(tasks) => tasks,
                    Err(e) => {
                        eprintln!("DB error ts={} offset={}: {:?}", timestamp, offset, e);
                        break;
                    }
                };

                if tasks.is_empty() {
                    break;
                }

                for task in tasks {
                    total_tasks += 1;
                    println!("Executing task: {:?}", task);
                    // execute task here
                }

                offset += BATCH_SIZE;
            }

            let end_time = Utc::now().timestamp_millis();
            println!(
                "[DONE] ts={} tasks={} time={}ms",
                timestamp,
                total_tasks,
                end_time - start_time
            );
        });

        cur_ts += 20;
        sleep(Duration::from_millis(20)).await;
    }
}
