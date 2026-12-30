//! ArchiveFlow Desktop: native egui application.
//!
//! `shell` draws the frame around the pages, `pages` the content of each
//! `Route`, and `ui` holds the shared components both are built from.

pub mod app;
pub mod companion;
pub mod health;
pub mod pages;
pub mod paths;
pub mod route;
pub mod settings;
pub mod shell;
pub mod sources;
pub mod theme;
pub mod ui;
