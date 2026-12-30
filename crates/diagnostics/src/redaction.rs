use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Map, Value};

use crate::LogEvent;

const REDACTED: &str = "[redacted]";

/// Parts of names whose values are never logged. Compared in lowercase and
/// without separators, so that `Session-ID` and `sessionId` both match.
const SECRET_NAMES: [&str; 11] = [
    "cookie",
    "token",
    "password",
    "passwd",
    "secret",
    "authorization",
    "session",
    "csrf",
    "apikey",
    "credential",
    "signature",
];
const PERSONAL_NAMES: [&str; 5] = ["email", "phone", "username", "fullname", "displayname"];

static HEADER: LazyLock<Regex> =
    LazyLock::new(|| regex(r"(?im)\b((?:set-)?cookie|(?:proxy-)?authorization)\b\s*[:=][^\r\n]*"));
static BEARER: LazyLock<Regex> = LazyLock::new(|| regex(r"(?i)\b(bearer|basic)\s+[\w.~+/=-]{8,}"));
static ASSIGNMENT: LazyLock<Regex> = LazyLock::new(|| {
    regex(
        r#"(?i)([\w-]*(?:cookie|token|passw(?:or)?d|secret|session|csrf|api[_-]?key|credential|signature)[\w-]*)(["']?\s*[:=]\s*)("[^"]*"|'[^']*'|[^\s,;&"']+)"#,
    )
});
static URL_DETAILS: LazyLock<Regex> = LazyLock::new(|| {
    regex(r#"(\b[a-z][a-z0-9+.-]*://)(?:[^\s/@"']*@)?([^\s?#"']*)([?#][^\s"']*)?"#)
});
static EMAIL: LazyLock<Regex> = LazyLock::new(|| regex(r"\b[\w.+-]+@[\w-]+(?:\.[\w-]+)+\b"));
static HANDLE: LazyLock<Regex> = LazyLock::new(|| regex(r"(^|[\s(\x22'])@[\w.]+"));
/// Absolute Unix paths with at least two parts, `~/…`, drive letters and
/// network shares. Quoted paths may contain spaces.
static PATH: LazyLock<Regex> = LazyLock::new(|| {
    regex(
        r#"(^|[\s(=:])(?:"(?:~?/|[A-Za-z]:[\\/]|\\\\)[^"]+"|'(?:~?/|[A-Za-z]:[\\/]|\\\\)[^']+'|(?:~/|/[^\s/"']+/|[A-Za-z]:[\\/]|\\\\)[^\s"',;)]*)"#,
    )
});

fn regex(pattern: &str) -> Regex {
    Regex::new(pattern).expect("pattern is covered by tests")
}

/// Removes credentials and personal data. Secrets are always removed, paths
/// only if configured, because they help with storage problems.
#[derive(Debug, Clone, Copy)]
pub struct Redactor {
    pub redact_paths: bool,
}

impl Redactor {
    pub fn redact(&self, event: LogEvent) -> LogEvent {
        LogEvent {
            message: self.text(&event.message),
            fields: self.fields(event.fields),
            ..event
        }
    }

    pub fn text(&self, text: &str) -> String {
        let text = HEADER.replace_all(text, format!("$1: {REDACTED}"));
        let text = BEARER.replace_all(&text, format!("$1 {REDACTED}"));
        // Before the assignments, because queries contain some.
        let text = URL_DETAILS.replace_all(&text, "$1$2");
        let text = ASSIGNMENT.replace_all(&text, format!("$1$2{REDACTED}"));
        let text = EMAIL.replace_all(&text, REDACTED);
        let text = HANDLE.replace_all(&text, format!("$1{REDACTED}"));
        if self.redact_paths {
            PATH.replace_all(&text, "$1[path]").into_owned()
        } else {
            text.into_owned()
        }
    }

    fn fields(&self, fields: Map<String, Value>) -> Map<String, Value> {
        fields
            .into_iter()
            .map(|(name, value)| {
                let value = if is_private(&name) {
                    Value::from(REDACTED)
                } else {
                    self.value(value)
                };
                (name, value)
            })
            .collect()
    }

    fn value(&self, value: Value) -> Value {
        match value {
            Value::String(text) => Value::String(self.text(&text)),
            Value::Array(values) => values.into_iter().map(|value| self.value(value)).collect(),
            Value::Object(fields) => Value::Object(self.fields(fields)),
            other => other,
        }
    }
}

/// Whether a field of this name holds credentials.
pub fn is_secret_name(name: &str) -> bool {
    contains_any(name, &SECRET_NAMES)
}

fn is_private(name: &str) -> bool {
    is_secret_name(name) || contains_any(name, &PERSONAL_NAMES)
}

fn contains_any(name: &str, parts: &[&str]) -> bool {
    let name: String = name
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect();
    parts.iter().any(|part| name.contains(part))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::{Severity, Subsystem};

    const ALL: Redactor = Redactor { redact_paths: true };
    const KEEP_PATHS: Redactor = Redactor {
        redact_paths: false,
    };

    #[test]
    fn removes_credentials_from_text() {
        for text in [
            "request failed, Cookie: sessionid=HIDDEN; other=HIDDEN",
            "Set-Cookie: a=HIDDEN; Path=/",
            "authorization: Bearer HIDDEN.HIDDEN",
            "sent bearer HIDDENHIDDEN to server",
            "sessionid=HIDDEN",
            "{\"csrf_token\": \"HIDDEN HIDDEN\"}",
            "password: HIDDEN",
            "GET https://example.org/p/1?sig=HIDDEN&x=HIDDEN",
            "GET https://user:HIDDEN@example.org/p/1#HIDDEN",
        ] {
            for redactor in [ALL, KEEP_PATHS] {
                let redacted = redactor.text(text);
                assert!(!redacted.contains("HIDDEN"), "{text} -> {redacted}");
            }
        }
    }

    #[test]
    fn removes_personal_data_from_text() {
        assert_eq!(
            ALL.text("sync of @some.one for some.one@example.org"),
            "sync of [redacted] for [redacted]"
        );
    }

    #[test]
    fn removes_paths_only_when_configured() {
        for (text, redacted) in [
            ("open /home/someone/a.jpg failed", "open [path] failed"),
            ("open ~/a.jpg", "open [path]"),
            (r"open C:\Users\someone\a.jpg", "open [path]"),
            (r"open \\server\share\a.jpg", "open [path]"),
            ("open \"/home/some one/a.jpg\"", "open [path]"),
        ] {
            assert_eq!(ALL.text(text), redacted);
            assert_eq!(KEEP_PATHS.text(text), text);
        }
    }

    #[test]
    fn keeps_harmless_text_readable() {
        for text in [
            "downloaded 3 of 10 files in 2.5 s",
            "GET https://example.org/p/abc returned 404",
            "and/or 1/2",
        ] {
            assert_eq!(ALL.text(text), text);
        }
    }

    #[test]
    fn redacts_fields_by_name_at_any_depth() {
        let event = LogEvent::new(Severity::Info, Subsystem::Source, "x")
            .with_field("Session-ID", "HIDDEN")
            .with_field("status", 404)
            .with_field(
                "request",
                json!({ "headers": [{ "apiKey": "HIDDEN" }, "Cookie: HIDDEN"], "userName": "HIDDEN" }),
            );
        let json = serde_json::to_string(&ALL.redact(event)).unwrap();
        assert!(!json.contains("HIDDEN"), "{json}");
        assert!(json.contains("404"));
    }
}
