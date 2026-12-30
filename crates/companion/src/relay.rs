use std::io::{self, Read, Write};
use std::sync::mpsc::{channel, Sender};
use std::sync::Arc;
use std::thread;

use af_protocol::{
    read_frame, write_frame, DesktopReply, ProtocolError, ProtocolErrorCode, ProtocolMessage,
};

use crate::Endpoint;

/// Relays frames between the browser and the app until one side closes.
///
/// The other direction may still be blocked in a read by then, so the caller
/// is expected to end the process. If the app is not running, the browser
/// gets an `APP_UNAVAILABLE` error.
pub fn relay(
    endpoint: &Endpoint,
    mut from_browser: impl Read + Send + 'static,
    mut to_browser: impl Write + Send + 'static,
) -> io::Result<()> {
    let connection = endpoint.connect().and_then(|stream| {
        write_frame(&mut &stream, endpoint.read_token()?.as_bytes())?;
        Ok(stream)
    });
    let Ok(stream) = connection else {
        let error = DesktopReply::Error(ProtocolError {
            code: ProtocolErrorCode::AppUnavailable,
            message: "ArchiveFlow Desktop is not running".to_string(),
        });
        let json = serde_json::to_vec(&ProtocolMessage::from(error))?;
        return write_frame(&mut to_browser, &json);
    };

    let stream = Arc::new(stream);
    let to_app = Arc::clone(&stream);
    let (finished, first_finished) = channel();
    spawn_copy(finished.clone(), move || {
        copy(&mut from_browser, &mut &*to_app)
    });
    spawn_copy(finished, move || copy(&mut &*stream, &mut to_browser));
    first_finished.recv().unwrap_or(Ok(()))
}

fn spawn_copy(
    finished: Sender<io::Result<()>>,
    copy: impl FnOnce() -> io::Result<()> + Send + 'static,
) {
    thread::spawn(move || {
        // Fails only for the direction that finishes second.
        let _ = finished.send(copy());
    });
}

fn copy(from: &mut impl Read, to: &mut impl Write) -> io::Result<()> {
    while let Some(frame) = read_frame(from)? {
        write_frame(to, &frame)?;
    }
    Ok(())
}
