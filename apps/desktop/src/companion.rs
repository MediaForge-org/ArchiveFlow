//! Connection to the browser extensions as the UI sees it.

use std::collections::BTreeMap;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;

use af_companion::{
    installed_browsers, register_host, CompanionServer, ConnectionEvent, ConnectionState, Endpoint,
    RegistrationError, ServerError,
};
use af_diagnostics::{LogEvent, Logger, Severity, Subsystem};
use eframe::egui;

use crate::sources::EXTENSION_IDS;
use crate::ui::Status;

const HOST_FILE: &str = if cfg!(windows) {
    "archiveflow-host.exe"
} else {
    "archiveflow-host"
};

enum Event {
    Connection(ConnectionEvent),
    ServerFailed(ServerError),
    Registered(Result<Vec<&'static str>, RegistrationError>),
}

/// Result of the setup, to be shown to the user.
pub type SetupNotice = Result<String, String>;

pub struct Companion {
    ctx: egui::Context,
    sender: Sender<Event>,
    events: Receiver<Event>,
    /// Source ids of the connected extensions by connection.
    connected: BTreeMap<u64, String>,
    incompatible: bool,
    server_error: Option<&'static str>,
    pub setting_up: bool,
}

impl Companion {
    pub fn start(ctx: egui::Context, endpoint: Endpoint, logger: Logger) -> Self {
        let (sender, events) = channel();
        let (events_of_server, repaint) = (sender.clone(), ctx.clone());
        thread::spawn(move || {
            let on_event = {
                let (sender, ctx) = (events_of_server.clone(), repaint.clone());
                move |event| {
                    // Sending fails only while the app is closing.
                    let _ = sender.send(Event::Connection(event));
                    ctx.request_repaint();
                }
            };
            let version = env!("CARGO_PKG_VERSION");
            if let Err(error) = CompanionServer::start(&endpoint, version, logger.clone(), on_event)
            {
                logger.log(
                    LogEvent::new(
                        Severity::Error,
                        Subsystem::Companion,
                        "companion server did not start",
                    )
                    .with_field("reason", error.to_string()),
                );
                let _ = events_of_server.send(Event::ServerFailed(error));
                repaint.request_repaint();
            }
        });
        Self {
            ctx,
            sender,
            events,
            connected: BTreeMap::new(),
            incompatible: false,
            server_error: None,
            setting_up: false,
        }
    }

    /// Allows the installed browsers to start the native host. Changes their
    /// configuration, so call it only when the user asks for it.
    pub fn set_up_browsers(&mut self) {
        self.setting_up = true;
        let (sender, ctx) = (self.sender.clone(), self.ctx.clone());
        thread::spawn(move || {
            let _ = sender.send(Event::Registered(register()));
            ctx.request_repaint();
        });
    }

    /// Applies finished work. Call once per frame.
    pub fn poll(&mut self) -> Option<SetupNotice> {
        while let Ok(event) = self.events.try_recv() {
            match event {
                Event::Connection(event) => self.apply(event),
                Event::ServerFailed(ServerError::AlreadyRunning) => {
                    self.server_error = Some("ArchiveFlow läuft bereits in einem anderen Fenster");
                }
                Event::ServerFailed(ServerError::Io(_)) => {
                    self.server_error = Some("Verbindung zur Erweiterung nicht möglich");
                }
                Event::Registered(result) => {
                    self.setting_up = false;
                    return Some(setup_notice(result));
                }
            }
        }
        None
    }

    fn apply(&mut self, event: ConnectionEvent) {
        match event.state {
            ConnectionState::Connected(hello) => {
                self.incompatible = false;
                self.connected.insert(event.connection, hello.source_id);
            }
            ConnectionState::Incompatible => self.incompatible = true,
            ConnectionState::Disconnected => {
                self.connected.remove(&event.connection);
            }
        }
    }

    pub fn status(&self) -> (Status, &'static str) {
        if let Some(error) = self.server_error {
            (Status::Error, error)
        } else if !self.connected.is_empty() {
            (Status::Success, "Erweiterung verbunden")
        } else if self.incompatible {
            (
                Status::Warning,
                "Erweiterung passt nicht zu dieser App-Version",
            )
        } else {
            (Status::Neutral, "Erweiterung nicht verbunden")
        }
    }
}

fn register() -> Result<Vec<&'static str>, RegistrationError> {
    let browsers = installed_browsers();
    let host = std::env::current_exe()?.with_file_name(HOST_FILE);
    register_host(&browsers, &host, &EXTENSION_IDS)?;
    Ok(browsers.iter().map(|browser| browser.name).collect())
}

fn setup_notice(result: Result<Vec<&'static str>, RegistrationError>) -> SetupNotice {
    match result {
        Ok(names) => Ok(format!("Eingerichtet für {}", names.join(", "))),
        Err(RegistrationError::NoBrowser) => {
            Err("Es wurde kein unterstützter Browser gefunden.".to_string())
        }
        Err(RegistrationError::MissingHost) => {
            Err(format!("Das Programm {HOST_FILE} fehlt neben der App."))
        }
        Err(RegistrationError::Io(_)) => {
            Err("Die Browser-Konfiguration konnte nicht geschrieben werden.".to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use af_companion::ConnectionState::{Connected, Disconnected, Incompatible};
    use af_diagnostics::Logger;
    use af_protocol::Hello;

    use super::*;

    #[test]
    fn stays_connected_until_the_last_extension_leaves() {
        let directory = tempfile::tempdir().unwrap();
        let endpoint = Endpoint::new(directory.path().to_owned());
        let mut companion =
            Companion::start(egui::Context::default(), endpoint, Logger::disabled());
        let connected = || {
            Connected(Hello {
                extension_version: "0.1.0".to_string(),
                source_id: "dummy".to_string(),
                capabilities: vec![],
            })
        };
        for (connection, state, expected) in [
            (1, Incompatible, Status::Warning),
            (2, connected(), Status::Success),
            (3, connected(), Status::Success),
            (2, Disconnected, Status::Success),
            (3, Disconnected, Status::Neutral),
        ] {
            companion.apply(ConnectionEvent { connection, state });
            assert_eq!(companion.status().0, expected);
        }
    }
}
