use leptos::prelude::*;
use wasm_bindgen::JsCast;

/// Download text as a file in the browser.
pub fn download_text(filename: &str, content: &str) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    let parts = js_sys::Array::new();
    parts.push(&wasm_bindgen::JsValue::from_str(content));
    let Ok(blob) = web_sys::Blob::new_with_str_sequence(&parts) else {
        return;
    };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
        return;
    };
    let Ok(anchor) = document.create_element("a") else {
        return;
    };
    let Ok(anchor) = anchor.dyn_into::<web_sys::HtmlAnchorElement>() else {
        return;
    };
    anchor.set_href(&url);
    anchor.set_download(filename);
    anchor.click();
    let _ = web_sys::Url::revoke_object_url(&url);
}

pub fn opt_string(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

pub fn parse_i32(value: &str) -> Option<i32> {
    value.trim().parse().ok()
}

pub fn show_status(write_status: WriteSignal<String>, msg: impl Into<String>) {
    write_status.set(msg.into());
}

#[component]
pub fn CalField(label: &'static str, children: Children) -> impl IntoView {
    view! {
        <label class="cal-dev-field">
            <span class="cal-dev-field-label">{label}</span>
            {children()}
        </label>
    }
}

#[component]
pub fn CalInput(
    #[prop(into)] value: ReadSignal<String>,
    on_input: WriteSignal<String>,
    #[prop(optional)] placeholder: &'static str,
) -> impl IntoView {
    view! {
        <input
            class="cal-dev-input"
            type="text"
            placeholder=placeholder
            prop:value=move || value.get()
            on:input=move |ev| on_input.set(event_target_value(&ev))
        />
    }
}

#[component]
pub fn CalTextarea(
    #[prop(into)] value: ReadSignal<String>,
    on_input: WriteSignal<String>,
    #[prop(default = 3)] rows: u32,
) -> impl IntoView {
    view! {
        <textarea
            class="cal-dev-input cal-dev-textarea"
            rows=rows
            prop:value=move || value.get()
            on:input=move |ev| on_input.set(event_target_value(&ev))
        />
    }
}

#[component]
pub fn CalFeedback(message: ReadSignal<String>) -> impl IntoView {
    view! {
        {move || {
            let text = message.get();
            (!text.is_empty()).then(|| {
                let is_error = text.starts_with("Error:")
                    || text.contains("API error")
                    || text.contains("Failed to parse");
                let class = if is_error {
                    "cal-dev-feedback cal-dev-feedback--error"
                } else {
                    "cal-dev-feedback cal-dev-feedback--ok"
                };
                view! {
                    <div class=class role="status">
                        <span class="cal-dev-feedback-label">
                            {if is_error { "Error" } else { "Status" }}
                        </span>
                        <p class="cal-dev-feedback-text">{text}</p>
                    </div>
                }
            })
        }}
    }
}

#[component]
pub fn CalActionRow(children: Children) -> impl IntoView {
    view! { <div class="cal-dev-actions">{children()}</div> }
}

#[component]
pub fn CalBtn(
    label: &'static str,
    on_click: Callback<()>,
    #[prop(default = false)] primary: bool,
    #[prop(default = false)] disabled: bool,
) -> impl IntoView {
    let class = if primary {
        "cal-dev-btn cal-dev-btn--primary"
    } else {
        "cal-dev-btn"
    };
    view! {
        <button type="button" class=class disabled=disabled on:click=move |_| on_click.run(())>
            {label}
        </button>
    }
}

#[component]
pub fn CalDataList<T, F, V>(items: ReadSignal<Vec<T>>, empty: &'static str, row: F) -> impl IntoView
where
    T: Clone + Send + Sync + 'static,
    F: Fn(T) -> V + Send + Sync + Clone + 'static,
    V: IntoView + 'static,
{
    view! {
        <ul class="cal-dev-list">
            {move || {
                let list = items.get();
                let row = row.clone();
                if list.is_empty() {
                    view! { <li class="cal-dev-list-empty">{empty}</li> }.into_any()
                } else {
                    list.into_iter()
                        .map(row)
                        .collect_view()
                        .into_any()
                }
            }}
        </ul>
    }
}
