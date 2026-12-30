use std::io;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use af_diagnostics::{LogEvent, Logger, Severity, Subsystem};
use af_protocol::{
    read_frame, write_frame, DesktopReply, ExtensionCommand, Hello, ProtocolError,
    ProtocolErrorCode, ProtocolMessage, Welcome,
};
use interprocess::local_socket::{prelude::*, Listener, ListenerOptions, Stream};
use thiserror::Error;

use crate::Endpoint;

/// Time to send the token.
const AUTHENTICATION_TIMEOUT: Duration = Duration::from_secs(5);
/// Extensions send a heartbeat every 20 seconds.
const SILENCE_TIMEOUT: Duration = Duration::from_secs(60);
const SEND_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_CONNECTIONS: usize = 8;

#[derive(Debug, Error)]
pub enum ServerError {
    #[error("another instance of ArchiveFlow is already running")]
    AlreadyRunning,
    #[error("the local socket could not be opened")]
    Io(#[from] io::Error),
}

/// A state change of one connection. Several extensions may be connected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectionEvent {
    /// Unique while the app runs.
    pub connection: u64,
    pub state: ConnectionState,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionState {
    Connected(Hello),
    /// An extension with another protocol version was turned away.
    Incompatible,
    Disconnected,
}

type OnEvent = Arc<dyn Fn(ConnectionEvent) + Send + Sync>;

/// Accepts connections of native hosts until the process ends.
pub struct CompanionServer;

impl CompanionServer {
    /// `on_event` is called from worker threads.
    pub fn start(
        endpoint: &Endpoint,
        app_version: &str,
        logger: Logger,
        on_event: impl Fn(ConnectionEvent) + Send + Sync + 'static,
    ) -> Result<(), ServerError> {
        endpoint.prepare()?;
        // A socket file left behind by a crash does not accept connections.
        if endpoint.connect().is_ok() {
            return Err(ServerError::AlreadyRunning);
        }
        let listener = ListenerOptions::new()
            .name(endpoint.socket_name()?)
            .try_overwrite(true)
            .create_sync()?;
        let session = Session {
            token: endpoint.create_token()?.into(),
            app_version: app_version.into(),
            logger,
            connection: 0,
            on_event: Arc::new(on_event),
        };
        thread::Builder::new()
            .name("companion-server".to_string())
            .spawn(move || accept(&listener, &session))?;
        Ok(())
    }
}

fn accept(listener: &Listener, session: &Session) {
    static NEXT_CONNECTION: AtomicU64 = AtomicU64::new(1);
    let open = Arc::new(AtomicUsize::new(0));
    for stream in listener.incoming().flatten() {
        if open.load(Ordering::SeqCst) >= MAX_CONNECTIONS {
            continue;
        }
        open.fetch_add(1, Ordering::SeqCst);
        let open = Arc::clone(&open);
        let session = Session {
            connection: NEXT_CONNECTION.fetch_add(1, Ordering::Relaxed),
            ..session.clone()
        };
        thread::spawn(move || {
            session.serve(&stream);
            open.fetch_sub(1, Ordering::SeqCst);
        });
    }
}

#[derive(Clone)]
struct Session {
    token: Arc<str>,
    app_version: Arc<str>,
    logger: Logger,
    connection: u64,
    on_event: OnEvent,
}

impl Session {
    fn report(&self, state: ConnectionState) {
        (self.on_event)(ConnectionEvent {
            connection: self.connection,
            state,
        });
    }

    fn serve(&self, stream: &Stream) {
        let mut connected = false;
        if let Err(error) = self.converse(stream, &mut connected) {
            self.logger.log(
                LogEvent::new(Severity::Info, Subsystem::Companion, "connection ended")
                    .with_field("reason", error.to_string()),
            );
        }
        if connected {
            self.report(ConnectionState::Disconnected);
        }
    }

    fn converse(&self, mut stream: &Stream, connected: &mut bool) -> io::Result<()> {
        stream.set_send_timeout(Some(SEND_TIMEOUT))?;
        stream.set_recv_timeout(Some(AUTHENTICATION_TIMEOUT))?;
        let token = read_frame(&mut stream)?.unwrap_or_default();
        if !equal_in_constant_time(&token, self.token.as_bytes()) {
            self.logger.log(LogEvent::new(
                Severity::Warning,
                Subsystem::Companion,
                "connection without valid token rejected",
            ));
            return reply_error(stream, ProtocolErrorCode::Unauthorized, "invalid token");
        }

        stream.set_recv_timeout(Some(SILENCE_TIMEOUT))?;
        while let Some(frame) = read_frame(&mut stream)? {
            let command = String::from_utf8(frame)
                .map_err(|_| ProtocolError {
                    code: ProtocolErrorCode::Validation,
                    message: "message is not UTF-8".to_string(),
                })
                .and_then(|json| ProtocolMessage::from_json(&json))
                .and_then(ExtensionCommand::try_from);
            match command {
                Ok(ExtensionCommand::Hello(hello)) => {
                    *connected = true;
                    self.report(ConnectionState::Connected(hello));
                    let welcome = Welcome {
                        app_version: self.app_version.to_string(),
                        capabilities: Vec::new(),
                    };
                    reply(stream, DesktopReply::Welcome(welcome))?;
                }
                Ok(ExtensionCommand::Heartbeat) if *connected => {
                    reply(stream, DesktopReply::HeartbeatAck)?;
                }
                Ok(ExtensionCommand::Heartbeat) => {
                    return reply_error(stream, ProtocolErrorCode::Validation, "hello expected");
                }
                Err(error) => {
                    if error.code == ProtocolErrorCode::Unsupported {
                        self.report(ConnectionState::Incompatible);
                    }
                    return reply(stream, DesktopReply::Error(error));
                }
            }
        }
        Ok(())
    }
}

fn reply(mut stream: &Stream, reply: DesktopReply) -> io::Result<()> {
    let json = serde_json::to_vec(&ProtocolMessage::from(reply))?;
    write_frame(&mut stream, &json)
}

fn reply_error(stream: &Stream, code: ProtocolErrorCode, message: &str) -> io::Result<()> {
    let message = message.to_string();
    reply(stream, DesktopReply::Error(ProtocolError { code, message }))
}

fn equal_in_constant_time(left: &[u8], right: &[u8]) -> bool {
    left.len() == right.len()
        && left
            .iter()
            .zip(right)
            .fold(0, |difference, (left, right)| difference | (left ^ right))
            == 0
}
