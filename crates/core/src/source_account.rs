use af_archive::{SourceAccountId, SourceId};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsernameHistoryEntry {
    pub username: String,
    pub observed_at: Timestamp,
}

/// An account on exactly one source, identified by that source's stable id
/// and never by its username, which can change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceAccount {
    pub id: SourceAccountId,
    pub source_id: SourceId,
    /// The source's own stable account id, kept separate from `id`.
    pub source_account_id: String,
    pub username_history: Vec<UsernameHistoryEntry>,
    pub created_at: Timestamp,
}
