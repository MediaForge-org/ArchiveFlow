//! Drives the whole window like a user would.

use std::thread::sleep;
use std::time::Duration;

use af_desktop::{app::App, paths::AppPaths, route::Route, sources, theme};
use af_diagnostics::{ErrorClass, LogConfig, LogEvent, Logger};
use af_settings::{Quality, SettingsStore};
use eframe::egui::{Key, Vec2};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use tempfile::TempDir;

fn paths(directory: &TempDir) -> AppPaths {
    AppPaths::new(directory.path(), directory.path())
}

fn harness(size: Vec2) -> Harness<'static> {
    harness_in(size, tempfile::tempdir().unwrap())
}

/// The app keeps its files in `directory`, never in the real user folder.
fn harness_in(size: Vec2, directory: TempDir) -> Harness<'static> {
    let mut app: Option<App> = None;
    let mut harness = Harness::builder()
        .with_size(size)
        .with_context_setup(theme::apply)
        .build_ui(move |ui| {
            app.get_or_insert_with(|| {
                App::new(
                    ui.ctx().clone(),
                    sources::registry().unwrap(),
                    paths(&directory),
                    Logger::start(LogConfig::new(paths(&directory).log)).unwrap(),
                )
            })
            .show(ui);
        });
    wait_for(&mut harness, "Betriebsbereit");
    harness
}

/// Waits for the result of a worker thread.
fn wait_for(harness: &mut Harness<'_>, label: &str) {
    for _ in 0..400 {
        harness.step();
        if harness.query_by_label(label).is_some() {
            return;
        }
        sleep(Duration::from_millis(5));
    }
    panic!("{label:?} did not appear");
}

fn wide() -> Harness<'static> {
    harness(Vec2::new(1200.0, 780.0))
}

#[test]
fn every_page_is_reachable_from_the_navigation() {
    let mut harness = wide();
    for route in Route::GROUPS.concat() {
        harness
            .get_all_by_label(route.title())
            .next()
            .unwrap()
            .click();
        harness.run_steps(3);
        harness.get_by_label(route.description());
    }
}

#[test]
fn overview_lists_the_installed_sources() {
    let harness = wide();
    harness.get_by_label("Installierte Quellen");
    harness.get_by_label("Instagram");
    harness.get_by_label("noch keine");
}

#[test]
fn a_page_without_a_capable_source_says_so() {
    let mut harness = wide();
    harness.get_by_label("Stories").click();
    harness.run_steps(3);
    harness.get_by_label("Keine installierte Quelle unterstützt diesen Bereich.");
}

#[test]
fn resizing_keeps_the_page_and_the_navigation() {
    let mut harness = wide();
    harness.get_by_label("Queue").click();
    harness.run_steps(3);
    for width in [760.0, 899.0, 901.0, 1600.0] {
        harness.set_size(Vec2::new(width, 480.0));
        harness.run_steps(3);
        harness.get_by_label(Route::Queue.description());
        harness.get_by_label(Route::Posts.title());
    }
}

#[test]
fn navigation_works_with_the_keyboard() {
    let mut harness = wide();
    harness.get_by_label("Accounts").focus();
    harness.run_steps(2);
    harness.key_press(Key::Enter);
    harness.run_steps(3);
    harness.get_by_label(Route::Accounts.description());
}

#[test]
fn about_dialog_copies_the_version_and_closes_with_escape() {
    let mut harness = wide();
    harness.get_by_label("Über ArchiveFlow").click();
    harness.run_steps(3);
    harness.get_by_label("Version kopieren").click();
    harness.run_steps(3);
    harness.get_by_label("Version kopiert");

    harness.key_press(Key::Escape);
    harness.run_steps(3);
    assert!(harness.query_by_label("Version kopieren").is_none());
}

#[test]
fn settings_are_saved_to_disk_and_can_be_reset() {
    let directory = tempfile::tempdir().unwrap();
    let store = SettingsStore::new(paths(&directory).settings);
    let mut harness = harness_in(Vec2::new(1200.0, 780.0), directory);
    harness.get_by_label("Einstellungen").click();
    wait_for(&mut harness, "Duplikate überspringen");

    harness.get_by_label("Duplikate überspringen").click();
    harness.run_steps(3);
    harness.get_by_label("Speichern").click();
    wait_for(&mut harness, "Einstellungen gespeichert");
    assert!(!store.load().settings.basic.skip_duplicates);

    harness.get_by_label("Auf Standard zurücksetzen").click();
    harness.run_steps(3);
    harness.get_by_label("Speichern").click();
    for _ in 0..400 {
        harness.step();
        if store.load().settings.basic.skip_duplicates {
            return;
        }
        sleep(Duration::from_millis(5));
    }
    panic!("the defaults were not saved");
}

#[test]
fn a_damaged_settings_file_is_reported_and_does_not_stop_the_app() {
    let directory = tempfile::tempdir().unwrap();
    let log = paths(&directory).log;
    let path = paths(&directory).settings;
    std::fs::write(&path, "kaputt").unwrap();
    let mut harness = harness_in(Vec2::new(1200.0, 780.0), directory);
    harness.get_by_label("Einstellungen").click();
    wait_for(&mut harness, "Die Einstellungsdatei ist beschädigt.");

    harness.get_by_label("Speichern").click();
    wait_for(&mut harness, "Einstellungen gespeichert");
    let loaded = SettingsStore::new(path).load();
    assert!(loaded.problem.is_none());
    assert_eq!(loaded.settings.basic.quality, Quality::Maximum);

    // The writer thread is long done with the event of the first load.
    let logged = std::fs::read_to_string(log).unwrap();
    assert!(logged
        .lines()
        .map(|line| serde_json::from_str::<LogEvent>(line).unwrap())
        .any(|event| event.error_class == Some(ErrorClass::Integrity)));
}

#[test]
fn the_connection_to_the_extension_is_visible_everywhere() {
    let mut harness = wide();
    harness.get_by_label("Erweiterung nicht verbunden");
    harness.get_by_label("Einstellungen").click();
    wait_for(&mut harness, "Browser einrichten");
}
