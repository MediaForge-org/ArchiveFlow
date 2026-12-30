use serde::{Deserialize, Serialize};

/// Session state as reported by an adapter. Models only the state and never
/// carries credentials.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SessionState {
    Unauthenticated,
    Authenticated { source_account_ref: String },
    Expired { source_account_ref: String },
}
