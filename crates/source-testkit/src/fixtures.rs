//! Rules for the files in `tests/fixtures`: synthetic, no credentials, no
//! real accounts and no address that leads to a real server.

use std::fs;
use std::io;
use std::path::Path;

use af_diagnostics::{is_secret_name, Redactor};
use serde_json::Value;

/// Reserved for documentation by RFC 2606.
const EXAMPLE_HOST: &str = "example.org";
const USERNAME_FIELDS: [&str; 2] = ["username", "handle"];
const USERNAME_PREFIX: &str = "example_";

/// Returns every violation below `directory`, empty if all is well.
pub fn violations(directory: &Path) -> io::Result<Vec<String>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            found.extend(violations(&path)?);
            continue;
        }
        let problems = match serde_json::from_slice(&fs::read(&path)?) {
            Ok(value) => check(&value),
            Err(_) => vec!["is not JSON".to_string()],
        };
        found.extend(
            problems
                .into_iter()
                .map(|problem| format!("{}: {problem}", path.display())),
        );
    }
    Ok(found)
}

/// Messages name the field, never the value, because it may be a secret.
pub fn check(value: &Value) -> Vec<String> {
    let mut problems = Vec::new();
    visit("", value, &mut problems);
    problems
}

fn visit(name: &str, value: &Value, problems: &mut Vec<String>) {
    match value {
        Value::Object(fields) => {
            for (name, value) in fields {
                if is_secret_name(name) || name.to_lowercase().contains("header") {
                    problems.push(format!("field {name:?} may hold credentials"));
                }
                visit(name, value, problems);
            }
        }
        Value::Array(values) => values.iter().for_each(|value| visit(name, value, problems)),
        Value::String(text) => {
            let redactor = Redactor { redact_paths: true };
            if redactor.text(text) != *text {
                problems.push(format!("field {name:?} contains private data"));
            }
            if hosts(text).any(|host| !is_example_host(host)) {
                problems.push(format!("field {name:?} links to a real server"));
            }
            if USERNAME_FIELDS.contains(&name) && !text.starts_with(USERNAME_PREFIX) {
                problems.push(format!(
                    "field {name:?} must start with {USERNAME_PREFIX:?}"
                ));
            }
        }
        _ => {}
    }
}

fn hosts(text: &str) -> impl Iterator<Item = &str> {
    text.split("://").skip(1).map(|rest| {
        rest.split(['/', ':', '?', '#', ' ', '"'])
            .next()
            .unwrap_or("")
    })
}

fn is_example_host(host: &str) -> bool {
    host == EXAMPLE_HOST || host.ends_with(&format!(".{EXAMPLE_HOST}"))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn accepts_synthetic_data() {
        let value = json!({
            "username": "example_one",
            "url": "https://media.example.org/a.jpg",
            "next_max_id": "abc",
        });
        assert_eq!(check(&value), Vec::<String>::new());
    }

    #[test]
    fn rejects_credentials_and_real_data_without_repeating_them() {
        for value in [
            json!({ "sessionid": "HIDDEN" }),
            json!({ "request": [{ "headers": {} }] }),
            json!({ "note": "Cookie: a=HIDDEN" }),
            json!({ "url": "https://media.example.org/a.jpg?sig=HIDDEN" }),
            json!({ "url": "https://HIDDEN.example.com/a.jpg" }),
            json!({ "url": "https://HIDDENexample.org/a.jpg" }),
            json!({ "user": { "username": "HIDDEN" } }),
            json!({ "text": "mail HIDDEN@example.org" }),
        ] {
            let problems = check(&value);
            assert!(!problems.is_empty(), "{value}");
            assert!(!problems.join(" ").contains("HIDDEN"), "{problems:?}");
        }
    }
}
