use af_archive::SourceId;
use serde::{Deserialize, Serialize};

/// Semver of the contract in this crate. Adapters report the version they were
/// compiled against.
pub const ADAPTER_API_VERSION: &str = "0.1.0";

/// Identity of a source adapter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceManifest {
    pub id: SourceId,
    pub display_name: String,
    /// Semver of the source SDK contract this adapter was built against.
    pub adapter_api_version: String,
    /// Semver of the adapter itself, recorded in the provenance of a medium.
    pub adapter_version: String,
}
