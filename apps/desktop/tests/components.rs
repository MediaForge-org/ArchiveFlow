//! Behavior of shared components that no page uses in full yet.

use af_desktop::theme;
use af_desktop::ui::{progress, split_pane, table, Column, Status, Toasts};
use eframe::egui::Vec2;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;

#[test]
fn table_draws_only_visible_rows() {
    let mut drawn = 0;
    {
        let mut harness = Harness::builder()
            .with_size(Vec2::new(400.0, 300.0))
            .with_context_setup(theme::apply)
            .build_ui(|ui| {
                drawn = 0;
                table(ui, "t", &[Column::fill("Name")], 100_000, |ui, row, _| {
                    drawn += 1;
                    ui.label(format!("Zeile {row}"));
                });
            });
        harness.run_steps(3);
        harness.get_by_label("Name");
        harness.get_by_label("Zeile 0");
    }
    assert!((1..50).contains(&drawn), "{drawn} rows drawn");
}

#[test]
fn split_pane_and_progress_show_their_content() {
    let mut harness = Harness::builder()
        .with_size(Vec2::new(600.0, 300.0))
        .build_ui(|ui| {
            split_pane(
                ui,
                "split",
                200.0,
                |ui| {
                    ui.label("links");
                },
                |ui| progress(ui, "Kopiere", 1, Some(4)),
            );
        });
    harness.run_steps(3);
    harness.get_by_label("links");
    harness.get_by_label("Kopiere");
}

#[test]
fn toasts_disappear_by_themselves() {
    let mut harness = Harness::builder().with_step_dt(1.0).build_ui_state(
        |ui, toasts: &mut Toasts| toasts.show(ui.ctx()),
        Toasts::default(),
    );
    harness.state_mut().push(Status::Warning, "Achtung");
    harness.run_steps(2);
    harness.get_by_label("Achtung");
    harness.run_steps(6);
    assert!(harness.query_by_label("Achtung").is_none());
}
