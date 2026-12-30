//! Every public contract type survives JSON unchanged.

use std::fmt::Debug;

use af_media_model::ContentKind;
use af_source_sdk::{
    Capability, CoreMetadata, DiscoveredAccount, DiscoveredContentItem, HealthDiagnostics,
    HealthState, NormalizedMetadata, Page, PaginationCursor, RatePolicyHint, SessionState,
    SourceCapabilities, SourceError, SourceId, SourceManifest,
};
use jiff::Timestamp;
use serde::{de::DeserializeOwned, Serialize};
use serde_json::json;

fn assert_round_trip<T: Serialize + DeserializeOwned + PartialEq + Debug>(value: T) {
    let json = serde_json::to_string(&value).unwrap();
    assert_eq!(serde_json::from_str::<T>(&json).unwrap(), value, "{json}");
}

#[test]
fn contract_types_round_trip() {
    assert_round_trip(SourceManifest {
        id: SourceId::new("dummy").unwrap(),
        display_name: "Dummy".to_string(),
        adapter_api_version: "0.1.0".to_string(),
        adapter_version: "1.2.3".to_string(),
    });
    assert_round_trip(SourceCapabilities::from_iter([
        Capability::POSTS,
        Capability::STORIES,
    ]));
    assert_round_trip(DiscoveredAccount {
        source_account_id: "42".to_string(),
        username: "someone".to_string(),
        display_name: None,
    });
    assert_round_trip(Page {
        items: vec![DiscoveredContentItem {
            source_content_id: "c1".to_string(),
            source_account_id: "42".to_string(),
            kind: ContentKind::Gallery,
            published_at: Timestamp::UNIX_EPOCH,
            media_count: 3,
        }],
        next_cursor: Some(PaginationCursor("next".to_string())),
    });
    assert_round_trip(NormalizedMetadata {
        core: CoreMetadata {
            caption: Some("text".to_string()),
            language: Some("de".to_string()),
        },
        source: json!({ "nested": { "field": 1 } })
            .as_object()
            .unwrap()
            .clone(),
        raw: Some(vec![0, 255]),
    });
    assert_round_trip(SessionState::Expired {
        source_account_ref: "42".to_string(),
    });
    assert_round_trip(HealthDiagnostics {
        state: HealthState::Degraded,
        checked_at: Timestamp::UNIX_EPOCH,
        detail: Some("slow".to_string()),
    });
    assert_round_trip(RatePolicyHint {
        max_requests_per_minute: Some(30),
        max_concurrency: Some(2),
        cooldown_ms: None,
    });
    assert_round_trip(SourceError::rate_limited("slow down", Some(5_000)));
}

#[test]
fn rejects_a_manifest_with_an_invalid_source_id() {
    let json = json!({
        "id": "Not An Id",
        "display_name": "x",
        "adapter_api_version": "0.1.0",
        "adapter_version": "0.1.0",
    });
    assert!(serde_json::from_value::<SourceManifest>(json).is_err());
}
