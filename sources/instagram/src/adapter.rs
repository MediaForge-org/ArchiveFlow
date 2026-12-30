use af_media_model::MediaCandidate;
use af_source_sdk::{
    CancellationToken, DiscoveredAccount, DiscoveredContentItem, HealthDiagnostics, HealthState,
    NormalizedMetadata, Page, PaginationCursor, RatePolicyHint, SessionState, SourceAdapter,
    SourceCapabilities, SourceError, SourceErrorCode, SourceId, SourceManifest,
    ADAPTER_API_VERSION,
};
use jiff::Timestamp;

/// Declares no capabilities and fails with a typed error on every call, so
/// nothing can accidentally depend on behavior that does not exist yet.
pub struct InstagramAdapter {
    manifest: SourceManifest,
}

impl Default for InstagramAdapter {
    fn default() -> Self {
        Self {
            manifest: SourceManifest {
                id: SourceId::new("instagram").expect("valid source id"),
                display_name: "Instagram".to_string(),
                adapter_api_version: ADAPTER_API_VERSION.to_string(),
                adapter_version: env!("CARGO_PKG_VERSION").to_string(),
            },
        }
    }
}

fn not_implemented<T>(operation: &str) -> Result<T, SourceError> {
    Err(SourceError::new(
        SourceErrorCode::UnsupportedCapability,
        format!("instagram adapter: {operation} not implemented yet"),
    ))
}

impl SourceAdapter for InstagramAdapter {
    fn manifest(&self) -> &SourceManifest {
        &self.manifest
    }

    fn capabilities(&self) -> SourceCapabilities {
        SourceCapabilities::default()
    }

    fn session_state(&self) -> SessionState {
        SessionState::Unauthenticated
    }

    fn discover_account(&self, _username_or_id: &str) -> Result<DiscoveredAccount, SourceError> {
        not_implemented("discover_account")
    }

    fn discover_content(
        &self,
        _source_account_id: &str,
        _cursor: Option<&PaginationCursor>,
    ) -> Result<Page<DiscoveredContentItem>, SourceError> {
        not_implemented("discover_content")
    }

    fn resolve_media_candidates(
        &self,
        _source_content_id: &str,
        _cancellation: &CancellationToken,
    ) -> Result<Vec<MediaCandidate>, SourceError> {
        not_implemented("resolve_media_candidates")
    }

    fn normalize_metadata(
        &self,
        _source_content_id: &str,
    ) -> Result<NormalizedMetadata, SourceError> {
        not_implemented("normalize_metadata")
    }

    fn rate_policy_hint(&self) -> RatePolicyHint {
        RatePolicyHint::default()
    }

    fn health(&self) -> HealthDiagnostics {
        HealthDiagnostics {
            state: HealthState::Down,
            checked_at: Timestamp::now(),
            detail: Some("adapter not implemented yet".to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use af_core::SourceRegistry;

    use super::*;

    #[test]
    fn registers_into_the_generic_registry() {
        let mut registry = SourceRegistry::default();
        registry
            .register(Arc::new(InstagramAdapter::default()))
            .unwrap();
        assert_eq!(
            registry.get("instagram").unwrap().manifest().display_name,
            "Instagram"
        );
    }

    #[test]
    fn fails_with_a_typed_error_instead_of_faking_data() {
        let error = InstagramAdapter::default()
            .discover_account("someone")
            .unwrap_err();
        assert_eq!(error.code, SourceErrorCode::UnsupportedCapability);
    }

    #[test]
    fn reports_itself_as_down_while_unimplemented() {
        assert_eq!(
            InstagramAdapter::default().health().state,
            HealthState::Down
        );
    }
}
