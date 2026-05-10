use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct PipelineContext {
    pub pipeline_id: Uuid,
    pub execution_id: Uuid,
}

impl PipelineContext {
    pub fn new(pipeline_id: Uuid) -> Self {
        Self {
            pipeline_id,
            execution_id: Uuid::new_v4(),
        }
    }
}
