/// Errors produced by the `hl7-mllp` crate.
#[derive(Debug, thiserror::Error)]
pub enum MllpError {
    /// Underlying TCP I/O error.
    #[error(transparent)]
    Io(#[from] std::io::Error),

    /// Received bytes that do not begin with the MLLP start-of-block byte (`VT`, `0x0B`).
    #[error("invalid MLLP frame: expected VT (0x0B) as first byte")]
    InvalidFrame,

    /// The TCP connection was closed by the remote peer in the middle of an incomplete frame.
    #[error("connection reset mid-frame")]
    ConnectionReset,

    /// The decoded frame payload exceeds the configured `max_frame_size`.
    #[error("frame size {size} bytes exceeds maximum {max} bytes")]
    FrameTooLarge { size: usize, max: usize },
}
