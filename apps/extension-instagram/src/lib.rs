//! Browser companion for Instagram, compiled to WebAssembly.
//!
//! `static/*.js` only load this crate and forward browser events to the
//! functions exported in `background` and `page`. Decisions live in modules
//! without browser access, so that they are tested like any other Rust code.

mod background;
mod chrome;
mod conversation;
mod desktop;
mod page;
mod status;
mod visited;
