use crate::{ConnectorConfig, ConnectorError, MessagePayload, PipelineContext};

#[async_trait::async_trait]
pub trait Connector: Send + Sync {
    fn connector_type(&self) -> &'static str;
    fn config_schema(&self) -> serde_json::Value;
    fn output_schema(&self) -> Option<serde_json::Value>;
    async fn validate(&self, config: &ConnectorConfig) -> Result<(), ConnectorError>;
    async fn process(
        &self,
        config: &ConnectorConfig,
        input: Option<MessagePayload>,
        ctx: &PipelineContext,
    ) -> Result<Option<MessagePayload>, ConnectorError>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    struct MockConnector;

    #[async_trait::async_trait]
    impl Connector for MockConnector {
        fn connector_type(&self) -> &'static str {
            "mock"
        }

        fn config_schema(&self) -> serde_json::Value {
            json!({})
        }

        fn output_schema(&self) -> Option<serde_json::Value> {
            None
        }

        async fn validate(&self, _config: &ConnectorConfig) -> Result<(), ConnectorError> {
            Ok(())
        }

        async fn process(
            &self,
            _config: &ConnectorConfig,
            input: Option<MessagePayload>,
            _ctx: &PipelineContext,
        ) -> Result<Option<MessagePayload>, ConnectorError> {
            Ok(input)
        }
    }

    fn _assert_object_safe(_: Box<dyn Connector>) {}

    #[tokio::test]
    async fn mock_connector_implements_trait() {
        let connector: Box<dyn Connector> = Box::new(MockConnector);
        assert_eq!(connector.connector_type(), "mock");
    }
}
