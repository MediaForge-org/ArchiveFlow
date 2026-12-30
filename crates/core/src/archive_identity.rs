use af_archive::{ArchiveIdentityId, SourceAccountId};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// Optional grouping of accounts that the user believes belong to the same
/// person or entity. ArchiveFlow never infers or asserts this by itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveIdentity {
    pub id: ArchiveIdentityId,
    pub label: String,
    pub linked_source_account_ids: Vec<SourceAccountId>,
    pub created_at: Timestamp,
}
