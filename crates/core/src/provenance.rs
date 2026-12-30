use af_archive::{MediaReferenceId, PhysicalBlobId, SourceId};
use af_media_model::MediaCandidate;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// How the bytes of a medium were obtained.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadProvenance {
    pub downloaded_at: Timestamp,
    /// The variant that was chosen and fetched.
    pub candidate: MediaCandidate,
    pub physical_blob_id: PhysicalBlobId,
    /// Hash at download time. Kept even if the blob is replaced later.
    pub content_hash: String,
}

/// Where a medium came from. All `source_*_id`s are the source's own ids.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provenance {
    pub media_reference_id: MediaReferenceId,
    pub source_id: SourceId,
    pub source_account_id: String,
    pub source_content_id: String,
    pub source_media_id: Option<String>,
    pub adapter_version: String,
    pub published_at: Timestamp,
    pub discovered_at: Timestamp,
    /// `None` until the medium has been downloaded.
    pub download: Option<DownloadProvenance>,
}
