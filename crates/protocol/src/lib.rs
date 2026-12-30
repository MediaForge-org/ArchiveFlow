//! The local extension ↔ desktop protocol, used by both sides.
//!
//! The wire format is JSON. App and extension are updated independently, so
//! the files in `fixtures/` pin it. Changing them needs a new version.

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
