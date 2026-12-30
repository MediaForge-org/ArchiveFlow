//! Source-neutral domain model and source registry.
//!
//! Nothing in this crate may know a concrete source. Sources are reached
//! only through `SourceRegistry` and the `af_source_sdk::SourceAdapter`
//! contract.

mod archive_identity;
mod content_item;
mod metadata;
mod provenance;
mod relationship;
mod source_account;
mod source_descriptor;
mod source_registry;
mod sync_diff;
mod sync_run;

pub use archive_identity::ArchiveIdentity;
pub use content_item::{ContentItem, ContentItemStatus};
pub use metadata::{
    ContentMetadata, InvalidRating, Rating, RawPayloadRef, SourceMetadata, UserMetadata,
};
pub use provenance::{DownloadProvenance, Provenance};
pub use relationship::{Relationship, RelationshipKind};
pub use source_account::{SourceAccount, UsernameHistoryEntry};
pub use source_descriptor::SourceDescriptor;
pub use source_registry::{SourceRegistry, SourceRegistryError};
pub use sync_diff::SyncDiff;
pub use sync_run::{SyncRun, SyncRunStatus};
