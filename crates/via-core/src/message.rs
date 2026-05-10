use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageMetadata {
    pub source_protocol: String,
    pub original_message_type: Option<String>,
    pub processing_steps: Vec<String>,
    pub tags: HashMap<String, String>,
}

impl MessageMetadata {
    pub fn new(source_protocol: impl Into<String>) -> Self {
        Self {
            source_protocol: source_protocol.into(),
            original_message_type: None,
            processing_steps: Vec::new(),
            tags: HashMap::new(),
        }
    }

    pub fn with_message_type(mut self, t: impl Into<String>) -> Self {
        self.original_message_type = Some(t.into());
        self
    }

    pub fn add_step(&mut self, step: impl Into<String>) {
        self.processing_steps.push(step.into());
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessagePayload {
    pub message_id: Uuid,
    pub pipeline_id: Uuid,
    pub source_connector: String,
    pub ingested_at: DateTime<Utc>,
    pub payload: serde_json::Value,
    pub metadata: MessageMetadata,
}

impl MessagePayload {
    pub fn new(
        pipeline_id: Uuid,
        source_connector: impl Into<String>,
        payload: serde_json::Value,
        metadata: MessageMetadata,
    ) -> Self {
        Self {
            message_id: Uuid::new_v4(),
            pipeline_id,
            source_connector: source_connector.into(),
            ingested_at: Utc::now(),
            payload,
            metadata,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn payload_new_generates_unique_ids() {
        let pid = Uuid::new_v4();
        let meta = MessageMetadata::new("HL7v2");
        let a = MessagePayload::new(pid, "conn-a", json!({}), meta.clone());
        let b = MessagePayload::new(pid, "conn-a", json!({}), meta);
        assert_ne!(a.message_id, b.message_id);
    }

    #[test]
    fn metadata_add_step() {
        let mut meta = MessageMetadata::new("HL7v2");
        meta.add_step("parse");
        meta.add_step("transform");
        assert_eq!(meta.processing_steps, vec!["parse", "transform"]);
    }
}
