use std::borrow::Borrow;
use std::fmt;

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error(
    "source id must be lowercase ASCII letters, digits or \"-\" and start with a letter: {0:?}"
)]
pub struct InvalidSourceId(pub String);

/// Key of a source, declared by its adapter. Unlike `af_*` ids it is chosen
/// by the adapter author, so that it is the same in every archive.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub struct SourceId(String);

impl SourceId {
    pub fn new(raw: impl Into<String>) -> Result<Self, InvalidSourceId> {
        let raw = raw.into();
        let valid = raw.starts_with(|c: char| c.is_ascii_lowercase())
            && raw
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if valid {
            Ok(Self(raw))
        } else {
            Err(InvalidSourceId(raw))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SourceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Borrow<str> for SourceId {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl From<SourceId> for String {
    fn from(id: SourceId) -> Self {
        id.0
    }
}

impl TryFrom<String> for SourceId {
    type Error = InvalidSourceId;

    fn try_from(raw: String) -> Result<Self, Self::Error> {
        Self::new(raw)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_machine_readable_ids() {
        assert_eq!(SourceId::new("source-2").unwrap().as_str(), "source-2");
    }

    #[test]
    fn rejects_labels_paths_and_empty_ids() {
        for raw in ["", "Source", "my source", "../x", "2source", "-source"] {
            assert_eq!(SourceId::new(raw), Err(InvalidSourceId(raw.to_string())));
        }
    }
}
