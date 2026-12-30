//! Source-neutral archive identity primitives.
//!
//! `ArchiveFlowId` is deliberately independent of any source id, username or
//! file path (Architecture Guardrail: "ArchiveFlow-IDs"). This crate must
//! never import or branch on a specific `Source`.

mod id;
mod source_id;
mod typed;

pub use id::{ArchiveFlowId, ArchiveFlowIdError, EntityKind};
pub use source_id::{InvalidSourceId, SourceId};
pub use typed::{
    ArchiveIdentityId, ContentItemId, MediaAssetId, MediaReferenceId, PhysicalBlobId,
    RelationshipId, SourceAccountId, SyncRunId, TaskJobId,
};
