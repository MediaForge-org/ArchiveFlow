//! Service worker. Every exported function handles one browser event.

use serde_json::json;
use wasm_bindgen::prelude::*;

use crate::chrome;
use crate::desktop;
use crate::status::{ExtensionStatus, Request};
use crate::visited::page_path;

const LAST_PAGE: &str = "lastPage";

#[wasm_bindgen]
pub async fn start() {
    chrome::create_alarm(
        "reconnect",
        &chrome::to_js(&json!({ "periodInMinutes": 1 })),
    );
    connect().await;
}

#[wasm_bindgen]
pub async fn connect() {
    desktop::state().await;
}

/// Answers a page of this extension. Unknown questions get no answer.
#[wasm_bindgen]
pub async fn answer(message: JsValue) -> JsValue {
    match chrome::from_js(&message) {
        Some(Request::Status) => chrome::to_js(&ExtensionStatus {
            version: chrome::extension_version(),
            desktop: desktop::state().await,
            last_page: last_page().await,
        }),
        None => JsValue::NULL,
    }
}

/// Chrome may stop the service worker at any time, so the page is not kept in
/// memory. Session storage is cleared when the browser closes.
#[wasm_bindgen]
pub async fn page_changed(url: String) -> Result<(), JsValue> {
    match page_path(&url) {
        Some(path) => chrome::store(&chrome::to_js(&json!({ LAST_PAGE: path }))).await,
        None => Ok(()),
    }
}

async fn last_page() -> Option<String> {
    let stored = chrome::load(LAST_PAGE).await.ok()?;
    js_sys::Reflect::get(&stored, &LAST_PAGE.into())
        .ok()?
        .as_string()
}
