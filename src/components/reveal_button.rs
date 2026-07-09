use leptos::prelude::*;
use leptos_router::components::A;

use crate::i18n::{I18n, translate};

#[component]
pub fn RevealButton(
    #[prop(into)] href: String,
    label_key: &'static str,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let localized_href = move || i18n.localize(&href);

    let button_class = move || {
        let base = "reveal-btn group relative isolate inline-flex w-fit max-w-full self-start lg:self-auto shrink-0 items-center gap-2 min-h-[44px] px-3.5 sm:px-4 py-2 sm:py-2.5 overflow-hidden rounded-md focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-brand/25 focus-visible:ring-offset-2 focus-visible:ring-offset-canvas transition-opacity";
        if class.is_empty() {
            base.to_string()
        } else {
            format!("{base} {class}")
        }
    };

    view! {
        <A href=localized_href attr:class=button_class>
            <span class="reveal-btn-fill" aria-hidden="true"></span>

            <span class="reveal-btn-label text-sm sm:text-[15px] md:text-base font-medium tracking-[0.01em]">
                {move || translate(i18n.locale.get(), label_key)}
            </span>

            <svg
                class="reveal-btn-icon w-3.5 h-3.5 sm:w-4 sm:h-4 rtl:rotate-180"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="1.5"
                stroke-linecap="round"
                stroke-linejoin="round"
                aria-hidden="true"
            >
                <path d="M5 12h14"/>
                <path d="m12 5 7 7-7 7"/>
            </svg>
        </A>
    }
}
