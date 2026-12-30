use af_diagnostics::{Classify, ErrorClass};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Stable codes every adapter maps its failures to. Callers branch on the
/// code, never on message text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SourceErrorCode {
    AuthRequired,
    AuthExpired,
    RateLimited,
    NotFound,
    UnsupportedCapability,
    NetworkError,
    /// The source answered, but not in a form the adapter understands.
    InvalidResponse,
    Cancelled,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Error, Serialize, Deserialize)]
#[error("{message}")]
pub struct SourceError {
    pub code: SourceErrorCode,
    pub message: String,
    /// Set when the source rate-limited us and named a delay.
    pub retry_after_ms: Option<u64>,
}

impl SourceError {
    pub fn new(code: SourceErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            retry_after_ms: None,
        }
    }

    pub fn rate_limited(message: impl Into<String>, retry_after_ms: Option<u64>) -> Self {
        Self {
            retry_after_ms,
            ..Self::new(SourceErrorCode::RateLimited, message)
        }
    }
}

impl Classify for SourceError {
    fn class(&self) -> ErrorClass {
        match self.code {
            SourceErrorCode::AuthRequired | SourceErrorCode::AuthExpired => ErrorClass::Session,
            SourceErrorCode::RateLimited
            | SourceErrorCode::NotFound
            | SourceErrorCode::NetworkError => ErrorClass::Network,
            SourceErrorCode::InvalidResponse => ErrorClass::Parser,
            SourceErrorCode::UnsupportedCapability
            | SourceErrorCode::Cancelled
            | SourceErrorCode::Unknown => ErrorClass::Internal,
        }
    }

    fn code(&self) -> &'static str {
        match self.code {
            SourceErrorCode::AuthRequired => "auth_required",
            SourceErrorCode::AuthExpired => "auth_expired",
            SourceErrorCode::RateLimited => "rate_limited",
            SourceErrorCode::NotFound => "not_found",
            SourceErrorCode::UnsupportedCapability => "unsupported_capability",
            SourceErrorCode::NetworkError => "network_error",
            SourceErrorCode::InvalidResponse => "invalid_response",
            SourceErrorCode::Cancelled => "cancelled",
            SourceErrorCode::Unknown => "unknown",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_code_separate_from_the_message() {
        let error = SourceError::rate_limited("too many requests", Some(5000));
        assert_eq!(error.code, SourceErrorCode::RateLimited);
        assert_eq!(error.retry_after_ms, Some(5000));
        assert_eq!(error.to_string(), "too many requests");
    }

    #[test]
    fn classifies_malformed_answers_as_parser_errors() {
        let error = SourceError::new(SourceErrorCode::InvalidResponse, "no items");
        assert_eq!(error.class(), ErrorClass::Parser);
        assert_eq!(Classify::code(&error), "invalid_response");
    }

    #[test]
    fn has_no_retry_delay_without_a_hint() {
        let error = SourceError::new(SourceErrorCode::NotFound, "no such account");
        assert_eq!(error.retry_after_ms, None);
    }
}
