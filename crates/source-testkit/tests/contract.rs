//! The reference adapter passes the suite, and the suite notices adapters
//! that break the contract.

use af_media_model::MediaCandidate;
use af_source_sdk::{
    CancellationToken, DiscoveredAccount, DiscoveredContentItem, HealthDiagnostics,
    NormalizedMetadata, Page, PaginationCursor, RatePolicyHint, SessionState, SourceAdapter,
    SourceCapabilities, SourceError, SourceErrorCode, SourceManifest,
};
use af_source_testkit::contract::{verify, Situation, Subject};
use af_source_testkit::DummyAdapter;

#[derive(Clone, Copy, PartialEq)]
enum Flaw {
    EndlessListing,
    IgnoredCancellation,
    WrongErrorCode,
    AcceptedMalformedResponse,
    UndeclaredCapabilities,
    InternalId,
}

struct Flawed {
    inner: DummyAdapter,
    flaw: Flaw,
}

impl Flawed {
    fn subject(flaw: Flaw) -> Subject {
        Subject {
            adapter: Box::new(move |situation: Situation| {
                Box::new(Self {
                    inner: DummyAdapter::in_situation("dummy", situation),
                    flaw,
                })
            }),
            ..DummyAdapter::subject()
        }
    }
}

impl SourceAdapter for Flawed {
    fn manifest(&self) -> &SourceManifest {
        self.inner.manifest()
    }

    fn capabilities(&self) -> SourceCapabilities {
        if self.flaw == Flaw::UndeclaredCapabilities {
            SourceCapabilities::default()
        } else {
            self.inner.capabilities()
        }
    }

    fn session_state(&self) -> SessionState {
        self.inner.session_state()
    }

    fn discover_account(&self, name: &str) -> Result<DiscoveredAccount, SourceError> {
        self.inner.discover_account(name).map_err(|error| {
            if self.flaw == Flaw::WrongErrorCode && error.code == SourceErrorCode::RateLimited {
                SourceError::new(SourceErrorCode::Unknown, "failed")
            } else {
                error
            }
        })
    }

    fn discover_content(
        &self,
        account: &str,
        cursor: Option<&PaginationCursor>,
    ) -> Result<Page<DiscoveredContentItem>, SourceError> {
        let result = self.inner.discover_content(account, cursor);
        match (self.flaw, result) {
            (Flaw::EndlessListing, Ok(page)) => Ok(Page {
                next_cursor: Some(PaginationCursor("page-2".to_string())),
                ..page
            }),
            (Flaw::AcceptedMalformedResponse, Err(error))
                if error.code == SourceErrorCode::InvalidResponse =>
            {
                Ok(Page {
                    items: vec![],
                    next_cursor: None,
                })
            }
            (_, result) => result,
        }
    }

    fn resolve_media_candidates(
        &self,
        content: &str,
        cancellation: &CancellationToken,
    ) -> Result<Vec<MediaCandidate>, SourceError> {
        let ignored = CancellationToken::default();
        let cancellation = if self.flaw == Flaw::IgnoredCancellation {
            &ignored
        } else {
            cancellation
        };
        let mut candidates = self.inner.resolve_media_candidates(content, cancellation)?;
        if self.flaw == Flaw::InternalId {
            candidates[0].candidate_id = "af_asset_1".to_string();
        }
        Ok(candidates)
    }

    fn normalize_metadata(&self, content: &str) -> Result<NormalizedMetadata, SourceError> {
        self.inner.normalize_metadata(content)
    }

    fn rate_policy_hint(&self) -> RatePolicyHint {
        self.inner.rate_policy_hint()
    }

    fn health(&self) -> HealthDiagnostics {
        self.inner.health()
    }
}

#[test]
fn the_reference_adapter_fulfills_the_contract() {
    verify(&DummyAdapter::subject());
}

#[test]
fn the_reference_adapter_keeps_the_retry_hint() {
    let adapter = DummyAdapter::in_situation("dummy", Situation::RateLimited);
    let error = adapter.discover_account("42").unwrap_err();
    assert_eq!(error.retry_after_ms, Some(5000));
}

#[test]
#[should_panic(expected = "a cursor must not lead to itself")]
fn notices_an_endless_listing() {
    verify(&Flawed::subject(Flaw::EndlessListing));
}

#[test]
#[should_panic(expected = "the call must fail")]
fn notices_ignored_cancellation() {
    verify(&Flawed::subject(Flaw::IgnoredCancellation));
}

#[test]
#[should_panic(expected = "wrong error code")]
fn notices_wrongly_mapped_rate_limits() {
    verify(&Flawed::subject(Flaw::WrongErrorCode));
}

#[test]
#[should_panic(expected = "the call must fail")]
fn notices_swallowed_malformed_responses() {
    verify(&Flawed::subject(Flaw::AcceptedMalformedResponse));
}

#[test]
#[should_panic(expected = "expected content needs declared capabilities")]
fn notices_undeclared_capabilities() {
    verify(&Flawed::subject(Flaw::UndeclaredCapabilities));
}

#[test]
#[should_panic(expected = "source ids must not be internal ids")]
fn notices_internal_ids() {
    verify(&Flawed::subject(Flaw::InternalId));
}
