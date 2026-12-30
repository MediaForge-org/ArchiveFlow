//! Versioned application settings: schema, defaults, validation and storage.
//!
//! `Settings::default()` is the only place that defines default values.

mod error;
mod migration;
mod model;
mod store;

pub use error::SettingsError;
pub use model::{
    AccountOverrides, AdvancedSettings, BasicSettings, LocalSettings, Quality, RemoteDeletion,
    Settings, MAX_MIN_FREE_SPACE_GIB, MAX_PARALLEL_DOWNLOADS,
};
pub use store::{LoadedSettings, SettingsStore};
