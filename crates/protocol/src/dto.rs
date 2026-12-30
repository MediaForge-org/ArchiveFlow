//! Payload types crossing the extension boundary. They are deliberately
//! separate from the domain model, so that either can change on its own.

use serde::{Deserialize, Serialize};

/// A source as the extension sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceSummary {
    pub source_id: String,
    pub display_name: String,
    pub capabilities: Vec<String>,
}

/// Names one publication by the source's own ids. `af_*` ids never leave the
/// desktop app.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContentReference {
    pub source_id: String,
    pub source_content_id: String,
    /// `null` when the page does not reveal the account.
    pub source_account_id: Option<String>,
}

#[cfg(test)]
mod tests {
    use std::fmt::Debug;

    use serde::de::DeserializeOwned;
    use serde_json::Value;

    use super::*;

    /// The TypeScript side tests against the same file.
    const FIXTURES: &str = include_str!("../../../packages/protocol/fixtures/dto.json");

    fn assert_matches_fixture<T: Serialize + DeserializeOwned + PartialEq + Debug>(name: &str) {
        let fixtures: Value = serde_json::from_str(FIXTURES).unwrap();
        for wire in fixtures[name]["valid"].as_array().unwrap() {
            let dto: T = serde_json::from_value(wire.clone()).unwrap();
            assert_eq!(&serde_json::to_value(&dto).unwrap(), wire);
        }
        for wire in fixtures[name]["invalid"].as_array().unwrap() {
            assert!(serde_json::from_value::<T>(wire.clone()).is_err(), "{wire}");
        }
    }

    #[test]
    fn source_summary_matches_the_shared_wire_format() {
        assert_matches_fixture::<SourceSummary>("sourceSummary");
    }

    #[test]
    fn content_reference_matches_the_shared_wire_format() {
        assert_matches_fixture::<ContentReference>("contentReference");
    }
}
