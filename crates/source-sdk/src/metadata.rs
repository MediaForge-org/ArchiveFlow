use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Source-neutral descriptive fields. The publish time is part of the content
/// item itself.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoreMetadata {
    pub caption: Option<String>,
    pub language: Option<String>,
}

/// Metadata layers reported by an adapter. User metadata (tags, rating,
/// favorites) is owned by the archive and never written by an adapter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NormalizedMetadata {
    pub core: CoreMetadata,
    /// Source-specific fields, stored under the source id's namespace.
    pub source: Map<String, Value>,
    /// Opaque payload for later reconstruction, never parsed by core.
    pub raw: Option<Vec<u8>>,
}
