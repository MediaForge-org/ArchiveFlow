//! Local diagnostics: structured log events, one error classification and an
//! exportable bundle. Nothing here ever sends data anywhere.
//!
//! Every event passes the `Redactor` before it is written, so credentials do
//! not reach the disk even if a caller logs them by mistake.

mod bundle;
mod error_class;
mod event;
mod logger;
mod redaction;
mod rotation;

pub use bundle::{write_bundle, BundleError, BundleInfo};
pub use error_class::{Classify, ErrorClass};
pub use event::{LogEvent, Severity, Subsystem};
pub use logger::{LogConfig, Logger};
pub use redaction::{is_secret_name, Redactor};
