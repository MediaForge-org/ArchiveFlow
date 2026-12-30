//! Runs a `Conversation` over a native messaging port.
//!
//! While it is open, the port keeps the service worker alive. After it closes,
//! the worker may stop, so retries are up to an alarm and to whoever asks for
//! the state.

use std::cell::RefCell;

use af_protocol::ProtocolMessage;
use futures_channel::oneshot;
use wasm_bindgen::prelude::*;

use crate::chrome::{self, Port, RUNTIME};
use crate::conversation::{Conversation, Step, TICK_MS};
use crate::status::DesktopState;

/// Name under which the native host is registered in the browser.
const HOST_NAME: &str = "com.archiveflow.companion";

struct Connection {
    conversation: Conversation,
    port: Port,
    timer: i32,
    /// The browser calls them as long as the connection exists.
    _callbacks: [Closure<dyn FnMut(JsValue)>; 3],
}

impl Drop for Connection {
    fn drop(&mut self) {
        chrome::clear_interval(self.timer);
        self.port.disconnect();
    }
}

thread_local! {
    static CONNECTION: RefCell<Option<Connection>> = const { RefCell::new(None) };
    static WAITING: RefCell<Vec<oneshot::Sender<DesktopState>>> = const { RefCell::new(Vec::new()) };
}

/// Connects if necessary and returns the outcome.
pub async fn state() -> DesktopState {
    let known = CONNECTION
        .with_borrow_mut(|connection| connection.get_or_insert_with(open).conversation.state());
    if let Some(state) = known {
        return state;
    }
    let (sender, outcome) = oneshot::channel();
    WAITING.with_borrow_mut(|waiting| waiting.push(sender));
    outcome.await.unwrap_or(DesktopState::Failed)
}

fn open() -> Connection {
    let port = RUNTIME.with(|runtime| runtime.connect_native(HOST_NAME));
    let on_message = Closure::new(|message| {
        let json = chrome::to_json(&message).unwrap_or_default();
        advance(|conversation| conversation.receive(&json));
    });
    let on_disconnect = Closure::new(|_| {
        // Reading the error also marks it as handled.
        let error = RUNTIME.with(|runtime| runtime.last_error());
        let reason = error.map(|error| String::from(error.message()));
        advance(|conversation| Step::Close(conversation.closed(&reason.unwrap_or_default())));
    });
    let on_tick = Closure::new(|_| advance(Conversation::tick));
    port.on_message().add_listener(function(&on_message));
    port.on_disconnect().add_listener(function(&on_disconnect));
    send(&port, &Conversation::greeting(chrome::extension_version()));
    Connection {
        conversation: Conversation::default(),
        port,
        timer: chrome::set_interval(function(&on_tick), TICK_MS),
        _callbacks: [on_message, on_disconnect, on_tick],
    }
}

/// Lets the conversation react to an event and carries out its decision.
fn advance(react: impl FnOnce(&mut Conversation) -> Step) {
    let state = CONNECTION.with_borrow_mut(|slot| {
        let connection = slot.as_mut()?;
        match react(&mut connection.conversation) {
            Step::Wait => connection.conversation.state(),
            Step::Send(message) => {
                send(&connection.port, &message);
                None
            }
            Step::Close(state) => {
                *slot = None;
                Some(state)
            }
        }
    });
    if let Some(state) = state {
        for waiting in WAITING.take() {
            // Fails only if nobody is interested in the answer any more.
            let _ = waiting.send(state.clone());
        }
    }
}

fn send(port: &Port, message: &ProtocolMessage) {
    port.post_message(&chrome::to_js(message));
}

fn function(callback: &Closure<dyn FnMut(JsValue)>) -> &js_sys::Function {
    callback.as_ref().unchecked_ref()
}
