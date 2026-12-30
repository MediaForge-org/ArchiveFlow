//! Content of each route. Pages without a data source yet show an honest
//! empty state instead of placeholder values.

mod overview;

use af_core::SourceRegistry;
use eframe::egui::Ui;

use crate::route::Route;
use crate::ui::{card, empty_state};

pub fn show(ui: &mut Ui, route: Route, sources: &SourceRegistry) {
    if route == Route::Overview {
        return overview::show(ui, sources);
    }
    let (title, description) = if route.is_supported(sources) {
        empty_text(route)
    } else {
        (
            "Noch nicht verfügbar",
            "Keine installierte Quelle unterstützt diesen Bereich.",
        )
    };
    card(ui, None, |ui| empty_state(ui, title, description));
}

fn empty_text(route: Route) -> (&'static str, &'static str) {
    match route {
        Route::Accounts => (
            "Keine Accounts",
            "Archivierte Accounts erscheinen hier, sobald es welche gibt.",
        ),
        Route::Collections => ("Keine Collections", "Du hast noch keine Sammlung angelegt."),
        Route::Planner => ("Nichts geplant", "Es sind keine Downloads geplant."),
        Route::Queue => ("Queue ist leer", "Es warten keine Aufgaben."),
        Route::History => ("Kein Verlauf", "Es wurde noch nichts ausgeführt."),
        Route::Storage => (
            "Kein Speicherort",
            "Es ist noch kein Archivordner eingerichtet.",
        ),
        Route::Settings => (
            "Keine Einstellungen",
            "Es gibt noch nichts, das du anpassen kannst.",
        ),
        Route::Overview
        | Route::AllMedia
        | Route::Following
        | Route::Saved
        | Route::Posts
        | Route::ShortVideos
        | Route::Stories
        | Route::Highlights => (
            "Keine Einträge",
            "Archivierte Inhalte erscheinen hier, sobald es welche gibt.",
        ),
    }
}
