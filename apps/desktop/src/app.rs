use af_core::SourceRegistry;
use af_diagnostics::{LogEvent, Logger, Severity, Subsystem};
use af_settings::SettingsStore;
use eframe::egui::{self, CentralPanel, Frame, ScrollArea, Ui};

use crate::companion::Companion;
use crate::health::HealthMonitor;
use crate::paths::AppPaths;
use crate::route::Route;
use crate::settings::{Notice, SettingsState};
use crate::theme::{color, space};
use crate::ui::{Status, Toasts};
use crate::{pages, shell};

pub struct App {
    route: Route,
    sources: SourceRegistry,
    health: HealthMonitor,
    settings: SettingsState,
    companion: Companion,
    about_open: bool,
    toasts: Toasts,
}

impl App {
    pub fn new(
        ctx: egui::Context,
        sources: SourceRegistry,
        paths: AppPaths,
        logger: Logger,
    ) -> Self {
        logger.log(
            LogEvent::new(Severity::Info, Subsystem::App, "app started")
                .with_field("version", env!("CARGO_PKG_VERSION")),
        );
        let health = HealthMonitor::start(ctx.clone(), paths.database, &sources, logger.clone());
        let companion = Companion::start(ctx.clone(), paths.companion, logger.clone());
        Self {
            companion,
            route: Route::default(),
            sources,
            health,
            settings: SettingsState::start(ctx, SettingsStore::new(paths.settings), logger),
            about_open: false,
            toasts: Toasts::default(),
        }
    }

    pub fn show(&mut self, ui: &mut Ui) {
        match self.settings.poll() {
            Some(Notice::Saved) => self
                .toasts
                .push(Status::Success, "Einstellungen gespeichert"),
            Some(Notice::SaveFailed(message)) => self.toasts.push(Status::Error, message),
            None => {}
        }
        match self.companion.poll() {
            Some(Ok(message)) => self.toasts.push(Status::Success, message),
            Some(Err(message)) => self.toasts.push(Status::Error, message),
            None => {}
        }
        shell::sidebar(ui, &mut self.route);
        shell::status_bar(ui, &mut self.health, &self.companion);
        CentralPanel::default()
            .frame(Frame::new().fill(color::BACKGROUND).inner_margin(space::L))
            .show(ui, |ui| {
                shell::header(ui, self.route, &mut self.about_open);
                ui.add_space(space::M);
                // One scroll position per page.
                ScrollArea::vertical()
                    .id_salt(self.route)
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        pages::show(
                            ui,
                            self.route,
                            &self.sources,
                            &mut self.settings,
                            &mut self.companion,
                        )
                    });
            });
        if self.about_open {
            shell::about_dialog(
                ui.ctx(),
                &mut self.about_open,
                &mut self.health,
                &mut self.toasts,
            );
        }
        self.toasts.show(ui.ctx());
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}
