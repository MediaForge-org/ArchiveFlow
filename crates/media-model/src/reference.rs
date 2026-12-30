use af_archive::{ContentItemId, MediaAssetId, MediaReferenceId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaReferenceRole {
    Primary,
    Cover,
    Attachment,
}

/// Links a content item to a media asset, including the order and role that
/// are specific to that item, e.g. slide 2 of a carousel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaReference {
    pub id: MediaReferenceId,
    pub content_item_id: ContentItemId,
    pub media_asset_id: MediaAssetId,
    /// The source's own id for this medium, if it has one.
    pub source_media_id: Option<String>,
    pub role: MediaReferenceRole,
    /// 0-based position within the content item's media sequence.
    pub order: u32,
}
