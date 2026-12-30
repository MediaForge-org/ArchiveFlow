use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{ProtocolError, ProtocolErrorCode};

pub const PROTOCOL_VERSION: u32 = 1;

/// Versioned envelope for messages in both directions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProtocolMessage {
    version: u32,
    #[serde(rename = "type")]
    pub message_type: String,
    pub payload: Value,
}

impl ProtocolMessage {
    pub fn new(message_type: impl Into<String>, payload: Value) -> Self {
        Self {
            version: PROTOCOL_VERSION,
            message_type: message_type.into(),
            payload,
        }
    }

    /// Parses an incoming message and rejects unsupported versions.
    pub fn from_json(json: &str) -> Result<Self, ProtocolError> {
        let message: Self = serde_json::from_str(json).map_err(|error| ProtocolError {
            code: ProtocolErrorCode::Validation,
            message: error.to_string(),
        })?;
        if message.version != PROTOCOL_VERSION {
            return Err(ProtocolError {
                code: ProtocolErrorCode::Unsupported,
                message: format!("unsupported protocol version {}", message.version),
            });
        }
        Ok(message)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn matches_the_wire_format_of_the_extension() {
        let message = ProtocolMessage::new("health.ping", json!({ "at": "now" }));
        let wire = json!({ "version": 1, "type": "health.ping", "payload": { "at": "now" } });
        assert_eq!(serde_json::to_value(&message).unwrap(), wire);
        assert_eq!(ProtocolMessage::from_json(&wire.to_string()), Ok(message));
    }

    #[test]
    fn rejects_malformed_messages() {
        for json in [
            r#"{"type":"x","payload":{}}"#,
            r#"{"version":1,"payload":{}}"#,
            "null",
            "\"text\"",
            "{",
        ] {
            let error = ProtocolMessage::from_json(json).unwrap_err();
            assert_eq!(error.code, ProtocolErrorCode::Validation, "{json}");
        }
    }

    #[test]
    fn rejects_an_unsupported_version() {
        let error =
            ProtocolMessage::from_json(r#"{"version":2,"type":"x","payload":{}}"#).unwrap_err();
        assert_eq!(error.code, ProtocolErrorCode::Unsupported);
    }
}
