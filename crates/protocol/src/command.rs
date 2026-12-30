use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{ProtocolError, ProtocolErrorCode, ProtocolMessage};

/// Introduces an extension. Must be the first message of a connection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Hello {
    pub extension_version: String,
    pub source_id: String,
    /// Protocol features of the extension, not capabilities of the source.
    pub capabilities: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Welcome {
    pub app_version: String,
    /// Protocol features of the app.
    pub capabilities: Vec<String>,
}

/// Everything an extension may ask for. There is deliberately no generic
/// command: a message that is not listed here is rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExtensionCommand {
    Hello(Hello),
    Heartbeat,
}

impl TryFrom<ProtocolMessage> for ExtensionCommand {
    type Error = ProtocolError;

    fn try_from(message: ProtocolMessage) -> Result<Self, Self::Error> {
        let invalid = |message: String| ProtocolError {
            code: ProtocolErrorCode::Validation,
            message,
        };
        match message.message_type.as_str() {
            "hello" => serde_json::from_value(message.payload)
                .map(Self::Hello)
                .map_err(|error| invalid(error.to_string())),
            "heartbeat" if message.payload.is_null() => Ok(Self::Heartbeat),
            "heartbeat" => Err(invalid("heartbeat has no payload".to_string())),
            _ => Err(invalid("unknown command".to_string())),
        }
    }
}

/// Everything the app answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DesktopReply {
    Welcome(Welcome),
    HeartbeatAck,
    Error(ProtocolError),
}

impl From<DesktopReply> for ProtocolMessage {
    fn from(reply: DesktopReply) -> Self {
        let (message_type, payload) = match reply {
            DesktopReply::Welcome(welcome) => ("welcome", serde_json::to_value(welcome)),
            DesktopReply::HeartbeatAck => ("heartbeat.ack", Ok(Value::Null)),
            DesktopReply::Error(error) => ("error", serde_json::to_value(error)),
        };
        Self::new(
            message_type,
            payload.expect("replies contain only strings and lists"),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The TypeScript side tests against the same file.
    const FIXTURES: &str = include_str!("../../../packages/protocol/fixtures/connection.json");

    fn fixtures(name: &str) -> Vec<Value> {
        let fixtures: Value = serde_json::from_str(FIXTURES).unwrap();
        fixtures[name].as_array().unwrap().clone()
    }

    fn parse(wire: &Value) -> Result<ExtensionCommand, ProtocolError> {
        ProtocolMessage::from_json(&wire.to_string())?.try_into()
    }

    #[test]
    fn reads_the_commands_of_the_extension() {
        let commands: Vec<_> = fixtures("commands").iter().map(parse).collect();
        assert_eq!(
            commands,
            [
                Ok(ExtensionCommand::Hello(Hello {
                    extension_version: "0.1.0".to_string(),
                    source_id: "dummy".to_string(),
                    capabilities: vec![],
                })),
                Ok(ExtensionCommand::Heartbeat),
            ]
        );
    }

    #[test]
    fn rejects_everything_that_is_not_listed() {
        for wire in fixtures("rejectedCommands") {
            let error = parse(&wire).unwrap_err();
            assert_eq!(error.code, ProtocolErrorCode::Validation, "{wire}");
        }
    }

    #[test]
    fn writes_the_replies_the_extension_expects() {
        let replies = [
            DesktopReply::Welcome(Welcome {
                app_version: "0.1.0".to_string(),
                capabilities: vec![],
            }),
            DesktopReply::HeartbeatAck,
            DesktopReply::Error(ProtocolError {
                code: ProtocolErrorCode::AppUnavailable,
                message: "not running".to_string(),
            }),
        ];
        let wire: Vec<_> = replies
            .into_iter()
            .map(|reply| serde_json::to_value(ProtocolMessage::from(reply)).unwrap())
            .collect();
        assert_eq!(wire, fixtures("replies"));
    }
}
