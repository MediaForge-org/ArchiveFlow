use af_source_sdk::{SourceAdapter, SourceCapabilities, SourceManifest};
use serde::{Deserialize, Serialize};

/// Serializable snapshot of a source, usable without its adapter being
/// loaded, e.g. to show an archive whose adapter is no longer installed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceDescriptor {
    pub manifest: SourceManifest,
    pub capabilities: SourceCapabilities,
}

impl From<&dyn SourceAdapter> for SourceDescriptor {
    fn from(adapter: &dyn SourceAdapter) -> Self {
        Self {
            manifest: adapter.manifest().clone(),
            capabilities: adapter.capabilities(),
        }
    }
}
