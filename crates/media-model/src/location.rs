use std::path::PathBuf;

use af_archive::PhysicalBlobId;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// State of one stored copy. Independent of the content status, which says
/// whether the source still has the item, and of the task status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LocationStatus {
    Unverified,
    Verified,
    Corrupt,
    MissingLocal,
}

/// One place a blob is stored at. A blob may have several, for example on two
/// drives, and moving a file changes only its location, never an identity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveLocation {
    pub physical_blob_id: PhysicalBlobId,
    /// Name of the configured storage root, not its absolute path.
    pub storage_root: String,
    pub relative_path: PathBuf,
    pub status: LocationStatus,
    pub last_verified_at: Option<Timestamp>,
}
