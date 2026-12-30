use serde::{Deserialize, Serialize};

/// Source-neutral shape of a publication. What a source calls it belongs in
/// its source metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContentKind {
    ImagePost,
    VideoPost,
    ShortVideo,
    /// Published for a limited time only.
    Ephemeral,
    /// Several media in a fixed order, images and videos may be mixed.
    Gallery,
    Article,
    Comment,
    Other,
}
