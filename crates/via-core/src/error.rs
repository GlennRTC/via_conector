/// Errors returned by [`Connector`](crate::Connector) implementations.
///
/// The executor uses the variant to decide how to handle failures —
/// e.g., `Config` errors are surfaced immediately; `Connection` errors
/// may trigger retries.
#[derive(Debug, thiserror::Error)]
pub enum ConnectorError {
    /// A configuration field is invalid or fails schema validation.
    #[error("connector config error: {0}")]
    Config(String),

    /// The connector could not establish or maintain a connection to the
    /// external system (network unreachable, auth failure, etc.).
    #[error("connection error: {0}")]
    Connection(String),

    /// An error occurred while processing a message.
    #[error("processing error: {0}")]
    Processing(String),

    /// Pre-deployment validation failed (see [`Connector::validate`](crate::Connector::validate)).
    #[error("validation error: {0}")]
    Validation(String),
}

impl ConnectorError {
    /// Creates a [`ConnectorError::Config`] from any string-like value.
    pub fn config(msg: impl Into<String>) -> Self {
        Self::Config(msg.into())
    }

    /// Creates a [`ConnectorError::Connection`] from any string-like value.
    pub fn connection(msg: impl Into<String>) -> Self {
        Self::Connection(msg.into())
    }

    /// Creates a [`ConnectorError::Processing`] from any string-like value.
    pub fn processing(msg: impl Into<String>) -> Self {
        Self::Processing(msg.into())
    }

    /// Creates a [`ConnectorError::Validation`] from any string-like value.
    pub fn validation(msg: impl Into<String>) -> Self {
        Self::Validation(msg.into())
    }
}
