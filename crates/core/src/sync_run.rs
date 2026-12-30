use af_archive::{SourceAccountId, SyncRunId};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncRunStatus {
    Running,
    Completed,
    Failed,
    Cancelled,
}

/// One execution of a sync for one account.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncRun {
    pub id: SyncRunId,
    pub source_account_id: SourceAccountId,
    pub status: SyncRunStatus,
    pub started_at: Timestamp,
    pub finished_at: Option<Timestamp>,
    pub new_count: u32,
    pub changed_count: u32,
    pub missing_remote_count: u32,
}
