use gloo_timers::future::TimeoutFuture;
use leptos::html::Div;
use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::spawn_local as spawn_global;

#[component]
pub fn TurnstileCaptcha(
    site_key: Signal<String>,
    reset: Signal<u32>,
    on_token: Callback<String>,
    on_expired: Callback<()>,
) -> impl IntoView {
    let container_ref = NodeRef::<Div>::new();
    let widget_id = RwSignal::new(None::<String>);
    let rendered_key = RwSignal::new(String::new());

    // Render (or re-render) when site_key becomes available.
    Effect::new(move |_| {
        let site_key = site_key.get();
        if site_key.is_empty() {
            return;
        }

        if rendered_key.get_untracked() == site_key && widget_id.get_untracked().is_some() {
            return;
        }

        let on_token = on_token.clone();
        let on_expired = on_expired.clone();
        let container_ref = container_ref;

        spawn_global(async move {
            for _ in 0..80 {
                if container_ref.get().is_some() {
                    break;
                }
                TimeoutFuture::new(50).await;
            }

            let Some(container) = container_ref.get() else {
                return;
            };

            if !wait_for_turnstile().await {
                return;
            }

            container.set_inner_html("");

            if let Some(id) = render_widget(&container, &site_key, on_token, on_expired) {
                widget_id.set(Some(id));
                rendered_key.set(site_key);
            }
        });
    });

    // Reset an existing widget when login fails, etc.
    Effect::new(move |_| {
        let count = reset.get();
        if count == 0 {
            return;
        }

        if let Some(id) = widget_id.get_untracked() {
            spawn_global(async move {
                reset_widget(&id);
            });
        } else {
            rendered_key.set(String::new());
        }
    });

    view! {
        <div node_ref=container_ref class="flex justify-center w-full min-h-[70px]" />
    }
}

fn render_widget(
    container: &web_sys::HtmlElement,
    site_key: &str,
    on_token: Callback<String>,
    on_expired: Callback<()>,
) -> Option<String> {
    let window = web_sys::window()?;

    let token_cb = on_token.clone();
    let callback = Closure::wrap(Box::new(move |token: JsValue| {
        if let Some(value) = token.as_string() {
            if !value.is_empty() {
                token_cb.run(value);
            }
        }
    }) as Box<dyn Fn(JsValue)>);

    let expired_cb = on_expired.clone();
    let expired = Closure::wrap(Box::new(move |_: JsValue| {
        expired_cb.run(());
    }) as Box<dyn Fn(JsValue)>);

    let options = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&options, &JsValue::from_str("sitekey"), &JsValue::from_str(site_key));
    let _ = js_sys::Reflect::set(
        &options,
        &JsValue::from_str("callback"),
        callback.as_ref().unchecked_ref(),
    );
    let _ = js_sys::Reflect::set(
        &options,
        &JsValue::from_str("expired-callback"),
        expired.as_ref().unchecked_ref(),
    );
    let _ = js_sys::Reflect::set(
        &options,
        &JsValue::from_str("error-callback"),
        expired.as_ref().unchecked_ref(),
    );

    let turnstile = js_sys::Reflect::get(&window, &JsValue::from_str("turnstile")).ok()?;
    if turnstile.is_undefined() {
        return None;
    }

    let render = js_sys::Reflect::get(&turnstile, &JsValue::from_str("render")).ok()?;
    if !render.is_function() {
        return None;
    }

    let render_fn: js_sys::Function = render.dyn_into().ok()?;
    let id = render_fn
        .call2(&turnstile, container, &options)
        .ok()?
        .as_string();

    callback.forget();
    expired.forget();

    id
}

fn reset_widget(widget_id: &str) {
    let Some(window) = web_sys::window() else {
        return;
    };

    let Ok(turnstile) = js_sys::Reflect::get(&window, &JsValue::from_str("turnstile")) else {
        return;
    };
    if turnstile.is_undefined() {
        return;
    }

    let Ok(reset) = js_sys::Reflect::get(&turnstile, &JsValue::from_str("reset")) else {
        return;
    };
    if !reset.is_function() {
        return;
    }

    let Ok(reset_fn) = reset.dyn_into::<js_sys::Function>() else {
        return;
    };

    let _ = reset_fn.call1(&turnstile, &JsValue::from_str(widget_id));
}

async fn wait_for_turnstile() -> bool {
    for _ in 0..60 {
        if let Some(window) = web_sys::window() {
            if let Ok(turnstile) = js_sys::Reflect::get(&window, &JsValue::from_str("turnstile")) {
                if !turnstile.is_undefined() {
                    return true;
                }
            }
        }
        TimeoutFuture::new(100).await;
    }
    false
}