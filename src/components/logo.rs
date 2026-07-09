use leptos::prelude::*;

#[component]
pub fn Logo(#[prop(optional, into)] class: String) -> impl IntoView {
    let text_class = if class.is_empty() {
        "text-base font-semibold tracking-tight text-brand".to_string()
    } else {
        format!("{class} text-brand")
    };

    view! {
        <span class=text_class>"Nexxupp"</span>
    }
}
