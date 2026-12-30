//! Versioned contract every source adapter implements.
//!
//! This crate depends on no concrete source. Adding a source must never
//! require a change here or in any consumer of `SourceAdapter`.

mod adapter;
mod cancellation;
mod capabilities;
mod discovery;
mod error;
mod health;
mod manifest;
mod metadata;
mod pagination;
mod rate_policy;
mod session;

pub use adapter::SourceAdapter;
/// Part of the contract, so that adapters need no direct `af-archive`
/// dependency.
pub use af_archive::SourceId;
pub use cancellation::CancellationToken;
pub use capabilities::{Capability, InvalidCapability, SourceCapabilities};
pub use discovery::{DiscoveredAccount, DiscoveredContentItem};
pub use error::{SourceError, SourceErrorCode};
pub use health::{HealthDiagnostics, HealthState};
pub use manifest::{SourceManifest, ADAPTER_API_VERSION};
pub use metadata::{CoreMetadata, NormalizedMetadata};
pub use pagination::{Page, PaginationCursor};
pub use rate_policy::RatePolicyHint;
pub use session::SessionState;
