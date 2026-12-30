//! The contract suite. Every adapter runs it in its own tests with a
//! `Subject` that answers from fixtures instead of the network.

use std::collections::BTreeSet;
use std::fmt::Debug;

use af_diagnostics::Redactor;
use af_source_sdk::{
    CancellationToken, DiscoveredAccount, DiscoveredContentItem, PaginationCursor, SourceAdapter,
    SourceError, SourceErrorCode, ADAPTER_API_VERSION,
};

/// Far more pages than any fixture has.
const MAX_PAGES: usize = 100;

/// How the source answers the first request of an adapter. All later answers
/// are healthy, so that the suite can check recovery.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Situation {
    Healthy,
    Offline,
    RateLimited,
    SignedOut,
    MalformedResponse,
}

/// The adapter under test.
pub struct Subject {
    pub adapter: Box<dyn Fn(Situation) -> Box<dyn SourceAdapter>>,
    /// What the fixtures contain. `None` only while the adapter declares no
    /// capabilities.
    pub expected: Option<Expected>,
}

pub struct Expected {
    pub account: DiscoveredAccount,
    /// All content of the account in the order of the source. Needs at least
    /// two pages.
    pub content: Vec<DiscoveredContentItem>,
}

/// Checks every rule of the contract and panics at the first violation.
pub fn verify(subject: &Subject) {
    let adapter = (subject.adapter)(Situation::Healthy);
    check_manifest(adapter.as_ref());
    let supported = adapter.capabilities().iter().next().is_some();
    match &subject.expected {
        None => {
            assert!(!supported, "declared capabilities need expected content");
            check_unsupported(adapter.as_ref());
        }
        Some(expected) => {
            assert!(supported, "expected content needs declared capabilities");
            check_account(adapter.as_ref(), expected);
            check_content(adapter.as_ref(), expected);
            check_media(adapter.as_ref(), expected);
            check_failures(subject, expected);
        }
    }
}

fn check_manifest(adapter: &dyn SourceAdapter) {
    let manifest = adapter.manifest();
    assert_eq!(
        manifest.adapter_api_version, ADAPTER_API_VERSION,
        "the adapter must be built against this contract"
    );
    assert!(
        !manifest.adapter_version.is_empty() && !manifest.display_name.is_empty(),
        "the manifest must be complete"
    );
}

/// Missing support is a declared state with its own code, not a failure of
/// the source.
fn check_unsupported(adapter: &dyn SourceAdapter) {
    let token = CancellationToken::default();
    let code = SourceErrorCode::UnsupportedCapability;
    expect_error(adapter.discover_account("any"), code);
    expect_error(adapter.discover_content("any", None), code);
    expect_error(adapter.resolve_media_candidates("any", &token), code);
    expect_error(adapter.normalize_metadata("any"), code);
}

fn check_account(adapter: &dyn SourceAdapter, expected: &Expected) {
    let account = &expected.account;
    for name in [&account.username, &account.source_account_id] {
        assert_eq!(
            adapter.discover_account(name).as_ref(),
            Ok(account),
            "username and id must lead to the same account"
        );
    }
    expect_error(
        adapter.discover_account("no-such-account"),
        SourceErrorCode::NotFound,
    );
}

fn check_content(adapter: &dyn SourceAdapter, expected: &Expected) {
    let account = &expected.account.source_account_id;
    let content = all_content(adapter, account);
    assert_eq!(content, expected.content, "content must be normalized");
    assert_eq!(
        content,
        all_content(adapter, account),
        "listing again must return the same content"
    );
    let ids: BTreeSet<_> = content.iter().map(|item| &item.source_content_id).collect();
    assert_eq!(ids.len(), content.len(), "content ids must be unique");
    for id in ids.into_iter().chain([account]) {
        check_source_id(id);
    }
    let foreign = PaginationCursor("no-such-cursor".to_string());
    assert!(
        adapter.discover_content(account, Some(&foreign)).is_err(),
        "an unknown cursor must not restart the listing"
    );
}

