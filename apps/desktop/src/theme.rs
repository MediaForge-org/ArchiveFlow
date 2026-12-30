//! Design tokens of the dark default theme.

use eframe::egui::{Color32, Context, Theme};

pub const BACKGROUND: Color32 = Color32::from_rgb(11, 17, 24);
pub const TEXT: Color32 = Color32::from_rgb(230, 237, 243);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(139, 152, 165);
pub const ERROR: Color32 = Color32::from_rgb(248, 113, 113);
pub const SPACING: f32 = 20.0;

pub fn apply(ctx: &Context) {
    ctx.set_theme(Theme::Dark);
    ctx.style_mut_of(Theme::Dark, |style| {
        style.visuals.panel_fill = BACKGROUND;
        style.visuals.override_text_color = Some(TEXT);
    });
}
