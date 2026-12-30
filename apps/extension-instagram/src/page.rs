//! Popup and status page. The HTML files contain all elements, this module
//! only fills them.

use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlElement;

use crate::chrome::{self, RUNTIME};
use crate::status::{ExtensionStatus, Request};

/// Loads the status now and whenever the user asks for it.
#[wasm_bindgen]
pub fn show_status() {
    let reload = Closure::<dyn Fn()>::new(|| spawn_local(load()));
    element("reload").set_onclick(Some(reload.as_ref().unchecked_ref()));
    // The button exists as long as the page.
    reload.forget();
    spawn_local(load());
}

async fn load() {
    let message = element("message");
    message.set_class_name("");
    message.set_inner_text("Status wird geladen …");
    message.set_hidden(false);

    let status: Option<ExtensionStatus> = ask(Request::Status).await;
    element("details").set_hidden(status.is_none());
    let Some(status) = status else {
        message.set_class_name("error");
        message.set_inner_text("Die Erweiterung antwortet nicht. Lade sie neu.");
        return;
    };
    message.set_hidden(true);
    element("desktop").set_inner_text(&status.desktop.describe());
    let last_page = status.last_page.as_deref();
    element("last-page").set_inner_text(last_page.unwrap_or("Noch keine geöffnet"));
    element("version").set_inner_text(&status.version);
}

async fn ask(request: Request) -> Option<ExtensionStatus> {
    let runtime = RUNTIME.with(|runtime| runtime.clone());
    let reply = runtime.send_message(&chrome::to_js(&request)).await.ok()?;
    chrome::from_js(&reply)
}

fn element(id: &str) -> HtmlElement {
    web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id(id))
        .and_then(|element| element.dyn_into().ok())
        .expect("both HTML files contain the element")
}
