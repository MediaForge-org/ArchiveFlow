use eframe::egui::{Align2, Area, Context, Frame, Id, Order, Vec2};

use super::{status_badge, Status};
use crate::theme::space;

const VISIBLE_SECONDS: f64 = 4.0;

struct Toast {
    status: Status,
    text: String,
    /// Set when the toast is first drawn.
    expires_at: Option<f64>,
}

/// Short notices in the bottom right corner that disappear by themselves.
/// Errors that need a reaction belong in the page, not here.
#[derive(Default)]
pub struct Toasts(Vec<Toast>);

impl Toasts {
    pub fn push(&mut self, status: Status, text: impl Into<String>) {
        self.0.push(Toast {
            status,
            text: text.into(),
            expires_at: None,
        });
    }

    pub fn show(&mut self, ctx: &Context) {
        let now = ctx.input(|input| input.time);
        for toast in &mut self.0 {
            toast.expires_at.get_or_insert(now + VISIBLE_SECONDS);
        }
        self.0
            .retain(|toast| toast.expires_at.is_none_or(|expires_at| expires_at > now));

        let next_expiry = self
            .0
            .iter()
            .filter_map(|toast| toast.expires_at)
            .min_by(f64::total_cmp);
        let Some(next_expiry) = next_expiry else {
            return;
        };
        ctx.request_repaint_after_secs((next_expiry - now) as f32);

        Area::new(Id::unique("toasts"))
            .order(Order::Tooltip)
            .anchor(Align2::RIGHT_BOTTOM, Vec2::splat(-space::L))
            .interactable(false)
            .show(ctx, |ui| {
                for toast in &self.0 {
                    Frame::popup(ui.style())
                        .show(ui, |ui| status_badge(ui, toast.status, &toast.text));
                }
            });
    }
}
