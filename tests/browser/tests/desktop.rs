use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::thread;
use std::time::Duration;

use af_browser_tests::{workspace, Chromium, EXTENSION_ID};
use serde_json::json;

const HOST_NAME: &str = "com.archiveflow.companion";

fn program(name: &str) -> PathBuf {
    let name = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    workspace()
        .join("target/debug")
        .join(name)
        .canonicalize()
        .unwrap()
}

/// The companion server of the desktop app without its window.
struct App {
    process: Child,
    output: Receiver<String>,
}

impl App {
    fn start(home: &Path) -> Self {
        let mut process = Command::new(program("examples/server"))
            .env("XDG_DATA_HOME", home)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let lines = BufReader::new(process.stdout.take().unwrap()).lines();
        let (sender, output) = channel();
        thread::spawn(move || {
            lines
                .map_while(Result::ok)
                .try_for_each(|line| sender.send(line))
        });
        let app = Self { process, output };
        app.expect("ready");
        app
    }

    fn expect(&self, text: &str) {
        loop {
            let line = self.output.recv_timeout(Duration::from_secs(10));
            if line.expect(text).contains(text) {
                return;
            }
        }
    }
}

impl Drop for App {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

/// Chromium also looks for native hosts in its profile folder.
fn register_host(profile: &Path) {
    let hosts = profile.join("NativeMessagingHosts");
    fs::create_dir(&hosts).unwrap();
    let manifest = json!({
        "name": HOST_NAME,
        "description": "test",
        "path": program("archiveflow-host"),
        "type": "stdio",
        "allowed_origins": [format!("chrome-extension://{EXTENSION_ID}/")],
    });
    fs::write(
        hosts.join(format!("{HOST_NAME}.json")),
        manifest.to_string(),
    )
    .unwrap();
}

#[test]
#[ignore = "needs Chromium"]
fn connects_to_the_app_and_reconnects_after_its_restart() {
    let chromium = Chromium::start(register_host);
    chromium.expect_status("desktop", "Nicht gestartet");

    let app = App::start(chromium.home());
    chromium.expect_status("desktop", "Verbunden (Version 0.0.0-test)");
    app.expect("source_id: \"instagram\"");

    drop(app);
    chromium.expect_status("desktop", "Nicht gestartet");

    let app = App::start(chromium.home());
    chromium.expect_status("desktop", "Verbunden (Version 0.0.0-test)");

    // Closing the browser must not leave a connection behind.
    drop(chromium);
    app.expect("Disconnected");
}
