use af_archive::ContentItemId;
use thiserror::Error;

use crate::MediaReference;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum MediaSequenceError {
    #[error("a content item needs at least one media reference")]
    Empty,
    #[error("media references belong to different content items")]
    MixedContentItems,
    #[error("position {0} is used more than once")]
    DuplicateOrder(u32),
}

/// The media of one content item: at least one, sorted by a unique position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaSequence(Vec<MediaReference>);

impl MediaSequence {
    pub fn new(mut references: Vec<MediaReference>) -> Result<Self, MediaSequenceError> {
        references.sort_by_key(|reference| reference.order);
        let first = references.first().ok_or(MediaSequenceError::Empty)?;
        if references
            .iter()
            .any(|reference| reference.content_item_id != first.content_item_id)
        {
            return Err(MediaSequenceError::MixedContentItems);
        }
        if let Some(pair) = references
            .windows(2)
            .find(|pair| pair[0].order == pair[1].order)
        {
            return Err(MediaSequenceError::DuplicateOrder(pair[0].order));
        }
        Ok(Self(references))
    }

    pub fn content_item_id(&self) -> &ContentItemId {
        &self.0[0].content_item_id
    }

    pub fn references(&self) -> &[MediaReference] {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use af_archive::{MediaAssetId, MediaReferenceId};

    use super::*;
    use crate::MediaReferenceRole;

    fn reference(item: &str, asset: &str, order: u32) -> MediaReference {
        MediaReference {
            id: MediaReferenceId::new(&format!("{item}-{order}")).unwrap(),
            content_item_id: ContentItemId::new(item).unwrap(),
            media_asset_id: MediaAssetId::new(asset).unwrap(),
            source_media_id: None,
            role: MediaReferenceRole::Primary,
            order,
        }
    }

    #[test]
    fn sorts_by_position() {
        let sequence = MediaSequence::new(vec![
            reference("c", "z", 2),
            reference("c", "y", 0),
            reference("c", "x", 1),
        ])
        .unwrap();
        let orders: Vec<_> = sequence.references().iter().map(|r| r.order).collect();
        assert_eq!(orders, [0, 1, 2]);
        assert_eq!(sequence.content_item_id().as_str(), "af_item_c");
    }

    #[test]
    fn references_of_different_items_may_share_an_asset() {
        let one = MediaSequence::new(vec![reference("one", "shared", 0)]).unwrap();
        let two = MediaSequence::new(vec![reference("two", "shared", 0)]).unwrap();
        assert_ne!(one.content_item_id(), two.content_item_id());
        assert_eq!(
            one.references()[0].media_asset_id,
            two.references()[0].media_asset_id
        );
    }

    #[test]
    fn rejects_invalid_sequences() {
        assert_eq!(MediaSequence::new(vec![]), Err(MediaSequenceError::Empty));
        assert_eq!(
            MediaSequence::new(vec![reference("a", "x", 0), reference("b", "x", 1)]),
            Err(MediaSequenceError::MixedContentItems)
        );
        assert_eq!(
            MediaSequence::new(vec![reference("a", "x", 3), reference("a", "y", 3)]),
            Err(MediaSequenceError::DuplicateOrder(3))
        );
    }
}
