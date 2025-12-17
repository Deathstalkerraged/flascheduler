use std::sync::Arc;
use uuid::Uuid;
use common::repository::psql_repo::TaskRepository;
use common::task::Task;
#[derive(Clone)]
pub struct TaskService{
    repo: Arc<TaskRepository>
}

impl TaskService {
    pub fn new(repo: TaskRepository) -> Self {
        Self {
           repo:  Arc::new(repo),
        }
    }

    pub async fn add_task(&self, task: &Task) -> Result<(), String> {
        self.repo.insert(task).await.map_err(|e| e.to_string())
    }

    pub async fn get_task(&self, event_id: Uuid) -> Result<Option<Task>, String> {
        self.repo.get_by_event_id(event_id).await.map_err(|e| {e.to_string()})
    }
}