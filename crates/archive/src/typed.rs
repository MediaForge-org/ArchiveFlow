use serde::{Deserialize, Serialize};

use crate::{ArchiveFlowId, ArchiveFlowIdError, EntityKind};

/// Defines one id newtype per entity kind, so that e.g. a `MediaAssetId` can
/// never be passed where a `ContentItemId` is expected.
macro_rules! typed_ids {
    ($($name:ident => $kind:ident),+ $(,)?) => {$(
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(into = "ArchiveFlowId", try_from = "ArchiveFlowId")]
        pub struct $name(ArchiveFlowId);

        impl $name {
            pub fn new(opaque_suffix: &str) -> Result<Self, ArchiveFlowIdError> {
                ArchiveFlowId::new(EntityKind::$kind, opaque_suffix).map(Self)
            }

            pub fn as_str(&self) -> &str {
                self.0.as_str()
            }
        }

        impl From<$name> for ArchiveFlowId {
            fn from(id: $name) -> Self {
                id.0
            }
        }

        impl TryFrom<ArchiveFlowId> for $name {
            type Error = ArchiveFlowIdError;

            fn try_from(id: ArchiveFlowId) -> Result<Self, Self::Error> {
                if id.kind() == EntityKind::$kind {
                    Ok(Self(id))
                } else {
                    Err(ArchiveFlowIdError::WrongEntityKind {
                        expected: EntityKind::$kind,
                        id: id.into(),
                    })
                }
            }
        }
    )+};
}

typed_ids! {
    SourceAccountId => SourceAccount,
    ArchiveIdentityId => ArchiveIdentity,
    ContentItemId => ContentItem,
    MediaReferenceId => MediaReference,
    MediaAssetId => MediaAsset,
    PhysicalBlobId => PhysicalBlob,
    TaskJobId => TaskJob,
    RelationshipId => Relationship,
    SyncRunId => SyncRun,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_back_from_the_untyped_id() {
        let id = ContentItemId::new("abc").unwrap();
        assert_eq!(
            ContentItemId::try_from(ArchiveFlowId::from(id.clone())),
            Ok(id)
        );
    }

    #[test]
    fn rejects_an_id_of_another_entity_kind() {
        let asset: ArchiveFlowId = MediaAssetId::new("abc").unwrap().into();
        assert_eq!(
            ContentItemId::try_from(asset),
            Err(ArchiveFlowIdError::WrongEntityKind {
                expected: EntityKind::ContentItem,
                id: "af_asset_abc".to_string(),
            })
        );
    }
}
