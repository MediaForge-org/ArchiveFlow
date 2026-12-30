use eframe::egui::{Frame, RichText, Stroke, Ui};

use crate::theme::{color, font_size, space, RADIUS_CARD};

/// A bordered surface that fills the available width.
pub fn card<R>(ui: &mut Ui, title: Option<&str>, content: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::new()
        .fill(color::SURFACE)
        .stroke(Stroke::new(1.0, color::BORDER))
        .corner_radius(RADIUS_CARD)
        .inner_margin(space::L)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if let Some(title) = title {
                ui.label(RichText::new(title).size(font_size::TITLE).strong());
                ui.add_space(space::S);
            }
            content(ui)
        })
        .inner
}
