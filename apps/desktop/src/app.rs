use eframe::egui::{self, CentralPanel, Frame, RichText, Ui};

use crate::health::{HealthMonitor, HealthState};
use crate::{theme, ui};

pub struct App {
    health: HealthMonitor,
}

impl App {
    pub fn new(ctx: egui::Context) -> Self {
        Self {
            health: HealthMonitor::start(ctx),
        }
    }

    fn content(&mut self, ui: &mut Ui) {
        ui.heading("ArchiveFlow");
        ui.label(
            RichText::new("Source-neutral social media archive manager.").color(theme::TEXT_MUTED),
        );
        ui.add_space(theme::SPACING);

        match self.health.poll() {
            HealthState::Checking => ui::loading_state(ui, "Checking app health…"),
            HealthState::Healthy(status) => {
                ui.label(format!("Status: ok (v{})", status.app_version))
                    .on_hover_text(format!("Build fingerprint: {}", status.build_fingerprint));
            }
            HealthState::Failed(error) => {
                if ui::error_state(ui, &error.to_string()) {
                    self.health = HealthMonitor::start(ui.ctx().clone());
                }
            }
        }

        ui.add_space(theme::SPACING);
        ui::empty_state(
            ui,
            "No sources registered yet",
            "Source adapters are registered by the app shell in a later package.",
        );
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(theme::BACKGROUND)
                    .inner_margin(theme::SPACING),
            )
            .show(ui, |ui| self.content(ui));
    }
}

#[cfg(test)]
mod tests {
    use egui_kittest::kittest::Queryable;
    use egui_kittest::Harness;

    use super::*;

    #[test]
    fn shows_health_and_an_honest_empty_state() {
        let mut app: Option<App> = None;
        let mut harness = Harness::new_ui(move |ui| {
            app.get_or_insert_with(|| App::new(ui.ctx().clone()))
                .content(ui);
        });

        let expected = format!("Status: ok (v{})", env!("CARGO_PKG_VERSION"));
        for _ in 0..200 {
            harness.step();
            if harness.query_by_label(&expected).is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }

        harness.get_by_label(&expected);
        harness.get_by_label("No sources registered yet");
    }
}
