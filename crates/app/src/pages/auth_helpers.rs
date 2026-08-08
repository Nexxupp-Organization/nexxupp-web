use nexxupp_api::{ApiClient, ApiError};

/// Run async auth work from click/submit handlers (outside Leptos reactive effects).
pub fn run_auth_async<F>(future: F)
where
    F: std::future::Future<Output = ()> + 'static,
{
    wasm_bindgen_futures::spawn_local(future);
}

const DEVICE_ID_KEY: &str = "nexxupp_device_id";

/// Full-page navigation — required for OAuth `return_to` URLs that include query strings.
pub fn hard_redirect(path: &str) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let target = if path.starts_with("http://") || path.starts_with("https://") {
        path.to_string()
    } else {
        let origin = window.location().origin().unwrap_or_default();
        let rel = if path.starts_with('/') {
            path.to_string()
        } else {
            format!("/{path}")
        };
        format!("{origin}{rel}")
    };
    let _ = window.location().set_href(&target);
}

/// Run a router navigation on the Leptos runtime (safe from async callbacks).
pub fn schedule_navigate(
    navigate: impl Fn(&str, leptos_router::NavigateOptions) + Clone + 'static,
    target: String,
) {
    leptos::task::spawn_local(async move {
        // Yield once so session/route signals settle before swapping views.
        gloo_timers::future::TimeoutFuture::new(0).await;
        navigate(
            &target,
            leptos_router::NavigateOptions {
                replace: true,
                ..Default::default()
            },
        );
    });
}

pub fn api_error_message(err: &ApiError) -> String {
    match err {
        ApiError::Api { message, .. } => message.clone(),
        ApiError::Network(msg) => msg.clone(),
        ApiError::Parse(msg) => msg.clone(),
    }
}

/// Stable device id for backend session / risk tracking.
pub fn api_with_device(base: &ApiClient) -> ApiClient {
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
            let id = format!("web-{}", uuid_simple());
            let _ = storage.set_item(DEVICE_ID_KEY, &id);
            id
        });

    base.with_device_id(device_id)
}

fn uuid_simple() -> String {
    format!("{:x}", js_sys::Date::now() as u64)
}

/// QR code for MFA setup — prefers backend PNG, falls back to client-side SVG.
pub fn mfa_qr_png_data_url(backend_base64: Option<&str>) -> Option<String> {
    backend_base64
        .filter(|s| !s.is_empty())
        .map(|data| format!("data:image/png;base64,{data}"))
}

/// SVG QR from `otpauth://` URL (always works without backend image).
pub fn mfa_qr_svg(otpauth_url: &str) -> Option<String> {
    use qrcode::render::svg;
    use qrcode::{EcLevel, QrCode};

    let code = QrCode::with_error_correction_level(otpauth_url.as_bytes(), EcLevel::M).ok()?;
    Some(
        code.render()
            .min_dimensions(220, 220)
            .dark_color(svg::Color("#294024"))
            .light_color(svg::Color("#faf9f6"))
            .build(),
    )
}
