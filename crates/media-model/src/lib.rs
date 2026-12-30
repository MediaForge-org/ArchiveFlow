//! Source-neutral media model.
//!
//! Separates the logical medium from its physical file (Architecture
//! Guardrail: "Logisch vs. physisch trennen"):
//! `MediaReference` → `MediaAsset` → `PhysicalBlob`. A `MediaCandidate`
//! describes a downloadable variant before anything has been fetched.

mod asset;
mod blob;
mod candidate;
mod kind;
mod reference;

pub use asset::MediaAsset;
pub use blob::PhysicalBlob;
pub use candidate::MediaCandidate;
pub use kind::MediaKind;
pub use reference::{MediaReference, MediaReferenceRole};
