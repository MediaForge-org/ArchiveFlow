//! The parts of the browser's extension API used here.

use js_sys::{Function, Object};
use serde::de::DeserializeOwned;
use serde::Serialize;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[derive(Clone)]
    pub type Runtime;
    #[wasm_bindgen(thread_local_v2, js_namespace = chrome, js_name = runtime)]
    pub static RUNTIME: Runtime;

    #[wasm_bindgen(method, js_name = connectNative)]
    pub fn connect_native(this: &Runtime, host: &str) -> Port;
    #[wasm_bindgen(method, getter, js_name = lastError)]
    pub fn last_error(this: &Runtime) -> Option<js_sys::Error>;
    #[wasm_bindgen(method, js_name = getManifest)]
    fn get_manifest(this: &Runtime) -> Manifest;
    #[wasm_bindgen(method, catch, js_name = sendMessage)]
    pub async fn send_message(this: &Runtime, message: &JsValue) -> Result<JsValue, JsValue>;

    type Manifest;
    #[wasm_bindgen(method, getter)]
    fn version(this: &Manifest) -> String;

    pub type Port;
    #[wasm_bindgen(method, js_name = postMessage)]
    pub fn post_message(this: &Port, message: &JsValue);
    #[wasm_bindgen(method)]
    pub fn disconnect(this: &Port);
    #[wasm_bindgen(method, getter, js_name = onMessage)]
    pub fn on_message(this: &Port) -> Event;
    #[wasm_bindgen(method, getter, js_name = onDisconnect)]
    pub fn on_disconnect(this: &Port) -> Event;

    pub type Event;
    #[wasm_bindgen(method, js_name = addListener)]
    pub fn add_listener(this: &Event, listener: &Function);

    #[wasm_bindgen(js_namespace = ["chrome", "alarms"], js_name = create)]
    pub fn create_alarm(name: &str, info: &JsValue);

    #[wasm_bindgen(catch, js_namespace = ["chrome", "storage", "session"], js_name = set)]
    pub async fn store(items: &JsValue) -> Result<(), JsValue>;
    #[wasm_bindgen(catch, js_namespace = ["chrome", "storage", "session"], js_name = get)]
    pub async fn load(key: &str) -> Result<Object, JsValue>;

    #[wasm_bindgen(js_name = setInterval)]
    pub fn set_interval(callback: &Function, milliseconds: i32) -> i32;
    #[wasm_bindgen(js_name = clearInterval)]
    pub fn clear_interval(id: i32);
}

pub fn extension_version() -> String {
    RUNTIME.with(|runtime| runtime.get_manifest().version())
}

pub fn to_js(value: &impl Serialize) -> JsValue {
    let json = serde_json::to_string(value).expect("own types are valid JSON");
    js_sys::JSON::parse(&json).expect("serde writes valid JSON")
}

/// `None` for anything that is not the expected type.
pub fn from_js<T: DeserializeOwned>(value: &JsValue) -> Option<T> {
    serde_json::from_str(&to_json(value)?).ok()
}

pub fn to_json(value: &JsValue) -> Option<String> {
    js_sys::JSON::stringify(value).ok()?.as_string()
}
