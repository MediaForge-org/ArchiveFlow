use af_core::SourceRegistry;
use eframe::egui::Ui;

use crate::ui::{card, empty_state, table, Column};

pub fn show(ui: &mut Ui, sources: &SourceRegistry) {
    card(ui, Some("Installierte Quellen"), |ui| {
        let manifests: Vec<_> = sources.iter().map(|a| (a.manifest(), a)).collect();
        if manifests.is_empty() {
            return empty_state(
                ui,
                "Keine Quellen installiert",
                "Ohne Quelle kann ArchiveFlow keine Inhalte finden.",
            );
        }
        let columns = [
            Column::fill("Quelle"),
            Column::fixed("Version", 100.0),
            Column::fixed("Fähigkeiten", 120.0),
        ];
        table(
            ui,
            "sources",
            &columns,
            manifests.len(),
            |ui, row, column| {
                let (manifest, adapter) = &manifests[row];
                match column {
                    0 => ui.label(&manifest.display_name),
                    1 => ui.label(&manifest.adapter_version),
                    _ => ui.label(match adapter.capabilities().iter().count() {
                        0 => "noch keine".to_string(),
                        count => count.to_string(),
                    }),
                };
            },
        );
    });
}
