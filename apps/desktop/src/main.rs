// No additional console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use af_desktop::{app::App, paths::AppPaths, sources, theme};
use af_diagnostics::{LogConfig, Logger};
use eframe::egui::ViewportBuilder;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_app_id("com.archiveflow.desktop")
            .with_inner_size([1200.0, 780.0])
            .with_min_inner_size([760.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "ArchiveFlow",
        options,
        Box::new(|cc| {
            theme::apply(&cc.egui_ctx);
            let paths = AppPaths::for_user()?;
            // The app stays usable without a log file.
            let logger = Logger::start(LogConfig::new(paths.log.clone()))
                .unwrap_or_else(|_| Logger::disabled());
            Ok(Box::new(App::new(
                cc.egui_ctx.clone(),
                sources::registry()?,
                paths,
                logger,
            )))
        }),
    )
}
