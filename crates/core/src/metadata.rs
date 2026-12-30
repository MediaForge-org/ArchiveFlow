use std::collections::BTreeSet;
use std::path::PathBuf;

use af_archive::{ContentItemId, SourceId};
use af_source_sdk::CoreMetadata;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use thiserror::Error;

/// Fields only one source knows, kept under its namespace. New platform
/// fields end up here and never change the core model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceMetadata {
    pub namespace: SourceId,
    pub fields: Map<String, Value>,
}

/// Points to a raw source response stored as a file. The payload itself is
/// never part of the model or the database.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RawPayloadRef {
    /// Relative to the storage root.
    pub relative_path: PathBuf,
    /// Lowercase-hex SHA-256 of the stored file.
    pub content_hash: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("rating must be between 1 and 5, got {0}")]
pub struct InvalidRating(pub u8);

/// A user rating from 1 to 5.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(into = "u8", try_from = "u8")]
pub struct Rating(u8);

impl From<Rating> for u8 {
    fn from(rating: Rating) -> Self {
        rating.0
    }
}

impl TryFrom<u8> for Rating {
    type Error = InvalidRating;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        if (1..=5).contains(&value) {
            Ok(Self(value))
        } else {
            Err(InvalidRating(value))
        }
    }
}

/// Written only by the user, never by an adapter or a sync.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserMetadata {
    pub tags: BTreeSet<String>,
    pub rating: Option<Rating>,
    pub favorite: bool,
    pub note: Option<String>,
}

/// All metadata layers of one content item, strictly separated.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentMetadata {
    pub content_item_id: ContentItemId,
    pub core: CoreMetadata,
    pub source: SourceMetadata,
    pub raw_payload: Option<RawPayloadRef>,
    pub user: UserMetadata,
}
