use std::collections::BTreeMap;
use std::path::PathBuf;

use af_archive::SourceAccountId;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::migration::{migrate, CURRENT_VERSION};
use crate::SettingsError;

pub const MAX_PARALLEL_DOWNLOADS: u32 = 16;
pub const MAX_MIN_FREE_SPACE_GIB: u32 = 10_000;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Quality {
    /// The best variant the source offers to the current session.
    #[default]
    Maximum,
    /// The smallest variant that is still at least Full HD.
    SaveSpace,
}

/// What happens locally when content disappears from its source.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RemoteDeletion {
    /// Archive mode: keep everything and only mark it.
    #[default]
    KeepLocal,
    /// Offer the item for deletion. Nothing is ever deleted unasked.
    AskToDelete,
}

/// Settings everyone sees.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BasicSettings {
    pub quality: Quality,
    pub remote_deletion: RemoteDeletion,
    pub skip_duplicates: bool,
}

impl Default for BasicSettings {
    fn default() -> Self {
        Self {
            quality: Quality::default(),
            remote_deletion: RemoteDeletion::default(),
            skip_duplicates: true,
        }
    }
}

/// Settings behind the "advanced" section.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AdvancedSettings {
    pub parallel_downloads: u32,
    /// Downloads stop before less than this remains free.
    pub min_free_space_gib: u32,
    /// Replace file paths in logs, because they often contain names.
    pub redact_paths_in_logs: bool,
}

impl Default for AdvancedSettings {
    fn default() -> Self {
        Self {
            parallel_downloads: 2,
            min_free_space_gib: 10,
            redact_paths_in_logs: true,
        }
    }
}

/// Values that differ for one account. `None` means "use the global value".
/// The schema exists already, nothing evaluates it yet.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AccountOverrides {
    pub quality: Option<Quality>,
    pub remote_deletion: Option<RemoteDeletion>,
    pub skip_duplicates: Option<bool>,
}

/// Values that reveal something about this computer. Never exported.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LocalSettings {
    pub archive_root: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    version: u32,
    #[serde(default)]
    pub basic: BasicSettings,
    #[serde(default)]
    pub advanced: AdvancedSettings,
    #[serde(default)]
    pub accounts: BTreeMap<SourceAccountId, AccountOverrides>,
    #[serde(default)]
    pub local: LocalSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: CURRENT_VERSION,
            basic: BasicSettings::default(),
            advanced: AdvancedSettings::default(),
            accounts: BTreeMap::new(),
            local: LocalSettings::default(),
        }
    }
}

/// The part of the settings that may leave this computer.
#[derive(Serialize)]
struct Export<'a> {
    version: u32,
    basic: &'a BasicSettings,
    advanced: &'a AdvancedSettings,
}

impl Settings {
    /// Reads settings of any supported version and validates them.
    pub fn from_json(json: &str) -> Result<Self, SettingsError> {
        let value: Value = serde_json::from_str(json).map_err(SettingsError::Malformed)?;
        let settings: Self =
            serde_json::from_value(migrate(value)?).map_err(SettingsError::Malformed)?;
        settings.validate()?;
        Ok(settings)
    }

    pub fn to_json(&self) -> Result<String, SettingsError> {
        self.validate()?;
        serde_json::to_string_pretty(self).map_err(SettingsError::Malformed)
    }

    /// Without local values and account overrides, which mean nothing in
    /// another archive.
    pub fn to_export_json(&self) -> Result<String, SettingsError> {
        self.validate()?;
        serde_json::to_string_pretty(&Export {
            version: self.version,
            basic: &self.basic,
            advanced: &self.advanced,
        })
        .map_err(SettingsError::Malformed)
    }

    /// Takes over exported settings. Everything `to_export_json` leaves out
    /// stays unchanged, and so does everything if the import is invalid.
    pub fn import(&mut self, json: &str) -> Result<(), SettingsError> {
        let imported = Self::from_json(json)?;
        self.basic = imported.basic;
        self.advanced = imported.advanced;
        Ok(())
    }

    pub fn validate(&self) -> Result<(), SettingsError> {
        if !(1..=MAX_PARALLEL_DOWNLOADS).contains(&self.advanced.parallel_downloads) {
            return Err(SettingsError::OutOfRange("parallel_downloads"));
        }
        if self.advanced.min_free_space_gib > MAX_MIN_FREE_SPACE_GIB {
            return Err(SettingsError::OutOfRange("min_free_space_gib"));
        }
        Ok(())
    }
}
