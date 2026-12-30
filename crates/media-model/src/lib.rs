//! Source-neutral media model.
//!
//! Separates the logical medium from its physical file (Architecture
//! Guardrail: "Logisch vs. physisch trennen"):
//! `MediaReference` → `MediaAsset` → `PhysicalBlob` → `ArchiveLocation`. A `MediaCandidate`
//! describes a downloadable variant before anything has been fetched.

mod asset;
mod blob;
mod candidate;
mod content_kind;
mod kind;
mod location;
mod reference;
mod sequence;

pub use asset::MediaAsset;
pub use blob::PhysicalBlob;
pub use candidate::MediaCandidate;
pub use content_kind::ContentKind;
pub use kind::MediaKind;
pub use location::{ArchiveLocation, LocationStatus};
pub use reference::{MediaReference, MediaReferenceRole};
pub use sequence::{MediaSequence, MediaSequenceError};
