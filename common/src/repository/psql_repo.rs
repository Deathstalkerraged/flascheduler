use sqlx::PgPool;
use uuid::Uuid;

use crate::task::Task;

#[derive(Clone)]
pub struct TaskRepository {
    pool: PgPool,
}

impl TaskRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn insert(&self, task: &Task) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"
            INSERT INTO tasks (event_id, payload, event_type, status, timestamp)
            VALUES ($1, $2, $3, $4, $5)
            "#,
            task.event_id,
            task.payload,
            task.event_type,
            task.status,
            task.timestamp
        )
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    pub async fn get_by_event_id(
        &self,
        event_id: Uuid,
    ) -> Result<Option<Task>, sqlx::Error> {
        sqlx::query_as!(
            Task,
            r#"
            SELECT event_id, payload, event_type, status, timestamp
            FROM tasks
            WHERE event_id = $1
            "#,
            event_id
        )
            .fetch_optional(&self.pool)
            .await
    }

    pub async fn get_by_timestamp_batch(
        &self,
        timestamp: i64,
        limit: i64,
        offset: i64,
    ) -> anyhow::Result<Vec<Task>> {
        let tasks = sqlx::query_as!(
        Task,
        r#"
        SELECT event_id, payload, event_type, status, timestamp
        FROM tasks
        WHERE timestamp = $1
        ORDER BY event_id
        LIMIT $2 OFFSET $3
        "#,
        timestamp,
        limit,
        offset
    )
            .fetch_all(&self.pool)
            .await?;

        Ok(tasks)
    }


    pub async fn get_by_timestamp_and_status(
        &self,
        timestamp: i64,
        status: &str,
    ) -> Result<Vec<Task>, sqlx::Error> {
        sqlx::query_as!(
            Task,
            r#"
            SELECT event_id, payload, event_type, status, timestamp
            FROM tasks
            WHERE timestamp = $1 AND status = $2
            "#,
            timestamp,
            status
        )
            .fetch_all(&self.pool)
            .await
    }

    pub async fn update_status(
        &self,
        event_id: Uuid,
        status: &str,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"
            UPDATE tasks
            SET status = $2
            WHERE event_id = $1
            "#,
            event_id,
            status
        )
            .execute(&self.pool)
            .await?;

        Ok(())
    }
}
