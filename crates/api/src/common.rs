use std::sync::RwLock;

use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub(crate) struct EmptyBody {}

static API_LOCALE: RwLock<String> = RwLock::new(String::new());

/// Locale used for `Accept-Language` on API calls (account preference).
pub fn default_api_locale() -> String {
    if let Ok(guard) = API_LOCALE.read()
        && !guard.is_empty()
    {
        return guard.clone();
    }
    // Fallback: last stored calendar settings or English.
    read_locale_from_storage().unwrap_or_else(|| "en".to_string())
}

/// Override the `Accept-Language` header locale (updated when the user switches UI language).
pub fn set_api_locale(locale: &str) {
    let normalized = locale.trim();
    if normalized.is_empty() {
        return;
    }
    if let Ok(mut guard) = API_LOCALE.write() {
        *guard = normalized.to_string();
    }
}

fn read_locale_from_storage() -> Option<String> {
    let window = web_sys::window()?;
    let storage = window.local_storage().ok().flatten()?;
    let raw = storage.get_item("calendar-web-settings").ok().flatten()?;
    let v: serde_json::Value = serde_json::from_str(&raw).ok()?;
    v.get("locale")
        .and_then(|l| l.as_str())
        .map(|s| s.to_string())
        .filter(|s| !s.is_empty())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageResponse {
    pub message: String,
}
