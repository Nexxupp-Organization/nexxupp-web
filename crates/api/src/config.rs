/// Fallback when `window.NEXXUPP_API_URL` is unset (e.g. non-browser builds).
pub const DEFAULT_API_BASE_URL: &str = "http://localhost:8080";

/// Runtime override set in `index.html`: `window.NEXXUPP_API_URL = "..."`.
const WINDOW_API_URL_KEY: &str = "NEXXUPP_API_URL";
/// Optional WebSocket base (`ws://` / `wss://` / `http://` converted by caller).
const WINDOW_WS_URL_KEY: &str = "NEXXUPP_WS_URL";

/// Resolved API base URL for browser requests.
///
/// Priority: `window.NEXXUPP_API_URL` → compile-time `NEXXUPP_API_URL` → [`DEFAULT_API_BASE_URL`].
pub fn api_base_url() -> String {
    if let Some(url) = read_window_str(WINDOW_API_URL_KEY) {
        return url;
    }

    option_env!("NEXXUPP_API_URL")
        .unwrap_or(DEFAULT_API_BASE_URL)
        .to_string()
}

/// Base URL for product WebSockets (calendar realtime).
///
/// Trunk's HTTP proxy does **not** reliably upgrade WebSockets on `/api/*`, so local
/// dev should point WS at the backend host (`ws://127.0.0.1:8080`) via
/// `window.NEXXUPP_WS_URL` or this fallback.
pub fn ws_api_base_url() -> String {
    if let Some(url) = read_window_str(WINDOW_WS_URL_KEY) {
        return url;
    }

    let http = api_base_url();
    // Same-origin `/api` proxy (Trunk): rewrite to the local backend origin.
    if http.contains("://localhost:3001/api")
        || http.contains("://127.0.0.1:3001/api")
        || http.ends_with("://localhost:3001/api")
        || http.contains("/api")
            && (http.contains("localhost:3001") || http.contains("127.0.0.1:3001"))
    {
        return DEFAULT_API_BASE_URL.to_string();
    }

    http
}

fn read_window_str(key: &str) -> Option<String> {
    let window = web_sys::window()?;
    let value = js_sys::Reflect::get(&window, &key.into()).ok()?;
    value.as_string().filter(|s| !s.is_empty())
}
