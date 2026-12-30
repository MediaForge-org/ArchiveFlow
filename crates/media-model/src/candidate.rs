use serde::{Deserialize, Serialize};

use crate::MediaKind;

/// One downloadable variant of a medium, resolved but not yet fetched
/// (Architecture Guardrail: "Discovery ≠ Acquisition"). Which candidate is
/// best is decided elsewhere, not modeled here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaCandidate {
    /// Opaque, source-defined identifier for dedup and logging.
    pub candidate_id: String,
    pub kind: MediaKind,
    /// For example `image/jpeg`; not every source exposes it before download.
    pub mime_type: Option<String>,
    pub width_px: Option<u32>,
    pub height_px: Option<u32>,
    /// Used for preflight size estimation when known ahead of download.
    pub size_bytes: Option<u64>,
    /// Source-defined label such as "1080p" or "original". Not a ranking.
    pub quality_label: Option<String>,
}
