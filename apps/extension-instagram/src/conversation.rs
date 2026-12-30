use af_protocol::{DesktopReply, ExtensionCommand, Hello, ProtocolErrorCode, ProtocolMessage};

use crate::status::DesktopState;

/// How often `Conversation::tick` has to be called. The app must answer
/// within one tick.
pub const TICK_MS: i32 = 5_000;
/// The app closes connections that stay silent for 60 seconds.
const HEARTBEAT_TICKS: u32 = 4;
const SOURCE_ID: &str = "instagram";

/// What to do with the connection after an event.
#[derive(Debug, PartialEq)]
pub enum Step {
    Wait,
    Send(ProtocolMessage),
    /// Close the connection. The state says why.
    Close(DesktopState),
}

/// One connection to the desktop app, from the greeting to its end.
#[derive(Default)]
pub struct Conversation {
    /// Set once the app has answered the greeting.
    app_version: Option<String>,
    answered: bool,
    quiet_ticks: u32,
}

impl Conversation {
    pub fn greeting(extension_version: String) -> ProtocolMessage {
        ExtensionCommand::Hello(Hello {
            extension_version,
            source_id: SOURCE_ID.to_string(),
            capabilities: Vec::new(),
        })
        .into()
    }

    /// `None` until the app has answered.
    pub fn state(&self) -> Option<DesktopState> {
        let app_version = self.app_version.clone()?;
        Some(DesktopState::Connected { app_version })
    }

    pub fn receive(&mut self, json: &str) -> Step {
        self.answered = true;
        let reply = ProtocolMessage::from_json(json).and_then(DesktopReply::try_from);
        match reply {
            Ok(DesktopReply::Welcome(welcome)) => {
                self.app_version = Some(welcome.app_version);
                Step::Wait
            }
            Ok(DesktopReply::HeartbeatAck) => Step::Wait,
            Ok(DesktopReply::Error(error)) | Err(error) => Step::Close(match error.code {
                ProtocolErrorCode::AppUnavailable => DesktopState::AppNotRunning,
                ProtocolErrorCode::Unsupported => DesktopState::Incompatible,
                _ => DesktopState::Failed,
            }),
        }
    }

    pub fn tick(&mut self) -> Step {
        if !self.answered {
            return Step::Close(DesktopState::Failed);
        }
        self.quiet_ticks += 1;
        if self.quiet_ticks < HEARTBEAT_TICKS {
            return Step::Wait;
        }
        self.quiet_ticks = 0;
        self.answered = false;
        Step::Send(ExtensionCommand::Heartbeat.into())
    }

    /// The other side has closed the connection.
    pub fn closed(&self, reason: &str) -> DesktopState {
        // Chrome offers no error codes, only these English messages.
        let reason = reason.to_lowercase();
        if reason.contains("not found") || reason.contains("forbidden") {
            DesktopState::NotSetUp
        } else if self.app_version.is_some() {
            DesktopState::AppNotRunning
        } else {
            DesktopState::Failed
        }
    }
}

#[cfg(test)]
mod tests {
    use af_protocol::{ProtocolError, Welcome};
    use serde_json::json;

    use super::*;

    fn receive(conversation: &mut Conversation, reply: DesktopReply) -> Step {
        let json = serde_json::to_string(&ProtocolMessage::from(reply)).unwrap();
        conversation.receive(&json)
    }

    fn connected() -> Conversation {
        let mut conversation = Conversation::default();
        assert_eq!(conversation.state(), None);
        let welcome = DesktopReply::Welcome(Welcome {
            app_version: "2.0.0".to_string(),
            capabilities: vec![],
        });
        assert_eq!(receive(&mut conversation, welcome), Step::Wait);
        let app_version = "2.0.0".to_string();
        assert_eq!(
            conversation.state(),
            Some(DesktopState::Connected { app_version })
        );
        conversation
    }

    #[test]
    fn stays_connected_while_heartbeats_are_answered() {
        let mut conversation = connected();
        for _ in 0..3 {
            for _ in 1..HEARTBEAT_TICKS {
                assert_eq!(conversation.tick(), Step::Wait);
            }
            assert_eq!(
                conversation.tick(),
                Step::Send(ExtensionCommand::Heartbeat.into())
            );
            assert_eq!(
                receive(&mut conversation, DesktopReply::HeartbeatAck),
                Step::Wait
            );
        }
        for _ in 0..HEARTBEAT_TICKS {
            conversation.tick();
        }
        assert_eq!(conversation.tick(), Step::Close(DesktopState::Failed));
    }

    #[test]
    fn gives_up_when_the_greeting_is_not_answered() {
        let step = Conversation::default().tick();
        assert_eq!(step, Step::Close(DesktopState::Failed));
    }

    #[test]
    fn explains_why_the_app_refused() {
        for (code, state) in [
            (
                ProtocolErrorCode::AppUnavailable,
                DesktopState::AppNotRunning,
            ),
            (ProtocolErrorCode::Unsupported, DesktopState::Incompatible),
            (ProtocolErrorCode::Unauthorized, DesktopState::Failed),
        ] {
            let message = String::new();
            let error = DesktopReply::Error(ProtocolError { code, message });
            let step = receive(&mut Conversation::default(), error);
            assert_eq!(step, Step::Close(state));
        }
    }

    #[test]
    fn closes_the_connection_after_unexpected_messages() {
        for (json, state) in [
            (
                json!({ "version": 2, "type": "welcome", "payload": {} }),
                DesktopState::Incompatible,
            ),
            (
                json!({ "version": 1, "type": "nonsense", "payload": null }),
                DesktopState::Failed,
            ),
            (json!("text"), DesktopState::Failed),
        ] {
            let step = Conversation::default().receive(&json.to_string());
            assert_eq!(step, Step::Close(state), "{json}");
        }
    }

    #[test]
    fn tells_a_missing_host_from_a_closed_app() {
        let missing = "Specified native messaging host not found.";
        let conversation = Conversation::default();
        assert_eq!(conversation.closed(missing), DesktopState::NotSetUp);
        assert_eq!(conversation.closed(""), DesktopState::Failed);
        assert_eq!(connected().closed(""), DesktopState::AppNotRunning);
    }
}
