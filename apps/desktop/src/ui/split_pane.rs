use eframe::egui::{CentralPanel, Frame, Panel, Ui};

use crate::theme::space;

const MIN_SIDE_WIDTH: f32 = 160.0;

/// Two panes with a draggable divider. `side` keeps its width when the window
/// is resized, `main` takes the rest.
pub fn split_pane(
    ui: &mut Ui,
    id: &str,
    default_side_width: f32,
    side: impl FnOnce(&mut Ui),
    main: impl FnOnce(&mut Ui),
) {
    let max_side_width = (ui.available_width() / 2.0).max(MIN_SIDE_WIDTH);
    Panel::left(id.to_owned())
        .resizable(true)
        .default_size(default_side_width)
        .size_range(MIN_SIDE_WIDTH..=max_side_width)
        .frame(Frame::new().inner_margin(space::S))
        .show(ui, side);
    CentralPanel::default()
        .frame(Frame::new().inner_margin(space::S))
        .show(ui, main);
}
