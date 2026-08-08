pub mod auth_callback;
pub mod calendar;

pub use auth_callback::OAuthCallbackPage;
pub use calendar::CalendarPage;

const DEVICE_ID_KEY: &str = "nexxupp_device_id";

pub fn api_with_device(base: &crate::api::ApiClient) -> crate::api::ApiClient {
    let Some(window) = web_sys::window() else {
        return base.clone();
    };
    let Ok(Some(storage)) = window.local_storage() else {
        return base.clone();
    };

    let device_id = storage
        .get_item(DEVICE_ID_KEY)
        .ok()
        .flatten()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            let id = format!("web-{}", js_sys::Date::now() as u64);
            let _ = storage.set_item(DEVICE_ID_KEY, &id);
            id
        });

    base.with_device_id(device_id)
}
