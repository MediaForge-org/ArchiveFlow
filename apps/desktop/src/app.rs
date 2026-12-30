use af_core::SourceRegistry;
use eframe::egui::{self, CentralPanel, Frame, ScrollArea, Ui};

use crate::health::HealthMonitor;
use crate::route::Route;
use crate::theme::{color, space};
use crate::ui::Toasts;
use crate::{pages, shell};

pub struct App {
    route: Route,
    sources: SourceRegistry,
    health: HealthMonitor,
    about_open: bool,
    toasts: Toasts,
}

impl App {
    pub fn new(ctx: egui::Context, sources: SourceRegistry) -> Self {
        Self {
            route: Route::default(),
            sources,
            health: HealthMonitor::start(ctx),
            about_open: false,
            toasts: Toasts::default(),
        }
    }

    pub fn show(&mut self, ui: &mut Ui) {
        shell::sidebar(ui, &mut self.route);
        shell::status_bar(ui, &mut self.health);
        CentralPanel::default()
            .frame(Frame::new().fill(color::BACKGROUND).inner_margin(space::L))
            .show(ui, |ui| {
                shell::header(ui, self.route, &mut self.about_open);
                ui.add_space(space::M);
                // One scroll position per page.
                ScrollArea::vertical()
                    .id_salt(self.route)
                    .auto_shrink(false)
                    .show(ui, |ui| pages::show(ui, self.route, &self.sources));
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
