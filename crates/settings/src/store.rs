use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use tempfile::NamedTempFile;

use crate::{Settings, SettingsError};

/// Settings that are always usable, plus the reason if the file was not.
#[derive(Debug)]
pub struct LoadedSettings {
    pub settings: Settings,
    pub problem: Option<SettingsError>,
}

/// Reads and writes the settings file. Calls block on the file system.
#[derive(Debug, Clone)]
pub struct SettingsStore {
    path: PathBuf,
}

impl SettingsStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// Falls back to the defaults if the file is missing or unusable. The
    /// file itself is left as it is.
    pub fn load(&self) -> LoadedSettings {
        match self.read() {
            Ok(settings) => LoadedSettings {
                settings: settings.unwrap_or_default(),
                problem: None,
            },
            Err(problem) => LoadedSettings {
                settings: Settings::default(),
                problem: Some(problem),
            },
        }
    }

    /// Replaces the file atomically, so that a crash never leaves half a
    /// file. An unusable old file is kept next to it as a backup.
    pub fn save(&self, settings: &Settings) -> Result<(), SettingsError> {
        let json = settings.to_json()?;
        let directory = self.path.parent().unwrap_or(Path::new("."));
        fs::create_dir_all(directory)?;

        let mut file = NamedTempFile::new_in(directory)?;
        file.write_all(json.as_bytes())?;
        file.as_file().sync_all()?;
        if self.read().is_err() {
            fs::rename(&self.path, self.free_backup_path())?;
        }
        file.persist(&self.path).map_err(|error| error.error)?;
        Ok(())
    }

    /// `None` if there is no file yet.
    fn read(&self) -> Result<Option<Settings>, SettingsError> {
        match fs::read_to_string(&self.path) {
            Ok(json) => Settings::from_json(&json).map(Some),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    fn free_backup_path(&self) -> PathBuf {
        (1..)
            .map(|number: u32| self.path.with_extension(format!("invalid-{number}.json")))
            .find(|path| !path.exists())
            .expect("the range is unbounded")
    }
}
