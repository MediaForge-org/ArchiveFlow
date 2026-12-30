use eframe::egui::{Context, RichText};

use crate::health::{HealthMonitor, HealthState};
use crate::theme::color;
use crate::ui::{dialog, loading_state, Status, Toasts};

pub fn about_dialog(
    ctx: &Context,
    open: &mut bool,
    health: &mut HealthMonitor,
    toasts: &mut Toasts,
) {
    dialog(ctx, "about", "Über ArchiveFlow", open, |ui| {
        ui.label("Lokales Archiv für soziale Medien.");
        match health.poll() {
            HealthState::Checking => loading_state(ui, "Lade Versionsdaten …"),
            HealthState::Healthy(status) => {
                let version = format!("Version {}", status.app_version);
                ui.label(&version);
                if ui.button("Version kopieren").clicked() {
                    ui.ctx().copy_text(version);
                    toasts.push(Status::Success, "Version kopiert");
                }
            }
            HealthState::Failed(error) => {
                ui.label(RichText::new(error.to_string()).color(color::ERROR));
            }
        }
    });
}
