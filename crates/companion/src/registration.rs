use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use directories::BaseDirs;
use serde_json::json;
use tempfile::NamedTempFile;
use thiserror::Error;

/// Name under which extensions open the connection.
pub const HOST_NAME: &str = "com.archiveflow.companion";

#[derive(Debug, Error)]
pub enum RegistrationError {
    #[error("no supported browser was found")]
    NoBrowser,
    #[error("the native host is missing next to the app")]
    MissingHost,
    #[error("the browser configuration could not be written")]
    Io(#[from] io::Error),
}

/// The configuration folder of an installed Chromium browser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowserProfile {
    pub name: &'static str,
    pub directory: PathBuf,
}

/// Chromium browsers the current user has started before. Always empty on
/// Windows, where the installer registers the host in the registry.
pub fn installed_browsers() -> Vec<BrowserProfile> {
    let Some(directories) = BaseDirs::new() else {
        return Vec::new();
    };
    candidates()
        .iter()
        .map(|&(name, folder)| BrowserProfile {
            name,
            directory: directories.config_dir().join(folder),
        })
        .filter(|browser| browser.directory.is_dir())
        .collect()
}

fn candidates() -> &'static [(&'static str, &'static str)] {
    if cfg!(target_os = "linux") {
        &[
            ("Chrome", "google-chrome"),
            ("Chromium", "chromium"),
            ("Brave", "BraveSoftware/Brave-Browser"),
            ("Edge", "microsoft-edge"),
            ("Vivaldi", "vivaldi"),
        ]
    } else if cfg!(target_os = "macos") {
        &[
            ("Chrome", "Google/Chrome"),
            ("Chromium", "Chromium"),
            ("Brave", "BraveSoftware/Brave-Browser"),
            ("Edge", "Microsoft Edge"),
            ("Vivaldi", "Vivaldi"),
        ]
    } else {
        &[]
    }
}

/// Allows the given extensions to start `host` in every given browser. Only
/// writes the one file that belongs to ArchiveFlow.
pub fn register_host(
    browsers: &[BrowserProfile],
    host: &Path,
    extension_ids: &[&str],
) -> Result<(), RegistrationError> {
    if browsers.is_empty() {
        return Err(RegistrationError::NoBrowser);
    }
    if !host.is_file() {
        return Err(RegistrationError::MissingHost);
    }
    let origins: Vec<_> = extension_ids
        .iter()
        .map(|id| format!("chrome-extension://{id}/"))
        .collect();
    let manifest = json!({
        "name": HOST_NAME,
        "description": "Connects browser extensions to ArchiveFlow Desktop",
        "path": host.canonicalize()?,
        "type": "stdio",
        "allowed_origins": origins,
    });
    for browser in browsers {
        let directory = browser.directory.join("NativeMessagingHosts");
        fs::create_dir_all(&directory)?;
        let mut file = NamedTempFile::new_in(&directory)?;
        file.write_all(format!("{manifest:#}\n").as_bytes())?;
        file.persist(directory.join(format!("{HOST_NAME}.json")))
            .map_err(|error| error.error)?;
    }
    Ok(())
}
