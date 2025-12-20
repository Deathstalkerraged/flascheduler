use crate::utils::get_scheduled_time;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
#[derive(Deserialize, Serialize, Debug)]
pub struct Task {
    pub event_id: Uuid,
    pub payload: String,
    pub event_type: String,
    pub timestamp: i64,
    pub status: String,
}

pub static SCHEDULED_STATE: &str = "scheduled";
pub static COMPLETED_STATE: &str = "completed";

impl Task {
    pub fn new(payload: String, event_type: String, timestamp: i64) -> Task {
        Task {
            event_id: Uuid::new_v4(),
            payload,
            event_type,
            timestamp: get_scheduled_time(timestamp),
            status: SCHEDULED_STATE.to_string(),
        }
    }
}
