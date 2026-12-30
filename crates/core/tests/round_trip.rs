//! Every public domain model survives JSON unchanged.

use std::collections::BTreeSet;
use std::fmt::Debug;

use af_archive::{
    ArchiveIdentityId, ContentItemId, MediaReferenceId, PhysicalBlobId, RelationshipId,
    SourceAccountId, SourceId, SyncRunId,
};
use af_core::{
    ArchiveIdentity, ContentItem, ContentItemStatus, ContentMetadata, DownloadProvenance,
    Provenance, Rating, RawPayloadRef, Relationship, RelationshipKind, SourceAccount,
    SourceDescriptor, SourceMetadata, SyncDiff, SyncRun, SyncRunStatus, UserMetadata,
    UsernameHistoryEntry,
};
use af_media_model::{ContentKind, MediaCandidate, MediaKind};
use af_source_sdk::{CoreMetadata, DiscoveredContentItem, SourceAdapter};
use af_source_testkit::DummyAdapter;
use jiff::Timestamp;
use serde::{de::DeserializeOwned, Serialize};
use serde_json::json;

const NOW: Timestamp = Timestamp::UNIX_EPOCH;

fn assert_round_trip<T: Serialize + DeserializeOwned + PartialEq + Debug>(value: T) {
    let json = serde_json::to_string(&value).unwrap();
    assert_eq!(serde_json::from_str::<T>(&json).unwrap(), value, "{json}");
}

fn account_id() -> SourceAccountId {
    SourceAccountId::new("a1").unwrap()
}

fn item_id(suffix: &str) -> ContentItemId {
    ContentItemId::new(suffix).unwrap()
}

fn metadata() -> ContentMetadata {
    ContentMetadata {
        content_item_id: item_id("c1"),
        core: CoreMetadata {
            caption: Some("caption".to_string()),
            language: None,
        },
        source: SourceMetadata {
            namespace: SourceId::new("dummy").unwrap(),
            fields: json!({ "caption": "source value" })
                .as_object()
                .unwrap()
                .clone(),
        },
        raw_payload: Some(RawPayloadRef {
            relative_path: "raw/c1.json.zst".into(),
            content_hash: "cd".repeat(32),
            size_bytes: 10,
        }),
        user: UserMetadata {
            tags: BTreeSet::from(["travel".to_string()]),
            rating: Some(Rating::try_from(5).unwrap()),
            favorite: true,
            note: Some("mine".to_string()),
        },
    }
}

#[test]
fn accounts_and_content_round_trip() {
    let adapter = DummyAdapter::new("dummy");
    assert_round_trip(SourceDescriptor::from(&adapter as &dyn SourceAdapter));
    assert_round_trip(SourceAccount {
        id: account_id(),
        source_id: SourceId::new("dummy").unwrap(),
        source_account_id: "external-42".to_string(),
        username_history: vec![UsernameHistoryEntry {
            username: "someone".to_string(),
            observed_at: NOW,
        }],
        created_at: NOW,
    });
    assert_round_trip(ArchiveIdentity {
        id: ArchiveIdentityId::new("i1").unwrap(),
        label: "Someone".to_string(),
        linked_source_account_ids: vec![account_id()],
        created_at: NOW,
    });
    assert_round_trip(ContentItem {
        id: item_id("c1"),
        source_account_id: account_id(),
        source_content_id: "external-c1".to_string(),
        kind: ContentKind::Gallery,
        status: ContentItemStatus::MissingRemote,
        published_at: NOW,
        discovered_at: NOW,
    });
    assert_round_trip(Relationship {
        id: RelationshipId::new("r1").unwrap(),
        kind: RelationshipKind::DuplicateOf,
        from_id: item_id("c1").into(),
        to_id: item_id("c2").into(),
        created_at: NOW,
    });
}

#[test]
fn metadata_layers_round_trip_and_stay_separate() {
    assert_round_trip(metadata());

    // The same field name in two layers must not collide.
    let value = serde_json::to_value(metadata()).unwrap();
    assert_eq!(value["core"]["caption"], "caption");
    assert_eq!(value["source"]["fields"]["caption"], "source value");
    assert_eq!(value["source"]["namespace"], "dummy");
}

#[test]
fn rejects_a_rating_outside_the_scale() {
    for rating in [0, 6] {
        let mut value = serde_json::to_value(metadata()).unwrap();
        value["user"]["rating"] = json!(rating);
        assert!(serde_json::from_value::<ContentMetadata>(value).is_err());
    }
}

#[test]
fn provenance_and_sync_diff_round_trip() {
    let download = DownloadProvenance {
        downloaded_at: NOW,
        candidate: MediaCandidate {
            candidate_id: "original".to_string(),
            kind: MediaKind::Image,
            mime_type: None,
            width_px: Some(1080),
            height_px: Some(1080),
            size_bytes: None,
            quality_label: None,
        },
        physical_blob_id: PhysicalBlobId::new("b1").unwrap(),
        content_hash: "ab".repeat(32),
    };
    for download in [None, Some(download)] {
        assert_round_trip(Provenance {
            media_reference_id: MediaReferenceId::new("m1").unwrap(),
            source_id: SourceId::new("dummy").unwrap(),
            source_account_id: "external-42".to_string(),
            source_content_id: "external-c1".to_string(),
            source_media_id: None,
            adapter_version: "0.1.0".to_string(),
            published_at: NOW,
            discovered_at: NOW,
            download,
        });
    }

    assert_round_trip(SyncRun {
        id: SyncRunId::new("s1").unwrap(),
        source_account_id: account_id(),
        status: SyncRunStatus::Completed,
        started_at: NOW,
        finished_at: Some(NOW),
        new_count: 1,
        changed_count: 2,
        missing_remote_count: 3,
    });

    let mut diff = SyncDiff {
        source_account_id: account_id(),
        new_items: vec![DiscoveredContentItem {
            source_content_id: "external-c2".to_string(),
            source_account_id: "external-42".to_string(),
            kind: ContentKind::VideoPost,
            published_at: NOW,
            media_count: 1,
        }],
        changed_items: vec![],
        missing_remote_items: vec![],
        unchanged_count: 7,
    };
    assert!(!diff.is_empty());
    assert_round_trip(diff.clone());
    diff.new_items.clear();
    assert!(diff.is_empty());
}
