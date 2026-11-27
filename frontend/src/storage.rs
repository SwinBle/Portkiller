//! localStorage under the same keys the React build used, so saved settings,
//! favorites, language and workspace profiles survive the rewrite.

use serde::{de::DeserializeOwned, Serialize};

pub const SETTINGS: &str = "killerport-settings";
pub const FAVORITES: &str = "killerport-favorites";
pub const WATCHED: &str = "killerport-watched";
pub const LANGUAGE: &str = "killerport_language";
pub const PROFILES: &str = "killerport_profiles";

fn store() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

pub fn load<T: DeserializeOwned>(key: &str) -> Option<T> {
    let raw = store()?.get_item(key).ok()??;
    serde_json::from_str(&raw).ok()
}

pub fn load_raw(key: &str) -> Option<String> {
    store()?.get_item(key).ok()?
}

pub fn save<T: Serialize>(key: &str, value: &T) {
    if let (Some(s), Ok(json)) = (store(), serde_json::to_string(value)) {
        let _ = s.set_item(key, &json);
    }
}

pub fn save_raw(key: &str, value: &str) {
    if let Some(s) = store() {
        let _ = s.set_item(key, value);
    }
}

pub fn now_ms() -> f64 {
    js_sys::Date::now()
}

pub fn random_id() -> String {
    web_sys::window()
        .and_then(|w| w.crypto().ok())
        .map(|c| c.random_uuid())
        .unwrap_or_else(|| now_ms().to_string())
}
