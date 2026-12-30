use eframe::egui::{
    Align, Button, Frame, Layout, Panel, RichText, Role, ScrollArea, Ui, Vec2, WidgetInfo,
};

use crate::route::Route;
use crate::theme::{color, font_size, space, ROW_HEIGHT};

const WIDTH: f32 = 210.0;
const COMPACT_WIDTH: f32 = 56.0;
/// Below this window width only the icons are shown.
const COMPACT_BELOW: f32 = 900.0;

pub fn sidebar(ui: &mut Ui, route: &mut Route) {
    let compact = ui.available_width() < COMPACT_BELOW;
    Panel::left("sidebar")
        .resizable(false)
        .exact_size(if compact { COMPACT_WIDTH } else { WIDTH })
        .frame(Frame::new().fill(color::SURFACE).inner_margin(space::S))
        .show(ui, |ui| {
            let title = if compact { "AF" } else { "ArchiveFlow" };
            ui.add_space(space::S);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(title).size(font_size::TITLE).strong());
            });
            ui.add_space(space::S);

            ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                ui.with_layout(Layout::top_down_justified(Align::LEFT), |ui| {
                    ui.spacing_mut().item_spacing.y = space::XS / 2.0;
                    for (index, group) in Route::GROUPS.iter().enumerate() {
                        if index > 0 {
                            ui.separator();
                        }
                        for &target in *group {
                            entry(ui, target, route, compact);
                        }
                    }
                });
            });
        });
}

fn entry(ui: &mut Ui, target: Route, route: &mut Route, compact: bool) {
    let selected = *route == target;
    let text = if compact {
        target.icon().to_string()
    } else {
        format!("{}  {}", target.icon(), target.title())
    };
    let mut response = ui.add(
        Button::selectable(selected, text)
            .min_size(Vec2::new(0.0, ROW_HEIGHT))
            .truncate(),
    );
    // Assistive technology gets the plain title, also in compact mode.
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, selected, target.title()));
    if compact {
        response = response.on_hover_text(target.title());
    }
    if response.clicked() {
        *route = target;
    }
}
