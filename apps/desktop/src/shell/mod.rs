//! The frame around every page: navigation, header, status bar and dialogs
//! that belong to no single page.

mod about;
mod header;
mod sidebar;
mod status_bar;

pub use about::about_dialog;
pub use header::header;
pub use sidebar::sidebar;
pub use status_bar::status_bar;
