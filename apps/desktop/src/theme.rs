//! Design tokens of the dark default theme and their mapping to egui.

use eframe::egui::{
    Color32, Context, CornerRadius, FontDefinitions, FontFamily, FontId, Stroke, TextStyle, Theme,
    Vec2,
};

/// Surfaces, text and status colors.
pub mod color {
    use super::Color32;

    pub const BACKGROUND: Color32 = Color32::from_rgb(11, 17, 24);
    pub const SURFACE: Color32 = Color32::from_rgb(17, 24, 33);
    pub const SURFACE_RAISED: Color32 = Color32::from_rgb(26, 35, 47);
    pub const BORDER: Color32 = Color32::from_rgb(36, 47, 61);

    pub const TEXT: Color32 = Color32::from_rgb(230, 237, 243);
    pub const TEXT_MUTED: Color32 = Color32::from_rgb(139, 152, 165);

    pub const ACCENT: Color32 = Color32::from_rgb(47, 129, 247);
    pub const ACCENT_SURFACE: Color32 = Color32::from_rgb(18, 58, 112);
    pub const FOCUS: Color32 = Color32::from_rgb(121, 184, 255);

    pub const SUCCESS: Color32 = Color32::from_rgb(74, 194, 107);
    pub const WARNING: Color32 = Color32::from_rgb(227, 160, 48);
    pub const ERROR: Color32 = Color32::from_rgb(248, 113, 113);
}

/// Distances in points.
pub mod space {
    pub const XS: f32 = 4.0;
    pub const S: f32 = 8.0;
    pub const M: f32 = 12.0;
    pub const L: f32 = 20.0;
}

pub mod font_size {
    pub const SMALL: f32 = 12.0;
    pub const BODY: f32 = 14.0;
    pub const TITLE: f32 = 16.0;
    pub const HEADING: f32 = 22.0;
}

pub const RADIUS: u8 = 6;
pub const RADIUS_CARD: u8 = 8;
pub const FOCUS_WIDTH: f32 = 2.0;
/// Height of clickable rows and table rows.
pub const ROW_HEIGHT: f32 = 30.0;

pub fn apply(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    ctx.set_fonts(fonts);

    ctx.set_theme(Theme::Dark);
    ctx.style_mut_of(Theme::Dark, |style| {
        style.text_styles = [
            (TextStyle::Small, font_size::SMALL, FontFamily::Proportional),
            (TextStyle::Body, font_size::BODY, FontFamily::Proportional),
            (TextStyle::Button, font_size::BODY, FontFamily::Proportional),
            (
                TextStyle::Heading,
                font_size::HEADING,
                FontFamily::Proportional,
            ),
            (TextStyle::Monospace, font_size::BODY, FontFamily::Monospace),
        ]
        .into_iter()
        .map(|(text_style, size, family)| (text_style, FontId::new(size, family)))
        .collect();
        style.spacing.item_spacing = Vec2::splat(space::S);
        style.spacing.button_padding = Vec2::new(space::M, space::XS);

        let visuals = &mut style.visuals;
        visuals.panel_fill = color::BACKGROUND;
        visuals.window_fill = color::SURFACE;
        visuals.window_stroke = Stroke::new(1.0, color::BORDER);
        visuals.extreme_bg_color = color::SURFACE_RAISED;
        visuals.override_text_color = Some(color::TEXT);
        visuals.hyperlink_color = color::ACCENT;
        visuals.selection.bg_fill = color::ACCENT_SURFACE;
        visuals.selection.stroke = Stroke::new(1.0, color::TEXT);

        let widgets = &mut visuals.widgets;
        widgets.noninteractive.bg_stroke = Stroke::new(1.0, color::BORDER);
        widgets.inactive.weak_bg_fill = color::SURFACE_RAISED;
        widgets.hovered.weak_bg_fill = color::BORDER;
        // egui draws focused widgets with the `active` visuals.
        widgets.active.bg_stroke = Stroke::new(FOCUS_WIDTH, color::FOCUS);
        for widget in [
            &mut widgets.noninteractive,
            &mut widgets.inactive,
            &mut widgets.hovered,
            &mut widgets.active,
            &mut widgets.open,
        ] {
            widget.corner_radius = CornerRadius::same(RADIUS);
        }
    });
}
