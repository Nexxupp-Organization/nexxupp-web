use leptos::prelude::*;

/// macOS-style sheet close control (44pt touch target, centered glyph).
#[component]
pub fn SheetCloseButton(
    #[prop(into)] aria_label: String,
    on_click: Callback<()>,
    #[prop(optional, into)] class: Option<String>,
) -> impl IntoView {
    let class = class.unwrap_or_else(|| "cal-sheet-close".to_string());
    view! {
        <button
            type="button"
            class=class
            aria-label=aria_label
            on:click=move |_| on_click.run(())
        >
            <svg
                width="10"
                height="10"
                viewBox="0 0 10 10"
                fill="none"
                aria-hidden="true"
            >
                <path
                    d="M1.25 1.25 8.75 8.75M8.75 1.25 1.25 8.75"
                    stroke="currentColor"
                    stroke-width="1.5"
                    stroke-linecap="round"
                />
            </svg>
        </button>
    }
}
