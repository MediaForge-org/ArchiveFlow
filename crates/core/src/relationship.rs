use af_archive::{ArchiveFlowId, RelationshipId};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelationshipKind {
    ArchiveIdentityLink,
    DuplicateOf,
}

/// Typed link between two ArchiveFlow entities. Keeps every source's
/// reference intact, even after files have been physically deduplicated.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Relationship {
    pub id: RelationshipId,
    pub kind: RelationshipKind,
    pub from_id: ArchiveFlowId,
    pub to_id: ArchiveFlowId,
    pub created_at: Timestamp,
}
