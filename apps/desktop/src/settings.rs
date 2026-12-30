//! Settings as the UI sees them. Files are only touched on worker threads.

use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;

use af_diagnostics::{LogEvent, Logger, Subsystem};
use af_settings::{LoadedSettings, Settings, SettingsError, SettingsStore};
use eframe::egui;

enum Event {
    Loaded(LoadedSettings),
    Saved(Settings, Result<(), SettingsError>),
}

/// What the user should be told after an event.
#[derive(Debug, PartialEq, Eq)]
pub enum Notice {
    Saved,
    SaveFailed(String),
}

/// Saved settings together with the edited, not yet saved copy.
pub struct Editor {
    saved: Settings,
    pub draft: Settings,
    /// Why the settings file could not be used.
    pub problem: Option<String>,
    pub saving: bool,
}

impl Editor {
    /// An unusable file also counts as changed, because saving repairs it.
    pub fn is_changed(&self) -> bool {
        self.draft != self.saved || self.problem.is_some()
    }

    pub fn discard(&mut self) {
        self.draft = self.saved.clone();
    }

    /// Resets what the page shows. Local values and accounts stay.
    pub fn reset_to_defaults(&mut self) {
        let defaults = Settings::default();
        self.draft.basic = defaults.basic;
        self.draft.advanced = defaults.advanced;
    }
}

pub struct SettingsState {
    store: SettingsStore,
    logger: Logger,
    ctx: egui::Context,
    sender: Sender<Event>,
    events: Receiver<Event>,
    /// `None` while loading.
    pub editor: Option<Editor>,
}

impl SettingsState {
    /// Starts loading and repaints `ctx` once the settings are available.
    pub fn start(ctx: egui::Context, store: SettingsStore, logger: Logger) -> Self {
        let (sender, events) = channel();
        let state = Self {
            store,
            logger,
            ctx,
            sender,
            events,
            editor: None,
        };
        state.spawn(|store| Event::Loaded(store.load()));
        state
    }

    pub fn save(&mut self) {
        let Some(editor) = self.editor.as_mut().filter(|editor| !editor.saving) else {
            return;
        };
        editor.saving = true;
        let settings = editor.draft.clone();
        self.spawn(move |store| {
            let result = store.save(&settings);
            Event::Saved(settings, result)
        });
    }

    /// Applies finished work. Call once per frame.
    pub fn poll(&mut self) -> Option<Notice> {
        match self.events.try_recv().ok()? {
            Event::Loaded(LoadedSettings { settings, problem }) => {
                self.apply(&settings);
                if let Some(problem) = &problem {
                    self.logger.log(LogEvent::failure(
                        Subsystem::Settings,
                        "settings file is unusable",
                        problem,
                    ));
                }
                self.editor = Some(Editor {
                    draft: settings.clone(),
                    saved: settings,
                    problem: problem.map(|problem| message(&problem)),
                    saving: false,
                });
                None
            }
            Event::Saved(settings, result) => {
                match &result {
                    Ok(()) => self.apply(&settings),
                    Err(error) => self.logger.log(LogEvent::failure(
                        Subsystem::Settings,
                        "settings could not be saved",
                        error,
                    )),
                }
                let editor = self.editor.as_mut()?;
                editor.saving = false;
                match result {
                    Ok(()) => {
                        editor.saved = settings;
                        editor.problem = None;
                        Some(Notice::Saved)
                    }
                    Err(error) => Some(Notice::SaveFailed(message(&error))),
                }
            }
        }
    }

    /// Puts settings into effect that other parts of the app depend on.
    fn apply(&self, settings: &Settings) {
        self.logger
            .set_redact_paths(settings.advanced.redact_paths_in_logs);
    }

    fn spawn(&self, work: impl FnOnce(&SettingsStore) -> Event + Send + 'static) {
        let (store, sender, ctx) = (self.store.clone(), self.sender.clone(), self.ctx.clone());
        thread::spawn(move || {
            // Sending fails only if the app was closed in the meantime.
            let _ = sender.send(work(&store));
            ctx.request_repaint();
        });
    }
}

fn message(error: &SettingsError) -> String {
    match error {
        SettingsError::Io(_) => {
            "Die Einstellungsdatei konnte nicht gelesen oder geschrieben werden."
        }
        SettingsError::Malformed(_) => "Die Einstellungsdatei ist beschädigt.",
        SettingsError::NewerVersion => {
            "Die Einstellungsdatei stammt von einer neueren ArchiveFlow-Version."
        }
        SettingsError::OutOfRange(_) => "Ein Wert liegt außerhalb des erlaubten Bereichs.",
    }
    .to_string()
}
