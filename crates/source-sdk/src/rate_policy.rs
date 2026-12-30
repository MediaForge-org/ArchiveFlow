use serde::{Deserialize, Serialize};

/// Throttling hints owned by the source. The scheduler consumes this generic
/// shape and never special-cases a source id.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RatePolicyHint {
    pub max_requests_per_minute: Option<u32>,
    pub max_concurrency: Option<u32>,
    pub cooldown_ms: Option<u64>,
}
