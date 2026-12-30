use std::borrow::Cow;
use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("capability must be non-empty lowercase ASCII letters, digits or \"_\": {0:?}")]
pub struct InvalidCapability(pub String);

/// A granular feature a source may support. UI and core branch on these,
/// never on the source id.
///
/// The constants cover what shared code knows. A source may declare further
/// names with `new` without any change here; shared code ignores them.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub struct Capability(Cow<'static, str>);

impl Capability {
    pub const POSTS: Self = Self(Cow::Borrowed("posts"));
    pub const SHORT_VIDEO: Self = Self(Cow::Borrowed("short_video"));
    pub const STORIES: Self = Self(Cow::Borrowed("stories"));
    pub const HIGHLIGHTS: Self = Self(Cow::Borrowed("highlights"));
    pub const COMMENTS: Self = Self(Cow::Borrowed("comments"));
    pub const SAVED: Self = Self(Cow::Borrowed("saved"));
    pub const FOLLOWING: Self = Self(Cow::Borrowed("following"));
    pub const PLAYLISTS: Self = Self(Cow::Borrowed("playlists"));

    pub fn new(name: impl Into<String>) -> Result<Self, InvalidCapability> {
        let name = name.into();
        let valid = !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        if valid {
            Ok(Self(Cow::Owned(name)))
        } else {
            Err(InvalidCapability(name))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<Capability> for String {
    fn from(capability: Capability) -> Self {
        capability.0.into_owned()
    }
}

impl TryFrom<String> for Capability {
    type Error = InvalidCapability;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        Self::new(name)
    }
}

/// The declared capabilities of a source. An absent capability means
/// "unsupported" and is never an error.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceCapabilities(BTreeSet<Capability>);

impl SourceCapabilities {
    pub fn supports(&self, capability: &Capability) -> bool {
        self.0.contains(capability)
    }

    pub fn iter(&self) -> impl Iterator<Item = &Capability> {
        self.0.iter()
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
        let capabilities = SourceCapabilities::from_iter([Capability::POSTS]);
        assert!(capabilities.supports(&Capability::POSTS));
        assert!(!capabilities.supports(&Capability::PLAYLISTS));
    }

    #[test]
    fn sources_can_declare_capabilities_unknown_to_shared_code() {
        let json = r#"["communities","posts"]"#;
        let capabilities: SourceCapabilities = serde_json::from_str(json).unwrap();
        assert!(capabilities.supports(&Capability::new("communities").unwrap()));
        assert!(capabilities.supports(&Capability::POSTS));
        assert_eq!(serde_json::to_string(&capabilities).unwrap(), json);
    }

    #[test]
    fn rejects_malformed_names() {
        for name in ["", "Posts", "short video"] {
            assert_eq!(
                Capability::new(name),
                Err(InvalidCapability(name.to_string()))
            );
        }
    }
}
