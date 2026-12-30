//! Desktop side of the local extension ↔ desktop protocol.
//!
//! The extension uses the TypeScript counterpart in `packages/protocol`.
//! Both sides must be changed together; the wire format is JSON.

mod command;
mod dto;
mod envelope;
mod error;
mod frame;

pub use command::{DesktopReply, ExtensionCommand, Hello, Welcome};
pub use dto::{ContentReference, SourceSummary};
pub use envelope::{ProtocolMessage, PROTOCOL_VERSION};
pub use error::{ProtocolError, ProtocolErrorCode};
pub use frame::{read_frame, write_frame, MAX_FRAME_BYTES};
