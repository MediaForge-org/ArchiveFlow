//! SQLite persistence of the source-neutral domain model.
//!
//! All SQL lives in this crate. Calls block on the file system, so they
//! belong on a worker, never on the UI thread. Media files and raw payloads
//! stay on disk, the database holds only references to them.

mod audit;
mod content;
mod database;
mod error;
mod identities;
mod media;
mod relationships;
mod row;
mod sources;
mod syncs;
mod tasks;

pub use audit::{AuditEvent, AuditLog};
pub use content::{ContentCursor, ContentRepository};
pub use database::{Database, Repositories};
pub use error::DatabaseError;
pub use identities::IdentityRepository;
pub use media::MediaRepository;
pub use relationships::RelationshipRepository;
pub use sources::SourceRepository;
pub use syncs::SyncRepository;
pub use tasks::TaskRepository;
