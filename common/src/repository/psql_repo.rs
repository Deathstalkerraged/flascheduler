use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::task::{Task, COMPLETED_STATE};

#[derive(Clone)]
pub struct TaskRepository {
    pub pool: PgPool,
}

impl TaskRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn insert(&self, task: &Task) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"
            INSERT INTO events.tasks
                (event_id, payload, event_type, status, timestamp)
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
            FROM events.tasks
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
            FROM events.tasks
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
            FROM events.tasks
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
            UPDATE events.tasks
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

    pub async fn fetch_batch_tx(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        timestamp: i64,
        last_event_id: Option<Uuid>,
        limit: i64,
    ) -> Result<Vec<Task>, sqlx::Error> {
        match last_event_id {
            Some(id) => {
                sqlx::query_as!(
                    Task,
                    r#"
                    SELECT event_id, payload, event_type, status, timestamp
                    FROM events.tasks
                    WHERE timestamp = $1
                      AND event_id > $2
                    ORDER BY event_id
                    LIMIT $3
                    FOR UPDATE SKIP LOCKED
                    "#,
                    timestamp,
                    id,
                    limit
                )
                    .fetch_all(&mut **tx)
                    .await
            }
            None => {
                sqlx::query_as!(
                    Task,
                    r#"
                    SELECT event_id, payload, event_type, status, timestamp
                    FROM events.tasks
                    WHERE timestamp = $1
                    ORDER BY event_id
                    LIMIT $2
                    FOR UPDATE SKIP LOCKED
                    "#,
                    timestamp,
                    limit
                )
                    .fetch_all(&mut **tx)
                    .await
            }
        }
    }

    pub async fn mark_completed_batch(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        event_ids: &[Uuid],
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"
            UPDATE events.tasks
            SET status = $2
            WHERE event_id = ANY($1)
            "#,
            event_ids,
            COMPLETED_STATE
        )
            .execute(&mut **tx)
            .await?;

        Ok(())
    }
}
