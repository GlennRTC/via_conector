use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct ConnectorSecret {
    pub id: Uuid,
    pub connector_id: Option<Uuid>,
    pub key_name: String,
    pub encrypted_value: String,
    pub created_at: Option<DateTime<Utc>>,
}
