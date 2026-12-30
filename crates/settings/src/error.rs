use thiserror::Error;

#[derive(Debug, Error)]
pub enum SettingsError {
    #[error("the settings file could not be read or written")]
    Io(#[from] std::io::Error),
    #[error("the settings are not valid JSON of the expected shape")]
    Malformed(#[source] serde_json::Error),
    #[error("the settings were created by a newer version of ArchiveFlow")]
    NewerVersion,
    #[error("the setting \"{0}\" is out of range")]
    OutOfRange(&'static str),
}
