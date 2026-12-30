use af_archive::PhysicalBlobId;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// Stored bytes, identified by their hash. Where they are stored is described
/// by `ArchiveLocation`s; the bytes themselves never go into SQLite.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhysicalBlob {
    pub id: PhysicalBlobId,
    /// Lowercase-hex SHA-256 of the file contents.
    pub content_hash: String,
    pub size_bytes: u64,
    pub created_at: Timestamp,
}
