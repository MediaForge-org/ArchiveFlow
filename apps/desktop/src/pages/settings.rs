use af_settings::{Quality, RemoteDeletion, MAX_MIN_FREE_SPACE_GIB, MAX_PARALLEL_DOWNLOADS};
use eframe::egui::{CollapsingHeader, ComboBox, DragValue, RichText, Slider, Ui};

use crate::companion::Companion;
use crate::settings::{Editor, SettingsState};
use crate::theme::{color, space};
use crate::ui::{card, loading_state, status_badge};

pub fn show(ui: &mut Ui, state: &mut SettingsState, companion: &mut Companion) {
    card(ui, Some("Browser-Erweiterung"), |ui| browser(ui, companion));
    let Some(editor) = &mut state.editor else {
        return loading_state(ui, "Lade Einstellungen …");
    };
    if let Some(problem) = &editor.problem {
        ui.label(RichText::new(problem).color(color::ERROR));
        ui.label(
            "Es gelten die Standardwerte. Beim Speichern bleibt die alte Datei als Kopie erhalten.",
        );
        ui.add_space(space::S);
    }

    card(ui, Some("Download und Archiv"), |ui| basic(ui, editor));
    card(ui, None, |ui| {
        CollapsingHeader::new("Erweitert").show(ui, |ui| advanced(ui, editor));
    });
    if actions(ui, editor) {
        state.save();
    }
}

fn browser(ui: &mut Ui, companion: &mut Companion) {
    let (status, label) = companion.status();
    status_badge(ui, status, label);
    ui.label("Einmal einrichten, damit die Erweiterung mit dieser App sprechen darf.");
    if ui
        .add_enabled_ui(!companion.setting_up, |ui| {
            ui.button("Browser einrichten").clicked()
        })
        .inner
    {
        companion.set_up_browsers();
    }
}

fn basic(ui: &mut Ui, editor: &mut Editor) {
    let basic = &mut editor.draft.basic;
    choice(
        ui,
        "Qualität",
        &mut basic.quality,
        &[
            (Quality::Maximum, "Höchste verfügbare"),
            (Quality::SaveSpace, "Speicher sparen"),
        ],
    );
    choice(
        ui,
        "In der Quelle gelöschte Inhalte",
        &mut basic.remote_deletion,
        &[
            (RemoteDeletion::KeepLocal, "Behalten und markieren"),
            (RemoteDeletion::AskToDelete, "Zum Löschen vorschlagen"),
        ],
    );
    ui.checkbox(&mut basic.skip_duplicates, "Duplikate überspringen");
}

fn advanced(ui: &mut Ui, editor: &mut Editor) {
    let advanced = &mut editor.draft.advanced;
    ui.horizontal(|ui| {
        let label = ui.label("Parallele Downloads");
        ui.add(Slider::new(
            &mut advanced.parallel_downloads,
            1..=MAX_PARALLEL_DOWNLOADS,
        ))
        .labelled_by(label.id);
    });
    ui.horizontal(|ui| {
        let label = ui.label("Mindestens frei lassen");
        ui.add(
            DragValue::new(&mut advanced.min_free_space_gib)
                .range(0..=MAX_MIN_FREE_SPACE_GIB)
                .suffix(" GiB"),
        )
        .labelled_by(label.id);
    });
    ui.checkbox(
        &mut advanced.redact_paths_in_logs,
        "Dateipfade in Logs unkenntlich machen",
    );
}

/// Returns `true` when the user wants to save.
fn actions(ui: &mut Ui, editor: &mut Editor) -> bool {
    ui.horizontal(|ui| {
        let can_change = editor.is_changed() && !editor.saving;
        let save = ui.add_enabled_ui(can_change, |ui| ui.button("Speichern").clicked());
        if ui
            .add_enabled_ui(can_change, |ui| ui.button("Verwerfen").clicked())
            .inner
        {
            editor.discard();
        }
        if ui.button("Auf Standard zurücksetzen").clicked() {
            editor.reset_to_defaults();
        }
        save.inner
    })
    .inner
}

fn choice<T: Copy + PartialEq>(ui: &mut Ui, label: &str, value: &mut T, options: &[(T, &str)]) {
    let selected = options
        .iter()
        .find(|(option, _)| option == value)
        .map_or("", |(_, text)| text);
    ui.horizontal(|ui| {
        let label_response = ui.label(label);
        ComboBox::from_id_salt(label)
            .selected_text(selected)
            .width(220.0)
            .show_ui(ui, |ui| {
                for (option, text) in options {
                    ui.selectable_value(value, *option, *text);
                }
            })
            .response
            .labelled_by(label_response.id);
    });
}
