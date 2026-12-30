use eframe::egui::{Context, Id, Modal, RichText, Ui};

use crate::theme::{font_size, space};

const WIDTH: f32 = 360.0;

/// A modal dialog. The close button, Escape and a click outside set `open`
/// to `false`.
pub fn dialog(
    ctx: &Context,
    id: &str,
    title: &str,
    open: &mut bool,
    content: impl FnOnce(&mut Ui),
) {
    let response = Modal::new(Id::unique(id)).show(ctx, |ui| {
        ui.set_width(WIDTH);
        ui.label(RichText::new(title).size(font_size::TITLE).strong());
        ui.add_space(space::S);
        content(ui);
        ui.add_space(space::M);
        ui.button("Schließen").clicked()
    });
    if response.inner || response.should_close() {
        *open = false;
    }
}
