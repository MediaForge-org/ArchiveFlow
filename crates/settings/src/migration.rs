use serde_json::Value;

use crate::SettingsError;

pub const CURRENT_VERSION: u32 = 1;

/// Brings settings of any older version to the current shape. A new version
/// adds a step here that turns version `n` into `n + 1`.
pub fn migrate(value: Value) -> Result<Value, SettingsError> {
    let version = value.get("version").and_then(Value::as_u64);
    match version {
        Some(version) if version == u64::from(CURRENT_VERSION) => Ok(value),
        Some(version) if version > u64::from(CURRENT_VERSION) => Err(SettingsError::NewerVersion),
        _ => Err(SettingsError::Malformed(serde::de::Error::custom(
            "missing or unknown settings version",
        ))),
    }
}
