use af_archive::{ContentItemId, SourceAccountId};
use af_media_model::ContentKind;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// Whether the source still offers the item. Says nothing about downloads:
/// those are tracked by media assets, archive locations and tasks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContentItemStatus {
    Available,
    /// Content that disappeared upstream is kept locally, not deleted.
    MissingRemote,
}

/// A source-neutral publication (post, video, gallery, ...). Its media is
/// linked through 1..n `MediaReference`s and never embedded here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentItem {
    pub id: ContentItemId,
    pub source_account_id: SourceAccountId,
    /// The source's own id for this content, kept separate from `id`.
    pub source_content_id: String,
    pub kind: ContentKind,
    pub status: ContentItemStatus,
    pub published_at: Timestamp,
    pub discovered_at: Timestamp,
}
