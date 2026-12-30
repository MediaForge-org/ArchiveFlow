use std::path::PathBuf;

use af_archive::PhysicalBlobId;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// The actually stored file. Its bytes never go into SQLite, and its path is
/// a storage location, never identity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhysicalBlob {
    pub id: PhysicalBlobId,
    /// Lowercase-hex SHA-256 of the file contents.
    pub content_hash: String,
    pub size_bytes: u64,
    /// Relative to the storage root; absolute paths can change.
    pub storage_relative_path: PathBuf,
    pub created_at: Timestamp,
}
