//! Runtime app URLs from `index.html` (`window.NEXXUPP_*`).

/// Standalone Nexxupp Calendar app URL (`window.NEXXUPP_CALENDAR_URL`).
///
/// Calendar UI lives in the separate `calendar-web` product; this shell only links out.
pub fn calendar_app_url() -> String {
    read_window_string("NEXXUPP_CALENDAR_URL")
        .unwrap_or_else(|| "http://localhost:3001".to_string())
}

fn read_window_string(key: &str) -> Option<String> {
    web_sys::window()
        .and_then(|w| js_sys::Reflect::get(&w, &key.into()).ok())
        .and_then(|v| v.as_string())
        .filter(|s| !s.is_empty())
}
