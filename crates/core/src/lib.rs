//! Source-neutral domain model and source registry.
//!
//! Nothing in this crate may know a concrete source. Sources are reached
//! only through `SourceRegistry` and the `af_source_sdk::SourceAdapter`
//! contract.

mod archive_identity;
mod content_item;
mod relationship;
mod source_account;
mod source_registry;

pub use archive_identity::ArchiveIdentity;
pub use content_item::{ContentItem, ContentItemStatus};
pub use relationship::{Relationship, RelationshipKind};
pub use source_account::{SourceAccount, UsernameHistoryEntry};
pub use source_registry::{SourceRegistry, SourceRegistryError};
