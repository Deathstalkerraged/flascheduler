use std::sync::Arc;
use tokio::sync::Semaphore;
use tokio::time::{sleep, Duration};
use chrono::Utc;

use common::repository::psql_repo::TaskRepository;
use common::utils::normalize_ts;

use crate::app::config::{MAX_WORKERS, TICK_MS};
use crate::app::executor::process_timestamp;
pub async fn run(repo: Arc<TaskRepository>) {
    let semaphore = Arc::new(Semaphore::new(MAX_WORKERS));
    let mut cur_ts = normalize_ts(Utc::now().timestamp_millis());

    loop {
        let permit = semaphore.clone().acquire_owned().await.unwrap();
        let repo = repo.clone();
        let timestamp = cur_ts;

        tokio::spawn(async move {
            let _permit = permit;
            process_timestamp(repo, timestamp).await;
        });

        cur_ts += TICK_MS;
        sleep(Duration::from_millis(TICK_MS as u64)).await;
    }
}
