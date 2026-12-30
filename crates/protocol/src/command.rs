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

fn invalid(message: impl ToString) -> ProtocolError {
    ProtocolError {
        code: ProtocolErrorCode::Validation,
        message: message.to_string(),
    }
}

impl From<ExtensionCommand> for ProtocolMessage {
    fn from(command: ExtensionCommand) -> Self {
        match command {
            ExtensionCommand::Hello(hello) => Self::new(
                "hello",
                serde_json::to_value(hello).expect("contains only strings and lists"),
            ),
            ExtensionCommand::Heartbeat => Self::new("heartbeat", Value::Null),
        }
    }
}

impl TryFrom<ProtocolMessage> for ExtensionCommand {
    type Error = ProtocolError;

    fn try_from(message: ProtocolMessage) -> Result<Self, Self::Error> {
        match message.message_type.as_str() {
            "hello" => serde_json::from_value(message.payload)
                .map(Self::Hello)
                .map_err(invalid),
            "heartbeat" if message.payload.is_null() => Ok(Self::Heartbeat),
            "heartbeat" => Err(invalid("heartbeat has no payload")),
            _ => Err(invalid("unknown command")),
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

impl TryFrom<ProtocolMessage> for DesktopReply {
    type Error = ProtocolError;

    fn try_from(message: ProtocolMessage) -> Result<Self, ProtocolError> {
        let payload = message.payload;
        match message.message_type.as_str() {
            "welcome" => serde_json::from_value(payload)
                .map(Self::Welcome)
                .map_err(invalid),
            "error" => serde_json::from_value(payload)
                .map(Self::Error)
                .map_err(invalid),
            "heartbeat.ack" if payload.is_null() => Ok(Self::HeartbeatAck),
            _ => Err(invalid("unknown reply")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURES: &str = include_str!("../fixtures/connection.json");

    fn fixtures(name: &str) -> Vec<Value> {
        let fixtures: Value = serde_json::from_str(FIXTURES).unwrap();
        fixtures[name].as_array().unwrap().clone()
    }

    fn parse<T: TryFrom<ProtocolMessage, Error = ProtocolError>>(
        wire: &Value,
    ) -> Result<T, ProtocolError> {
        ProtocolMessage::from_json(&wire.to_string())?.try_into()
    }

    /// Writing and reading must both match the fixture.
    fn assert_wire<T>(messages: Vec<T>, name: &str)
    where
        T: TryFrom<ProtocolMessage, Error = ProtocolError>
            + Into<ProtocolMessage>
            + Clone
            + PartialEq
            + std::fmt::Debug,
    {
        let wire = fixtures(name);
        assert_eq!(wire.len(), messages.len());
        for (wire, message) in wire.iter().zip(messages) {
            assert_eq!(parse(wire), Ok(message.clone()));
            assert_eq!(&serde_json::to_value(message.into()).unwrap(), wire);
        }
    }

    #[test]
    fn commands_match_the_wire_format() {
        let hello = Hello {
            extension_version: "0.1.0".to_string(),
            source_id: "dummy".to_string(),
            capabilities: vec![],
        };
        assert_wire(
            vec![ExtensionCommand::Hello(hello), ExtensionCommand::Heartbeat],
            "commands",
        );
    }

    #[test]
    fn replies_match_the_wire_format() {
        let replies = vec![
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
        assert_wire(replies, "replies");
    }

    #[test]
    fn rejects_everything_that_is_not_listed() {
        for wire in fixtures("rejectedCommands") {
            let error = parse::<ExtensionCommand>(&wire).unwrap_err();
            assert_eq!(error.code, ProtocolErrorCode::Validation, "{wire}");
        }
        for wire in fixtures("rejectedReplies") {
            let error = parse::<DesktopReply>(&wire).unwrap_err();
            assert_eq!(error.code, ProtocolErrorCode::Validation, "{wire}");
        }
    }
}
