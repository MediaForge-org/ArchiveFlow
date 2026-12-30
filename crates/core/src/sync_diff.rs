use af_archive::{ContentItemId, SourceAccountId};
use af_source_sdk::DiscoveredContentItem;
use serde::{Deserialize, Serialize};

/// Difference between the archive and a source for one account. Only a
/// description: creating it changes nothing, so it also serves as dry run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncDiff {
    pub source_account_id: SourceAccountId,
    pub new_items: Vec<DiscoveredContentItem>,
    pub changed_items: Vec<ContentItemId>,
    /// Kept locally and only marked as `ContentItemStatus::MissingRemote`.
    pub missing_remote_items: Vec<ContentItemId>,
    pub unchanged_count: u64,
}

impl SyncDiff {
    pub fn is_empty(&self) -> bool {
        self.new_items.is_empty()
            && self.changed_items.is_empty()
            && self.missing_remote_items.is_empty()
    }
}
