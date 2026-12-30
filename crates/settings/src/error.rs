use af_diagnostics::{Classify, ErrorClass};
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

impl Classify for SettingsError {
    fn class(&self) -> ErrorClass {
        match self {
            Self::Io(_) => ErrorClass::FileSystem,
            Self::Malformed(_) | Self::NewerVersion => ErrorClass::Integrity,
            Self::OutOfRange(_) => ErrorClass::Internal,
        }
    }

    fn code(&self) -> &'static str {
        match self {
            Self::Io(_) => "io",
            Self::Malformed(_) => "malformed",
            Self::NewerVersion => "newer_version",
            Self::OutOfRange(_) => "out_of_range",
        }
    }
}
