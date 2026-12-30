use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// Granular features a source may support. UI and core branch on these,
/// never on the source id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    Posts,
    ShortVideo,
    Stories,
    Highlights,
    Comments,
    Saved,
    Following,
    Playlists,
}

/// The declared capabilities of a source. An absent capability means
/// "unsupported" and is never an error.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceCapabilities(BTreeSet<Capability>);

impl SourceCapabilities {
    pub fn supports(&self, capability: Capability) -> bool {
        self.0.contains(&capability)
    }
}

impl FromIterator<Capability> for SourceCapabilities {
    fn from_iter<I: IntoIterator<Item = Capability>>(capabilities: I) -> Self {
        Self(capabilities.into_iter().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supports_only_declared_capabilities() {
        let capabilities = SourceCapabilities::from_iter([Capability::Posts]);
        assert!(capabilities.supports(Capability::Posts));
        assert!(!capabilities.supports(Capability::Playlists));
    }
}
