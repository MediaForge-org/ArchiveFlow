//! Reference adapter for tests: a generic source that is not a real platform.

use af_archive::SourceId;
use af_media_model::MediaCandidate;
use jiff::Timestamp;

use crate::{
    CancellationToken, Capability, CoreMetadata, DiscoveredAccount, DiscoveredContentItem,
    HealthDiagnostics, HealthState, NormalizedMetadata, Page, PaginationCursor, RatePolicyHint,
    SessionState, SourceAdapter, SourceCapabilities, SourceError, SourceManifest,
};

pub struct DummyAdapter {
    manifest: SourceManifest,
}

impl DummyAdapter {
    pub fn new(id: &str) -> Self {
        Self {
            manifest: SourceManifest {
                id: SourceId::new(id).expect("valid test source id"),
                display_name: "Dummy Source".to_string(),
                adapter_api_version: "0.1.0".to_string(),
                adapter_version: "0.1.0".to_string(),
            },
        }
    }
}

impl SourceAdapter for DummyAdapter {
    fn manifest(&self) -> &SourceManifest {
        &self.manifest
    }

    fn capabilities(&self) -> SourceCapabilities {
        SourceCapabilities::from_iter([Capability::POSTS])
    }

    fn session_state(&self) -> SessionState {
        SessionState::Unauthenticated
    }

    fn discover_account(&self, username_or_id: &str) -> Result<DiscoveredAccount, SourceError> {
        Ok(DiscoveredAccount {
            source_account_id: format!("dummy-{username_or_id}"),
            username: username_or_id.to_string(),
            display_name: None,
        })
    }

    fn discover_content(
        &self,
        _source_account_id: &str,
        _cursor: Option<&PaginationCursor>,
    ) -> Result<Page<DiscoveredContentItem>, SourceError> {
        Ok(Page {
            items: Vec::new(),
            next_cursor: None,
        })
    }

    fn resolve_media_candidates(
        &self,
        _source_content_id: &str,
        _cancellation: &CancellationToken,
    ) -> Result<Vec<MediaCandidate>, SourceError> {
        Ok(Vec::new())
    }

    fn normalize_metadata(
        &self,
        _source_content_id: &str,
    ) -> Result<NormalizedMetadata, SourceError> {
        Ok(NormalizedMetadata {
            core: CoreMetadata::default(),
            source: Default::default(),
            raw: None,
        })
    }

    fn rate_policy_hint(&self) -> RatePolicyHint {
        RatePolicyHint {
            max_requests_per_minute: Some(30),
            ..Default::default()
        }
    }

    fn health(&self) -> HealthDiagnostics {
        HealthDiagnostics {
            state: HealthState::Ok,
            checked_at: Timestamp::UNIX_EPOCH,
            detail: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract_is_implementable_by_a_generic_source() {
        let adapter: Box<dyn SourceAdapter> = Box::new(DummyAdapter::new("dummy"));

        assert_eq!(adapter.manifest().id.as_str(), "dummy");
        assert!(adapter.capabilities().supports(&Capability::POSTS));
        assert_eq!(adapter.session_state(), SessionState::Unauthenticated);

        let account = adapter.discover_account("someone").unwrap();
        assert_eq!(account.source_account_id, "dummy-someone");

        let page = adapter
            .discover_content(&account.source_account_id, None)
            .unwrap();
        assert!(page.items.is_empty());
        assert_eq!(adapter.health().state, HealthState::Ok);
    }
}
