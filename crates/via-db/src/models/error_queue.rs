use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct ErrorQueueItem {
    pub id: Uuid,
    pub pipeline_id: Option<Uuid>,
    pub message_id: Uuid,
    pub error_type: String,
    pub error_msg: Option<String>,
    pub payload: Option<serde_json::Value>,
    pub retry_count: Option<i32>,
    pub max_retries: Option<i32>,
    pub next_retry: Option<DateTime<Utc>>,
    pub created_at: Option<DateTime<Utc>>,
}
