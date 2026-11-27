//! The only place that talks to `window.__TAURI__` (enabled by `withGlobalTauri`).

use serde::{de::DeserializeOwned, Serialize};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], js_name = invoke, catch)]
    async fn tauri_invoke(cmd: &str, args: JsValue) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "event"], js_name = listen)]
    async fn tauri_listen(event: &str, handler: &Closure<dyn FnMut(JsValue)>) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "window"], js_name = getCurrentWindow)]
    fn current_window() -> AppWindow;

    type AppWindow;
    #[wasm_bindgen(method)]
    fn minimize(this: &AppWindow) -> js_sys::Promise;
    #[wasm_bindgen(method, js_name = toggleMaximize)]
    fn toggle_maximize(this: &AppWindow) -> js_sys::Promise;
    #[wasm_bindgen(method)]
    fn hide(this: &AppWindow) -> js_sys::Promise;
}

fn js_err(e: JsValue) -> String {
    e.as_string().unwrap_or_else(|| format!("{e:?}"))
}

/// Calls a `#[tauri::command]`. Tauri expects camelCase argument keys.
pub async fn invoke<T: DeserializeOwned>(cmd: &str, args: impl Serialize) -> Result<T, String> {
    let args = args
        .serialize(&serde_wasm_bindgen::Serializer::json_compatible())
        .map_err(|e| e.to_string())?;
    let out = tauri_invoke(cmd, args).await.map_err(js_err)?;
    serde_wasm_bindgen::from_value(out).map_err(|e| e.to_string())
}

/// For commands that take no arguments.
pub async fn invoke0<T: DeserializeOwned>(cmd: &str) -> Result<T, String> {
    // `()` would serialize to null; @tauri-apps/api always sent `{}`.
    let out = tauri_invoke(cmd, js_sys::Object::new().into())
        .await
        .map_err(js_err)?;
    serde_wasm_bindgen::from_value(out).map_err(|e| e.to_string())
}

/// Subscribes for the life of the page; the tray's "Refresh Ports" item is the only emitter.
pub fn listen_forever(event: &'static str, mut handler: impl FnMut() + 'static) {
    let cb = Closure::<dyn FnMut(JsValue)>::new(move |_| handler());
    wasm_bindgen_futures::spawn_local(async move {
        tauri_listen(event, &cb).await;
        cb.forget();
    });
}

pub enum WindowAction {
    Minimize,
    ToggleMaximize,
    Hide,
}

pub fn window(action: WindowAction) {
    let w = current_window();
    let promise = match action {
        WindowAction::Minimize => w.minimize(),
        WindowAction::ToggleMaximize => w.toggle_maximize(),
        WindowAction::Hide => w.hide(),
    };
    wasm_bindgen_futures::spawn_local(async move {
        let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
    });
}
