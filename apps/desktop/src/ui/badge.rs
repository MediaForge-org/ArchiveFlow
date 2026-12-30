use eframe::egui::{Color32, Sense, Ui, Vec2};

use crate::theme::{color, space};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Neutral,
    Success,
    Warning,
    Error,
}

impl Status {
    pub fn color(self) -> Color32 {
        match self {
            Self::Neutral => color::TEXT_MUTED,
            Self::Success => color::SUCCESS,
            Self::Warning => color::WARNING,
            Self::Error => color::ERROR,
        }
    }
}

/// A colored dot with text. The text carries the meaning on its own, so the
/// color is never the only signal.
pub fn status_badge(ui: &mut Ui, status: Status, label: &str) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(space::S), Sense::hover());
        ui.painter()
            .circle_filled(rect.center(), space::XS, status.color());
        ui.label(label);
    });
}