fn all_content(adapter: &dyn SourceAdapter, account: &str) -> Vec<DiscoveredContentItem> {
    let mut content = Vec::new();
    let mut cursor = None;
    for page_number in 1..=MAX_PAGES {
        let page = adapter
            .discover_content(account, cursor.as_ref())
            .expect("a healthy source lists its content");
        content.extend(page.items);
        assert!(
            page.next_cursor.is_none() || page.next_cursor != cursor,
            "a cursor must not lead to itself"
        );
        cursor = page.next_cursor;
        if cursor.is_none() {
            assert!(page_number > 1, "the fixtures need at least two pages");
            return content;
        }
    }
    panic!("the listing must end");
}

fn check_media(adapter: &dyn SourceAdapter, expected: &Expected) {
    let token = CancellationToken::default();
    for item in &expected.content {
        let id = &item.source_content_id;
        let resolve = || adapter.resolve_media_candidates(id, &token);
        let candidates = resolve().expect("listed content has media");
        assert!(
            candidates.len() >= item.media_count as usize,
            "every medium needs a candidate"
        );
        assert_eq!(
            Ok(&candidates),
            resolve().as_ref(),
            "candidates must keep their order"
        );
        let ids: BTreeSet<_> = candidates.iter().map(|c| &c.candidate_id).collect();
        assert_eq!(ids.len(), candidates.len(), "candidate ids must be unique");
        ids.into_iter().for_each(|id| check_source_id(id));
        adapter
            .normalize_metadata(id)
            .expect("listed content has metadata");
    }

    let id = &expected.content[0].source_content_id;
    let cancelled = CancellationToken::default();
    cancelled.cancel();
    expect_error(
        adapter.resolve_media_candidates(id, &cancelled),
        SourceErrorCode::Cancelled,
    );
    assert!(
        adapter.resolve_media_candidates(id, &token).is_ok(),
        "a cancelled call must not affect the next one"
    );
    for error in [
        adapter
            .resolve_media_candidates("no-such-content", &token)
            .err(),
        adapter.normalize_metadata("no-such-content").err(),
    ] {
        expect_error(error.map_or(Ok(()), Err), SourceErrorCode::NotFound);
    }
}

type Operation<'a> = dyn Fn(&dyn SourceAdapter) -> Result<(), SourceError> + 'a;

/// Every operation maps failures to the same codes and works when repeated.
fn check_failures(subject: &Subject, expected: &Expected) {
    let account = expected.account.source_account_id.as_str();
    let content = expected.content[0].source_content_id.as_str();
    let operations: [&Operation; 4] = [
        &|adapter| adapter.discover_account(account).map(drop),
        &|adapter| adapter.discover_content(account, None).map(drop),
        &|adapter| {
            adapter
                .resolve_media_candidates(content, &CancellationToken::default())
                .map(drop)
        },
        &|adapter| adapter.normalize_metadata(content).map(drop),
    ];
    for (situation, code) in [
        (Situation::Offline, SourceErrorCode::NetworkError),
        (Situation::RateLimited, SourceErrorCode::RateLimited),
        (Situation::SignedOut, SourceErrorCode::AuthRequired),
        (
            Situation::MalformedResponse,
            SourceErrorCode::InvalidResponse,
        ),
    ] {
        for operation in operations {
            let adapter = (subject.adapter)(situation);
            expect_error(operation(adapter.as_ref()), code);
            assert_eq!(
                operation(adapter.as_ref()),
                Ok(()),
                "a retry must succeed after {situation:?}"
            );
        }
        // A failed first page must not lose or repeat content.
        let adapter = (subject.adapter)(situation);
        expect_error(adapter.discover_content(account, None), code);
        assert_eq!(all_content(adapter.as_ref(), account), expected.content);
    }
}

fn expect_error<T: Debug>(result: Result<T, SourceError>, code: SourceErrorCode) {
    let error = result.expect_err("the call must fail");
    assert_eq!(error.code, code, "wrong error code: {error}");
    let redactor = Redactor { redact_paths: true };
    assert_eq!(
        redactor.text(&error.message),
        error.message,
        "error messages must not contain private data"
    );
}

/// Internal ids are assigned by core. An adapter must not know them.
fn check_source_id(id: &str) {
    assert!(!id.is_empty(), "source ids must not be empty");
    assert!(
        !id.starts_with("af_"),
        "source ids must not be internal ids"
    );
}
