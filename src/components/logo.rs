use leptos::prelude::*;

#[component]
pub fn Logo(#[prop(optional, into)] class: String) -> impl IntoView {
    // Magra only ships 400/700 — use bold for the wordmark.
    let text_class = if class.is_empty() {
        "font-logo text-xl font-bold tracking-tight text-white".to_string()
    } else {
        format!("font-logo font-bold tracking-tight text-white {class}")
    };

    view! {
        <span class=text_class>"NexxUpp"</span>
    }
}
