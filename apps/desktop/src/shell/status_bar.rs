use eframe::egui::{Frame, Margin, Panel, Ui};

use crate::companion::Companion;
use crate::health::{HealthMonitor, HealthState};
use crate::theme::{color, space};
use crate::ui::{status_badge, Status};

pub fn status_bar(ui: &mut Ui, health: &mut HealthMonitor, companion: &Companion) {
    Panel::bottom("status_bar")
        .resizable(false)
        .frame(
            Frame::new()
                .fill(color::SURFACE)
                .inner_margin(Margin::symmetric(space::L as i8, space::S as i8)),
        )
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let retry = match health.poll() {
                    HealthState::Checking => {
                        status_badge(ui, Status::Neutral, "Prüfe App-Zustand …");
                        false
                    }
                    HealthState::Healthy(_) => {
                        status_badge(ui, Status::Success, "Betriebsbereit");
                        false
                    }
                    HealthState::Failed(error) => {
                        status_badge(ui, Status::Error, &error.to_string());
                        ui.button("Erneut versuchen").clicked()
                    }
                };
                if retry {
                    health.retry();
                }
                ui.separator();
                let (status, label) = companion.status();
                status_badge(ui, status, label);
            });
        });
}
