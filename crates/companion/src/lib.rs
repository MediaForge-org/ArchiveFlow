//! Local connection between browser extensions and the desktop app.
//!
//! The browser starts the native host (`apps/native-host`) and talks to it
//! over stdin and stdout. The host only relays frames to the running app over
//! a local socket. Two checks protect that path:
//!
//! - The browser starts the host only for the extensions named in the host
//!   manifest, see `register_host`.
//! - The app accepts only connections that know a random token. It lies in a
//!   file readable by the current user and changes with every start.

mod endpoint;
mod registration;
mod relay;
mod server;

pub use endpoint::Endpoint;
pub use registration::{
    installed_browsers, register_host, BrowserProfile, RegistrationError, HOST_NAME,
};
pub use relay::relay;
pub use server::{CompanionServer, ConnectionEvent, ConnectionState, ServerError};
