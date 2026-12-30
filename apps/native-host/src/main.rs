//! Started by the browser. Relays messages between an extension and the
//! running desktop app and knows nothing about their content.

// The browser owns stdin and stdout, a console window would only flash up.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::io::{stdin, stdout, Error, ErrorKind};

use af_companion::{relay, Endpoint};

fn main() -> std::io::Result<()> {
    let endpoint =
        Endpoint::for_user().ok_or_else(|| Error::new(ErrorKind::NotFound, "no home folder"))?;
    // Returning ends the process and with it the direction still blocked.
    relay(&endpoint, stdin(), stdout())
}
