use serde::{Deserialize, Serialize};

/// Identity of a source adapter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceManifest {
    /// Stable, lowercase, machine-readable id. Not a display label.
    pub id: String,
    pub display_name: String,
    /// Semver of the source SDK contract this adapter was built against.
    pub adapter_api_version: String,
}
