use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ProtocolErrorCode {
    /// The desktop app is not running.
    AppUnavailable,
    Internal,
    Timeout,
    Unauthorized,
    Unsupported,
    Validation,
}

/// Stable error DTO, so neither side has to parse message text.
#[derive(Debug, Clone, PartialEq, Eq, Error, Serialize, Deserialize)]
#[error("{message}")]
pub struct ProtocolError {
    pub code: ProtocolErrorCode,
    pub message: String,
}
