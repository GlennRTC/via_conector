use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct MessageLog {
    pub id: Uuid,
    pub pipeline_id: Uuid,
    pub message_id: Uuid,
    pub source_connector: Option<String>,
    pub dest_connector: Option<String>,
    pub status: String,
    pub error_details: Option<String>,
    pub processing_ms: Option<i32>,
    pub payload_hash: Option<String>,
    pub logged_at: Option<DateTime<Utc>>,
}
