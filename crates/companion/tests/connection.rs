use std::io::{self, pipe, PipeReader, PipeWriter};
use std::sync::mpsc::{channel, Receiver};
use std::thread::{spawn, JoinHandle};
use std::time::Duration;

use af_companion::{
    register_host, relay, BrowserProfile, CompanionServer, ConnectionState, Endpoint,
    RegistrationError, ServerError, HOST_NAME,
};
use af_diagnostics::Logger;
use af_protocol::{read_frame, write_frame, Hello};
use serde_json::{json, Value};
use tempfile::TempDir;

const TIMEOUT: Duration = Duration::from_secs(5);

fn endpoint() -> (TempDir, Endpoint) {
    let directory = tempfile::tempdir().unwrap();
    let endpoint = Endpoint::new(directory.path().join("companion"));
    (directory, endpoint)
}

fn start(endpoint: &Endpoint) -> Receiver<ConnectionState> {
    let (sender, states) = channel();
    CompanionServer::start(endpoint, "1.2.3", Logger::disabled(), move |event| {
        let _ = sender.send(event.state);
    })
    .unwrap();
    states
}

/// Takes the place of the browser.
struct Browser {
    to_host: PipeWriter,
    from_host: PipeReader,
    host: JoinHandle<io::Result<()>>,
}

impl Browser {
    fn open(endpoint: &Endpoint) -> Self {
        let (host_input, to_host) = pipe().unwrap();
        let (from_host, host_output) = pipe().unwrap();
        let endpoint = endpoint.clone();
        let host = spawn(move || relay(&endpoint, host_input, host_output));
        Self {
            to_host,
            from_host,
            host,
        }
    }

    fn send(&mut self, message: &Value) {
        write_frame(&mut self.to_host, message.to_string().as_bytes()).unwrap();
    }

    fn receive(&mut self) -> Value {
        let frame = read_frame(&mut self.from_host).unwrap().unwrap();
        serde_json::from_slice(&frame).unwrap()
    }

    fn request(&mut self, message: &Value) -> Value {
        self.send(message);
        self.receive()
    }
}

fn hello(version: u32) -> Value {
    json!({
        "version": version,
        "type": "hello",
        "payload": { "extensionVersion": "0.1.0", "sourceId": "dummy", "capabilities": [] },
    })
}

fn heartbeat() -> Value {
    json!({ "version": 1, "type": "heartbeat", "payload": null })
}

#[test]
fn an_extension_connects_and_keeps_the_connection_alive() {
    let (_directory, endpoint) = endpoint();
    let states = start(&endpoint);
    let mut browser = Browser::open(&endpoint);

    let welcome = browser.request(&hello(1));
    assert_eq!(welcome["type"], "welcome");
    assert_eq!(welcome["payload"]["appVersion"], "1.2.3");
    assert_eq!(
        states.recv_timeout(TIMEOUT).unwrap(),
        ConnectionState::Connected(Hello {
            extension_version: "0.1.0".to_string(),
            source_id: "dummy".to_string(),
            capabilities: vec![],
        })
    );
    assert_eq!(browser.request(&heartbeat())["type"], "heartbeat.ack");

    drop(browser.to_host);
    browser.host.join().unwrap().unwrap();
}

#[test]
fn an_incompatible_version_is_turned_away() {
    let (_directory, endpoint) = endpoint();
    let states = start(&endpoint);
    let mut browser = Browser::open(&endpoint);
    let reply = browser.request(&hello(2));
    assert_eq!(reply["payload"]["code"], "UNSUPPORTED");
    assert_eq!(
        states.recv_timeout(TIMEOUT).unwrap(),
        ConnectionState::Incompatible
    );
    browser.host.join().unwrap().unwrap();
}

#[test]
fn unknown_commands_and_a_missing_hello_end_the_connection() {
    let (_directory, endpoint) = endpoint();
    let states = start(&endpoint);
    let command = json!({ "version": 1, "type": "shell.run", "payload": { "command": "ls" } });
    for message in [command, heartbeat(), json!("text")] {
        let mut browser = Browser::open(&endpoint);
        let reply = browser.request(&message);
        assert_eq!(reply["payload"]["code"], "VALIDATION", "{message}");
        browser.host.join().unwrap().unwrap();
    }
    assert!(states.try_recv().is_err());
}

#[test]
fn the_browser_learns_that_the_app_is_not_running() {
    let (_directory, endpoint) = endpoint();
    let mut browser = Browser::open(&endpoint);
    assert_eq!(browser.receive()["payload"]["code"], "APP_UNAVAILABLE");
}

#[test]
fn a_wrong_token_is_rejected() {
    let (_directory, endpoint) = endpoint();
    let states = start(&endpoint);
    std::fs::write(endpoint.directory().join("token"), "0".repeat(64)).unwrap();
    let mut browser = Browser::open(&endpoint);
    assert_eq!(browser.receive()["payload"]["code"], "UNAUTHORIZED");
    assert!(states.try_recv().is_err());
}

#[test]
fn a_second_app_does_not_take_over_the_connection() {
    let (_directory, endpoint) = endpoint();
    let _states = start(&endpoint);
    let second = CompanionServer::start(&endpoint, "1.2.3", Logger::disabled(), |_| {});
    assert!(matches!(second, Err(ServerError::AlreadyRunning)));
}

#[cfg(unix)]
#[test]
fn a_leftover_socket_does_not_prevent_a_start_and_files_are_private() {
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::UnixListener;

    let (_directory, endpoint) = endpoint();
    std::fs::create_dir_all(endpoint.directory()).unwrap();
    drop(UnixListener::bind(endpoint.directory().join("app.sock")).unwrap());
    let _states = start(&endpoint);

    let mode = |path: &std::path::Path| path.metadata().unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(endpoint.directory()), 0o700);
    assert_eq!(mode(&endpoint.directory().join("token")), 0o600);
}

#[test]
fn registration_names_only_the_given_extensions() {
    let directory = tempfile::tempdir().unwrap();
    let host = directory.path().join("host");
    let browser = BrowserProfile {
        name: "Test",
        directory: directory.path().join("browser"),
    };
    let browsers = [browser.clone()];
    assert!(matches!(
        register_host(&browsers, &host, &["abc"]),
        Err(RegistrationError::MissingHost)
    ));
    std::fs::write(&host, "").unwrap();
    assert!(matches!(
        register_host(&[], &host, &["abc"]),
        Err(RegistrationError::NoBrowser)
    ));

    register_host(&browsers, &host, &["abc"]).unwrap();
    let path = browser
        .directory
        .join(format!("NativeMessagingHosts/{HOST_NAME}.json"));
    let manifest: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(manifest["name"], HOST_NAME);
    assert_eq!(
        manifest["allowed_origins"],
        json!(["chrome-extension://abc/"])
    );
}
