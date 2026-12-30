use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Domain an `ArchiveFlowId` belongs to. New entity kinds are added here as
/// the domain model grows; this list is not source-specific.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityKind {
    SourceAccount,
    ArchiveIdentity,
    ContentItem,
    MediaReference,
    MediaAsset,
    PhysicalBlob,
    TaskJob,
    Relationship,
    SyncRun,
}

impl EntityKind {
    const ALL: [Self; 9] = [
        Self::SourceAccount,
        Self::ArchiveIdentity,
        Self::ContentItem,
        Self::MediaReference,
        Self::MediaAsset,
        Self::PhysicalBlob,
        Self::TaskJob,
        Self::Relationship,
        Self::SyncRun,
    ];

    fn prefix(self) -> &'static str {
        match self {
            Self::SourceAccount => "sacc",
            Self::ArchiveIdentity => "aid",
            Self::ContentItem => "item",
            Self::MediaReference => "mref",
            Self::MediaAsset => "asset",
            Self::PhysicalBlob => "blob",
            Self::TaskJob => "task",
            Self::Relationship => "rel",
            Self::SyncRun => "sync",
        }
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ArchiveFlowIdError {
    #[error("archiveflow id must start with \"af_\", got: {0}")]
    MissingNamespace(String),
    #[error("archiveflow id has unknown entity prefix: {0}")]
    UnknownEntityPrefix(String),
    #[error("archiveflow id is missing an opaque suffix: {0}")]
    MissingSuffix(String),
    #[error("archiveflow id suffix may only contain ASCII letters, digits and \"-\": {0}")]
    InvalidSuffix(String),
    #[error("expected a {expected:?} id, got: {id}")]
    WrongEntityKind { expected: EntityKind, id: String },
}

/// A stable, source-independent identifier of the shape
/// `af_<entity>_<opaque>`, e.g. `af_item_9f2c...`. Always valid: it can only
/// be built through `new`/`parse`, and deserializing validates as well.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub struct ArchiveFlowId(String);

impl ArchiveFlowId {
    pub fn new(kind: EntityKind, opaque_suffix: &str) -> Result<Self, ArchiveFlowIdError> {
        Self::parse(&format!("af_{}_{opaque_suffix}", kind.prefix()))
    }

    pub fn parse(raw: &str) -> Result<Self, ArchiveFlowIdError> {
        let rest = raw
            .strip_prefix("af_")
            .ok_or_else(|| ArchiveFlowIdError::MissingNamespace(raw.to_string()))?;
        let (prefix, suffix) = rest
            .split_once('_')
            .filter(|(_, suffix)| !suffix.is_empty())
            .ok_or_else(|| ArchiveFlowIdError::MissingSuffix(raw.to_string()))?;

        if kind_for_prefix(prefix).is_none() {
            return Err(ArchiveFlowIdError::UnknownEntityPrefix(raw.to_string()));
        }
        if !suffix
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-')
        {
            return Err(ArchiveFlowIdError::InvalidSuffix(raw.to_string()));
        }

        Ok(Self(raw.to_string()))
    }

    pub fn kind(&self) -> EntityKind {
        self.0
            .split('_')
            .nth(1)
            .and_then(kind_for_prefix)
            .expect("ArchiveFlowId is validated on construction")
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn kind_for_prefix(prefix: &str) -> Option<EntityKind> {
    EntityKind::ALL
        .into_iter()
        .find(|kind| kind.prefix() == prefix)
}

impl std::fmt::Display for ArchiveFlowId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<ArchiveFlowId> for String {
    fn from(id: ArchiveFlowId) -> Self {
        id.0
    }
}

impl TryFrom<String> for ArchiveFlowId {
    type Error = ArchiveFlowIdError;

    fn try_from(raw: String) -> Result<Self, Self::Error> {
        Self::parse(&raw)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_and_recovers_every_entity_kind() {
        for kind in EntityKind::ALL {
            let id = ArchiveFlowId::new(kind, "abc-123").unwrap();
            assert_eq!(id.kind(), kind);
            assert_eq!(ArchiveFlowId::parse(id.as_str()), Ok(id));
        }
    }

    #[test]
    fn namespaces_ids_per_entity_kind() {
        let id = ArchiveFlowId::new(EntityKind::ContentItem, "abc123").unwrap();
        assert_eq!(id.as_str(), "af_item_abc123");
    }

    #[test]
    fn rejects_malformed_ids() {
        let raw = |s: &str| s.to_string();
        for (input, expected) in [
            (
                "item_abc123",
                ArchiveFlowIdError::MissingNamespace(raw("item_abc123")),
            ),
            // A source-flavoured prefix must never be accepted.
            (
                "af_ig_abc123",
                ArchiveFlowIdError::UnknownEntityPrefix(raw("af_ig_abc123")),
            ),
            (
                "af_item_",
                ArchiveFlowIdError::MissingSuffix(raw("af_item_")),
            ),
            ("af_item", ArchiveFlowIdError::MissingSuffix(raw("af_item"))),
            (
                "af_item_../x",
                ArchiveFlowIdError::InvalidSuffix(raw("af_item_../x")),
            ),
        ] {
            assert_eq!(ArchiveFlowId::parse(input), Err(expected));
        }
    }

    #[test]
    fn rejects_an_empty_opaque_suffix() {
        assert!(ArchiveFlowId::new(EntityKind::ContentItem, "").is_err());
    }
}
