use std::fs;

use af_archive::SourceAccountId;
use af_settings::{
    AccountOverrides, Quality, RemoteDeletion, Settings, SettingsError, SettingsStore,
};
use serde_json::{json, Value};
use tempfile::TempDir;

fn store() -> (TempDir, SettingsStore) {
    let directory = tempfile::tempdir().unwrap();
    let store = SettingsStore::new(directory.path().join("config/settings.json"));
    (directory, store)
}

/// Differs from the defaults in every section.
fn customized() -> Settings {
    let mut settings = Settings::default();
    settings.basic.quality = Quality::SaveSpace;
    settings.advanced.parallel_downloads = 5;
    settings.local.archive_root = Some("/home/someone/archive".into());
    settings.accounts.insert(
        SourceAccountId::new("a1").unwrap(),
        AccountOverrides {
            skip_duplicates: Some(false),
            ..Default::default()
        },
    );
    settings
}

#[test]
fn defaults_are_safe_and_valid() {
    let settings = Settings::default();
    settings.validate().unwrap();
    assert_eq!(settings.basic.quality, Quality::Maximum);
    assert_eq!(settings.basic.remote_deletion, RemoteDeletion::KeepLocal);
    assert!(settings.basic.skip_duplicates);
    assert!(settings.advanced.parallel_downloads <= 2);
    assert!(settings.advanced.min_free_space_gib > 0);
}

#[test]
fn saves_and_loads_every_section() {
    let (_directory, store) = store();
    let missing = store.load();
    assert!(missing.problem.is_none());
    assert_eq!(missing.settings, Settings::default());

    store.save(&customized()).unwrap();
    let loaded = store.load();
    assert!(loaded.problem.is_none());
    assert_eq!(loaded.settings, customized());
}

#[test]
fn missing_fields_get_their_defaults() {
    let settings =
        Settings::from_json(r#"{"version":1,"advanced":{"parallel_downloads":7}}"#).unwrap();
    let mut expected = Settings::default();
    expected.advanced.parallel_downloads = 7;
    assert_eq!(settings, expected);
}

#[test]
fn an_unusable_file_yields_defaults_and_is_kept_as_backup() {
    for content in [
        "not json",
        "{}",
        r#"{"version":99}"#,
        r#"{"version":1,"basic":{"quality":"unknown"}}"#,
        r#"{"version":1,"advanced":{"parallel_downloads":0}}"#,
    ] {
        let (directory, store) = store();
        let config = directory.path().join("config");
        fs::create_dir(&config).unwrap();
        fs::write(config.join("settings.json"), content).unwrap();

        let loaded = store.load();
        assert!(loaded.problem.is_some(), "{content}");
        assert_eq!(loaded.settings, Settings::default());

        store.save(&customized()).unwrap();
        assert_eq!(store.load().settings, customized());
        let backup = config.join("settings.invalid-1.json");
        assert_eq!(fs::read_to_string(backup).unwrap(), content);
    }
}

#[test]
fn invalid_values_are_never_written() {
    let (_directory, store) = store();
    store.save(&customized()).unwrap();
    let mut invalid = customized();
    invalid.advanced.parallel_downloads = 1_000;
    assert!(matches!(
        store.save(&invalid),
        Err(SettingsError::OutOfRange("parallel_downloads"))
    ));
    assert_eq!(store.load().settings, customized());
}

#[test]
fn an_export_contains_nothing_local() {
    let export: Value = serde_json::from_str(&customized().to_export_json().unwrap()).unwrap();
    let keys: Vec<_> = export.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["advanced", "basic", "version"]);
}

#[test]
fn an_import_keeps_local_values_and_rejects_invalid_ones() {
    let mut settings = customized();
    settings
        .import(&Settings::default().to_export_json().unwrap())
        .unwrap();
    assert_eq!(settings.basic, Settings::default().basic);
    assert_eq!(settings.local, customized().local);
    assert_eq!(settings.accounts, customized().accounts);

    let before = settings.clone();
    let invalid = json!({ "version": 1, "advanced": { "parallel_downloads": 99 } });
    assert!(settings.import(&invalid.to_string()).is_err());
    assert_eq!(settings, before);
}
