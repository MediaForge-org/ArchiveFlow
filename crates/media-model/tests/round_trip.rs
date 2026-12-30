//! Every public model survives JSON unchanged.

use std::fmt::Debug;

use af_archive::{ContentItemId, MediaAssetId, MediaReferenceId, PhysicalBlobId};
use af_media_model::{
    ArchiveLocation, ContentKind, LocationStatus, MediaAsset, MediaCandidate, MediaKind,
    MediaReference, MediaReferenceRole, PhysicalBlob,
};
use jiff::Timestamp;
use serde::{de::DeserializeOwned, Serialize};

fn assert_round_trip<T: Serialize + DeserializeOwned + PartialEq + Debug>(value: T) {
    let json = serde_json::to_string(&value).unwrap();
    assert_eq!(serde_json::from_str::<T>(&json).unwrap(), value, "{json}");
}

fn reference() -> MediaReference {
    MediaReference {
        id: MediaReferenceId::new("r1").unwrap(),
        content_item_id: ContentItemId::new("c1").unwrap(),
        media_asset_id: MediaAssetId::new("a1").unwrap(),
        source_media_id: Some("external-1".to_string()),
        role: MediaReferenceRole::Cover,
        order: 1,
    }
}

#[test]
fn models_round_trip() {
    assert_round_trip(reference());
    for physical_blob_id in [None, Some(PhysicalBlobId::new("b1").unwrap())] {
        assert_round_trip(MediaAsset {
            id: MediaAssetId::new("a1").unwrap(),
            kind: MediaKind::Video,
            width_px: Some(1080),
            height_px: Some(1920),
            duration_ms: Some(12_000),
            physical_blob_id,
            created_at: Timestamp::UNIX_EPOCH,
        });
    }
    assert_round_trip(PhysicalBlob {
        id: PhysicalBlobId::new("b1").unwrap(),
        content_hash: "ab".repeat(32),
        size_bytes: 42,
        created_at: Timestamp::UNIX_EPOCH,
    });
    assert_round_trip(ArchiveLocation {
        physical_blob_id: PhysicalBlobId::new("b1").unwrap(),
        storage_root: "main".to_string(),
        relative_path: "ab/cd/file".into(),
        status: LocationStatus::Verified,
        last_verified_at: Some(Timestamp::UNIX_EPOCH),
    });
    assert_round_trip(MediaCandidate {
        candidate_id: "original".to_string(),
        kind: MediaKind::Image,
        mime_type: Some("image/jpeg".to_string()),
        width_px: None,
        height_px: None,
        size_bytes: None,
        quality_label: None,
    });
    assert_round_trip(ContentKind::ShortVideo);
}

#[test]
fn rejects_an_id_of_the_wrong_entity_kind() {
    let json = serde_json::to_string(&reference()).unwrap();
    let swapped = json.replace("af_asset_a1", "af_blob_a1");
    assert!(serde_json::from_str::<MediaReference>(&swapped).is_err());
}
