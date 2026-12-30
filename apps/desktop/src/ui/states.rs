use eframe::egui::{RichText, Ui};

use crate::theme::color;

pub fn loading_state(ui: &mut Ui, label: &str) {
    ui.horizontal(|ui| {
        ui.spinner();
        ui.label(label);
    });
}

pub fn empty_state(ui: &mut Ui, title: &str, description: &str) {
    ui.vertical_centered(|ui| {
        ui.label(RichText::new(title).strong());
        ui.label(RichText::new(description).color(color::TEXT_MUTED));
    });
}

/// Returns `true` when the user asks to retry.
#[must_use]
pub fn error_state(ui: &mut Ui, message: &str) -> bool {
    ui.vertical_centered(|ui| {
        ui.label(RichText::new(message).color(color::ERROR));
        ui.button("Erneut versuchen").clicked()
    })
    .inner
}

#[cfg(test)]
mod tests {
    use eframe::egui::Key;
    use egui_kittest::kittest::Queryable;
    use egui_kittest::Harness;

    use super::*;

    #[test]
    fn loading_and_empty_state_show_their_texts() {
        let mut harness = Harness::new_ui(|ui| {
            loading_state(ui, "Fetching accounts…");
            empty_state(ui, "Nothing here", "Register a source to begin.");
        });
        harness.step();
        harness.get_by_label("Fetching accounts…");
        harness.get_by_label("Nothing here");
        harness.get_by_label("Register a source to begin.");
    }

    fn error_harness() -> Harness<'static, u32> {
        Harness::new_ui_state(
            |ui, retries| {
                if error_state(ui, "Could not reach the source.") {
                    *retries += 1;
                }
            },
            0,
        )
    }

    #[test]
    fn error_state_retries_on_click() {
        let mut harness = error_harness();
        harness.get_by_label("Could not reach the source.");
        harness.get_by_label("Erneut versuchen").click();
        harness.run();
        assert_eq!(*harness.state(), 1);
    }

    #[test]
    fn error_state_is_reachable_by_keyboard() {
        let mut harness = error_harness();
        harness.key_press(Key::Tab);
        harness.run();
        harness.key_press(Key::Enter);
        harness.run();
        assert_eq!(*harness.state(), 1);
    }
}
