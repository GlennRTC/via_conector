use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectorConfig {
    pub connector_id: Uuid,
    pub connector_type: String,
    pub config: serde_json::Value,
}

impl ConnectorConfig {
    pub fn new(connector_type: impl Into<String>, config: serde_json::Value) -> Self {
        Self {
            connector_id: Uuid::new_v4(),
            connector_type: connector_type.into(),
            config,
        }
    }
}
