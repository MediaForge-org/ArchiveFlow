use serde::{Deserialize, Serialize};

/// What kind of problem an error is, across all crates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorClass {
    Network,
    /// A source answered with something the adapter does not understand.
    Parser,
    Session,
    FileSystem,
    /// Stored bytes do not match their recorded hash or size.
    Integrity,
    Database,
    /// Wrong use or an unexpected state inside the app.
    Internal,
}

/// Implemented by the public error type of a crate.
pub trait Classify {
    fn class(&self) -> ErrorClass;

    /// Stable and machine-readable, for example `rate_limited`.
    fn code(&self) -> &'static str;
}
