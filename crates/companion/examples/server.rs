//! Runs only the companion server and prints its state changes, for tests of
//! the browser side without a window.

use af_companion::{CompanionServer, Endpoint};
use af_diagnostics::Logger;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let endpoint = Endpoint::for_user().ok_or("no home folder")?;
    CompanionServer::start(&endpoint, "0.0.0-test", Logger::disabled(), |event| {
        println!("{:?}", event.state);
    })?;
    println!("ready");
    loop {
        std::thread::park();
    }
}
