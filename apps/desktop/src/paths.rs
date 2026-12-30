use std::path::{Path, PathBuf};

use af_companion::Endpoint;
use directories::ProjectDirs;
use thiserror::Error;

#[derive(Debug, Error)]
#[error("Der Benutzerordner wurde nicht gefunden")]
pub struct NoHomeDirectory;

/// Where the app keeps its own files. Archived media live elsewhere.
#[derive(Debug, Clone)]
pub struct AppPaths {
    pub settings: PathBuf,
    pub database: PathBuf,
    pub log: PathBuf,
    pub companion: Endpoint,
}

impl AppPaths {
    /// The usual folders of the operating system.
    pub fn for_user() -> Result<Self, NoHomeDirectory> {
        let directories =
            ProjectDirs::from("com", "archiveflow", "ArchiveFlow").ok_or(NoHomeDirectory)?;
        Ok(Self::new(
            directories.config_dir(),
            directories.data_local_dir(),
        ))
    }

    pub fn new(config: &Path, data: &Path) -> Self {
        Self {
            settings: config.join("settings.json"),
            database: data.join("archive.db"),
            companion: Endpoint::new(data.join("companion")),
            log: data.join("logs/archiveflow.log"),
        }
    }
}
