/// Fallback when `window.NEXXUPP_API_URL` is unset (e.g. non-browser builds).
pub const DEFAULT_API_BASE_URL: &str = "http://localhost:8080";

/// Runtime override set in `index.html`: `window.NEXXUPP_API_URL = "..."`.
const WINDOW_API_URL_KEY: &str = "NEXXUPP_API_URL";

/// Resolved API base URL for browser requests.
///
/// Priority: `window.NEXXUPP_API_URL` → compile-time `NEXXUPP_API_URL` → [`DEFAULT_API_BASE_URL`].
pub fn api_base_url() -> String {
    if let Some(url) = read_window_api_url() {
        return url;
    }

    option_env!("NEXXUPP_API_URL")
        .unwrap_or(DEFAULT_API_BASE_URL)
        .to_string()
}

fn read_window_api_url() -> Option<String> {
    let window = web_sys::window()?;
    let value = js_sys::Reflect::get(&window, &WINDOW_API_URL_KEY.into()).ok()?;
    value.as_string().filter(|s| !s.is_empty())
}
