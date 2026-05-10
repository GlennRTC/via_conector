use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct ConnectorConfig {
    pub id: Uuid,
    pub pipeline_id: Option<Uuid>,
    pub node_id: String,
    pub connector_type: String,
    pub config: serde_json::Value,
    pub position_x: Option<f64>,
    pub position_y: Option<f64>,
    pub created_at: Option<DateTime<Utc>>,
}
