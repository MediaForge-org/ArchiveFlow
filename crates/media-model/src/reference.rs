use af_archive::{ContentItemId, MediaAssetId, MediaReferenceId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaReferenceRole {
    Primary,
    Cover,
    Attachment,
}

/// Links a content item to a media asset, including the order and role that
/// are specific to that item, e.g. slide 2 of a carousel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaReference {
    pub id: MediaReferenceId,
    pub content_item_id: ContentItemId,
    pub media_asset_id: MediaAssetId,
    pub role: MediaReferenceRole,
    /// 0-based position within the content item's media sequence.
    pub order: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference() -> MediaReference {
        MediaReference {
            id: MediaReferenceId::new("r1").unwrap(),
            content_item_id: ContentItemId::new("c1").unwrap(),
            media_asset_id: MediaAssetId::new("a1").unwrap(),
            role: MediaReferenceRole::Cover,
            order: 1,
        }
    }

    #[test]
    fn round_trips_through_json() {
        let json = serde_json::to_string(&reference()).unwrap();
        assert_eq!(
            serde_json::from_str::<MediaReference>(&json).unwrap(),
            reference()
        );
    }

    #[test]
    fn rejects_json_with_an_id_of_the_wrong_entity_kind() {
        let json = serde_json::to_string(&reference()).unwrap();
        let swapped = json.replace("af_asset_a1", "af_blob_a1");
        assert!(serde_json::from_str::<MediaReference>(&swapped).is_err());
    }
}
