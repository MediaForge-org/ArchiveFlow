use serde::{Deserialize, Serialize};

/// State of the connection to the desktop app.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DesktopState {
    Connected {
        app_version: String,
    },
    AppNotRunning,
    /// The browser does not know the native host.
    NotSetUp,
    Incompatible,
    Failed,
}

impl DesktopState {
    /// Tells the user what to do next.
    pub fn describe(&self) -> String {
        match self {
            Self::Connected { app_version } => format!("Verbunden (Version {app_version})"),
            Self::AppNotRunning => {
                "Nicht gestartet. Öffne ArchiveFlow und aktualisiere den Status.".to_string()
            }
            Self::NotSetUp => "Nicht eingerichtet. Öffne in ArchiveFlow die Einstellungen und \
                               wähle „Browser einrichten“."
                .to_string(),
            Self::Incompatible => "Die Versionen passen nicht zusammen. Aktualisiere ArchiveFlow \
                                   und die Erweiterung."
                .to_string(),
            Self::Failed => "Verbindung fehlgeschlagen. Starte ArchiveFlow neu und aktualisiere \
                             den Status."
                .to_string(),
        }
    }
}

/// The only question the pages ask the service worker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Request {
    Status,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionStatus {
    pub version: String,
    pub desktop: DesktopState,
    pub last_page: Option<String>,
}
