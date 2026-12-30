//! Drives the whole window like a user would.

use std::thread::sleep;
use std::time::Duration;

use af_desktop::{app::App, route::Route, sources, theme};
use eframe::egui::{Key, Vec2};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;

fn harness(size: Vec2) -> Harness<'static> {
    let mut app: Option<App> = None;
    let mut harness = Harness::builder()
        .with_size(size)
        .with_context_setup(theme::apply)
        .build_ui(move |ui| {
            app.get_or_insert_with(|| App::new(ui.ctx().clone(), sources::registry().unwrap()))
                .show(ui);
        });
    // The health check runs on a worker thread.
    for _ in 0..400 {
        harness.step();
        if harness.query_by_label("Betriebsbereit").is_some() {
            return harness;
        }
        sleep(Duration::from_millis(5));
    }
    panic!("health check did not finish");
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
