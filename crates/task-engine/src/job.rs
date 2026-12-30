use af_archive::TaskJobId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskKind {
    DiscoverAccount,
    DiscoverContent,
    ResolveMedia,
    DownloadMedia,
    VerifyMedia,
    HashMedia,
    GenerateThumbnail,
    Sync,
    Backup,
    Restore,
    Reindex,
    Migrate,
    Import,
    Export,
    HealthCheck,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Pending,
    Blocked,
    Running,
    Paused,
    Failed,
    Completed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskJob {
    pub id: TaskJobId,
    pub kind: TaskKind,
    pub status: TaskStatus,
}

/// `task_id` may run only after `depends_on` is `Completed`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TaskDependency {
    pub task_id: TaskJobId,
    pub depends_on: TaskJobId,
}
