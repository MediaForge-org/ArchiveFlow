use eframe::egui::{Align, Layout, RichText, Ui};

use crate::route::Route;
use crate::theme::color;

pub fn header(ui: &mut Ui, route: Route, about_open: &mut bool) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.heading(route.title());
            ui.label(RichText::new(route.description()).color(color::TEXT_MUTED));
        });
        ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
            if ui.button("Über ArchiveFlow").clicked() {
                *about_open = true;
            }
        });
    });
}
