//! Source-neutral archive identity primitives.
//!
//! `ArchiveFlowId` is deliberately independent of any source id, username or
//! file path (Architecture Guardrail: "ArchiveFlow-IDs"). This crate must
//! never import or branch on a specific `Source`.

mod id;
mod typed;

pub use id::{ArchiveFlowId, ArchiveFlowIdError, EntityKind};
pub use typed::{
    ArchiveIdentityId, ContentItemId, MediaAssetId, MediaReferenceId, PhysicalBlobId,
    SourceAccountId, TaskJobId,
};
