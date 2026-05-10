use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct PipelineEdge {
    pub id: Uuid,
    pub pipeline_id: Option<Uuid>,
    pub source_node: String,
    pub target_node: String,
    pub edge_id: String,
}
