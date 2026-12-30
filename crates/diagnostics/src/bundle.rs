use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, BufWriter, ErrorKind, Write};
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde::Serialize;
use thiserror::Error;

use crate::{LogEvent, Redactor};

#[derive(Debug, Error)]
pub enum BundleError {
    #[error("the diagnostics bundle could not be written")]
    Io(#[from] io::Error),
    #[error("the diagnostics bundle could not be encoded")]
    Encoding(#[from] serde_json::Error),
}

/// Head of a bundle. Contains no names, paths or ids.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BundleInfo {
    pub created_at: Timestamp,
    pub app_version: String,
    pub operating_system: String,
    pub architecture: String,
}

impl BundleInfo {
    pub fn new(app_version: &str) -> Self {
        Self {
            created_at: Timestamp::now(),
            app_version: app_version.to_string(),
            operating_system: std::env::consts::OS.to_string(),
            architecture: std::env::consts::ARCH.to_string(),
        }
    }
}

/// Writes a JSON Lines file: first the `info`, then all events, oldest first.
/// `log_files` are given newest first and may be missing. Everything is
/// redacted again, now always including paths. Unreadable lines are skipped.
pub fn write_bundle(
    target: &Path,
    info: &BundleInfo,
    log_files: &[PathBuf],
) -> Result<(), BundleError> {
    let redactor = Redactor { redact_paths: true };
    if let Some(directory) = target.parent() {
        fs::create_dir_all(directory)?;
    }
    let mut output = BufWriter::new(File::create(target)?);
    writeln!(output, "{}", serde_json::to_string(info)?)?;
    for path in log_files.iter().rev() {
        let file = match File::open(path) {
            Ok(file) => file,
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => return Err(error.into()),
        };
        for line in BufReader::new(file).split(b'\n') {
            if let Ok(event) = serde_json::from_slice::<LogEvent>(&line?) {
                writeln!(
                    output,
                    "{}",
                    serde_json::to_string(&redactor.redact(event))?
                )?;
            }
        }
    }
    output.flush()?;
    Ok(())
}
