use crate::utils::normalize_ts;
use uuid::{Uuid};
use serde::{Serialize, Deserialize};
#[derive(Deserialize, Serialize, Debug)]
pub struct Task{
    pub event_id: Uuid,
    pub payload: String,
    pub event_type: String,
    pub timestamp: i64,
    pub status: String,
}

impl Task {
    pub fn new(payload: String, event_type: String, timestamp: i64) -> Task {
        Task{
            event_id: Uuid::new_v4(),
            payload,
            event_type,
            timestamp: normalize_ts(timestamp),
            status: "scheduled".to_string(),
        }
    }
}