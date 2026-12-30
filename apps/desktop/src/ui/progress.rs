use eframe::egui::{ProgressBar, Ui};

use crate::theme::{color, space};

/// Progress of a counted amount. An unknown or zero `total` shows an
/// indeterminate bar instead of an invented percentage.
pub fn progress(ui: &mut Ui, label: &str, done: u64, total: Option<u64>) {
    ui.label(label);
    let bar = match fraction(done, total) {
        Some(fraction) => ProgressBar::new(fraction).text(format!("{:.0} %", fraction * 100.0)),
        None => ProgressBar::new(0.0).animate(true),
    };
    ui.add(bar.desired_height(space::L).fill(color::ACCENT));
}

fn fraction(done: u64, total: Option<u64>) -> Option<f32> {
    let total = total.filter(|&total| total > 0)?;
    Some((done as f64 / total as f64).min(1.0) as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_a_fraction_only_for_a_known_total() {
        assert_eq!(fraction(1, Some(4)), Some(0.25));
        assert_eq!(fraction(9, Some(4)), Some(1.0));
        assert_eq!(fraction(1, Some(0)), None);
        assert_eq!(fraction(1, None), None);
    }
}
