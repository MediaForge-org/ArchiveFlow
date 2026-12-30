//! Desktop side of the local extension ↔ desktop protocol.
//!
//! The extension uses the TypeScript counterpart in `packages/protocol`.
//! Both sides must be changed together; the wire format is JSON.

mod envelope;
mod error;

pub use envelope::{ProtocolMessage, PROTOCOL_VERSION};
pub use error::{ProtocolError, ProtocolErrorCode};
