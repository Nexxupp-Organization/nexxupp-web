//! Language selection dropdown panel (list of locales).
use leptos::prelude::*;
use crate::i18n::{I18n, Locale, translate};

/// Floating language menu — pure list UI; parent controls open/close + selection.
#[component]
pub fn LangDropdown(
    /// Called when the user picks a locale.
    on_select: Callback<Locale>,
) -> impl IntoView {
    let i18n = I18n::use_ctx();
    view! {
        <style>
            "
            .lang-menu {
                position: absolute;
                top: 100%;
                inset-inline-end: 0;
                inset-inline-start: auto;
                z-index: 60;
                padding-top: 0.35rem;
                animation: lang-menu-in 180ms cubic-bezier(0.32, 0.72, 0, 1) both;
            }
            @keyframes lang-menu-in {
                from {
                    opacity: 0;
                    transform: translate3d(0, -4px, 0);
                }
                to {
                    opacity: 1;
                    transform: translate3d(0, 0, 0);
                }
            }
            .lang-menu__panel {
                width: 170px;
                overflow: hidden;
                border-radius: 0.625rem;
                border: 1px solid rgb(255 255 255 / 0.08);
                background: rgb(16 16 16 / 0.95);
                backdrop-filter: blur(20px) saturate(1.3);
                -webkit-backdrop-filter: blur(20px) saturate(1.3);
                box-shadow:
                    0 0 0 1px rgb(0 0 0 / 0.5),
                    0 12px 30px -8px rgb(0 0 0 / 0.6);
            }
            .lang-menu__item {
                display: flex;
                width: 100%;
                align-items: center;
                gap: 0.4rem;
                border-radius: 0.35rem;
                padding: 0.35rem 0.5rem;
                text-align: start;
                font-size: 12px;
                font-weight: 500;
                color: #737373;
                background: transparent;
                border: 0;
                cursor: pointer;
                transition:
                    color 120ms ease,
                    background-color 120ms ease;
            }
            .lang-menu__item:hover,
            .lang-menu__item:focus-visible {
                color: #e5e5e5;
                background: rgb(255 255 255 / 0.06);
                outline: none;
            }
            .lang-menu__item[data-active='true'] {
                color: #ffffff;
                background: rgb(255 255 255 / 0.08);
            }
            .lang-menu__code {
                font-family: 'IBM Plex Mono', ui-monospace, monospace;
                font-size: 9px;
                font-weight: 600;
                letter-spacing: 0.06em;
                text-transform: uppercase;
                color: #525252;
                margin-left: auto;
            }
            .lang-menu__item:hover .lang-menu__code,
            .lang-menu__item[data-active='true'] .lang-menu__code {
                color: #808080;
            }
            @media (prefers-reduced-motion: reduce) {
                .lang-menu { animation: none !important; }
            }
            "
        </style>

        <div class="lang-menu">
            <div class="lang-menu__panel">
                <div class="px-2.5 pt-2 pb-0.5">
                    <span class="text-[10px] font-semibold uppercase tracking-[0.06em] text-[#525252]">
                        {move || translate(i18n.locale.get(), "nav.lang")}
                    </span>
                </div>
                <div
                    role="listbox"
                    aria-label=move || translate(i18n.locale.get(), "nav.lang")
                    class="max-h-[220px] space-y-px overflow-y-auto px-1.5 pb-1.5"
                >
                    {Locale::ALL
                        .into_iter()
                        .map(|locale| {
                            let is_active = move || i18n.locale.get() == locale;
                            view! {
                                <button
                                    type="button"
                                    role="option"
                                    aria-selected=move || is_active().to_string()
                                    class="lang-menu__item"
                                    data-active=move || if is_active() { "true" } else { "false" }
                                    on:click=move |_| on_select.run(locale)
                                >
                                    <span class="flex w-3 shrink-0 items-center justify-center">
                                        <Show when=is_active fallback=|| view! { <span class="h-3 w-3"></span> }>
                                            <svg class="h-2.5 w-2.5 shrink-0 text-white" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                <path d="M20 6 9 17l-5-5"/>
                                            </svg>
                                        </Show>
                                    </span>
                                    <span class="min-w-0 flex-1 truncate">
                                        {move || translate(i18n.locale.get(), locale.lang_key())}
                                    </span>
                                    <span class="lang-menu__code">
                                        {locale.short_code()}
                                    </span>
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
        </div>
    }
}
