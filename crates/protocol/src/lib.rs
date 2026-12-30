//! Desktop side of the local extension ↔ desktop protocol.
//!
//! The extension uses the TypeScript counterpart in `packages/protocol`.
//! Both sides must be changed together; the wire format is JSON.

mod dto;
mod envelope;
mod error;

pub use dto::{ContentReference, SourceSummary};
pub use envelope::{ProtocolMessage, PROTOCOL_VERSION};
pub use error::{ProtocolError, ProtocolErrorCode};
