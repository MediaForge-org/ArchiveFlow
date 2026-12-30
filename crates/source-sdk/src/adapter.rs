use af_media_model::MediaCandidate;

use crate::{
    CancellationToken, DiscoveredAccount, DiscoveredContentItem, HealthDiagnostics,
    NormalizedMetadata, Page, PaginationCursor, RatePolicyHint, SessionState, SourceCapabilities,
    SourceError, SourceManifest,
};

/// The full contract of a source adapter.
///
/// Methods returning a `Result`, and `health`, may block on network access.
/// Call them from a worker, never from the UI thread.
pub trait SourceAdapter: Send + Sync {
    fn manifest(&self) -> &SourceManifest;

    fn capabilities(&self) -> SourceCapabilities;

    fn session_state(&self) -> SessionState;

    fn discover_account(&self, username_or_id: &str) -> Result<DiscoveredAccount, SourceError>;

    fn discover_content(
        &self,
        source_account_id: &str,
        cursor: Option<&PaginationCursor>,
    ) -> Result<Page<DiscoveredContentItem>, SourceError>;

    fn resolve_media_candidates(
        &self,
        source_content_id: &str,
        cancellation: &CancellationToken,
    ) -> Result<Vec<MediaCandidate>, SourceError>;

    fn normalize_metadata(
        &self,
        source_content_id: &str,
    ) -> Result<NormalizedMetadata, SourceError>;

    fn rate_policy_hint(&self) -> RatePolicyHint;

    fn health(&self) -> HealthDiagnostics;
}
