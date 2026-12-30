use af_archive::{MediaAssetId, PhysicalBlobId};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::MediaKind;

/// The logical media identity: "this picture/video", decoupled from any
/// single source reference and from where it is stored. References from
/// different sources may point at the same asset after deduplication.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaAsset {
    pub id: MediaAssetId,
    pub kind: MediaKind,
    pub width_px: Option<u32>,
    pub height_px: Option<u32>,
    pub duration_ms: Option<u64>,
    /// The blob currently backing this asset's bytes on disk.
    pub physical_blob_id: PhysicalBlobId,
    pub created_at: Timestamp,
}
