//! What an adapter reports before anything is written to the archive. The
//! ids are the source's own; internal `af_*` ids are assigned later by core.

use af_media_model::ContentKind;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoveredAccount {
    pub source_account_id: String,
    pub username: String,
    pub display_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoveredContentItem {
    pub source_content_id: String,
    pub source_account_id: String,
    pub kind: ContentKind,
    pub published_at: Timestamp,
    /// Number of media in this item, e.g. the size of a carousel.
    pub media_count: u32,
}
