//! Language selection dropdown panel (list of locales).
use crate::i18n::{I18n, Locale, translate};
use leptos::prelude::*;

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
                padding-top: 0.4rem;
                transform-origin: top right;
                animation: lang-menu-in 220ms cubic-bezier(0.32, 0.72, 0, 1) both;
            }
            @keyframes lang-menu-in {
                from {
                    opacity: 0;
                    transform: translate3d(0, -6px, 0) scale(0.96);
                }
                to {
                    opacity: 1;
                    transform: translate3d(0, 0, 0) scale(1);
                }
            }
            .lang-menu__panel {
                width: 190px;
                overflow: hidden;
                border-radius: 0.75rem;
                border: 1px solid rgb(255 255 255 / 0.1);
                background: #000000;
                box-shadow:
                    0 0 0 1px rgb(0 0 0 / 0.6),
                    0 16px 40px -12px rgb(0 0 0 / 0.7);
            }
            .lang-menu__header {
                display: flex;
                align-items: center;
                justify-content: space-between;
                padding: 0.625rem 0.75rem 0.5rem;
                font-size: 10px;
                font-weight: 500;
                letter-spacing: 0.06em;
                line-height: 1;
                text-transform: uppercase;
                color: rgb(255 255 255 / 0.4);
                border-bottom: 1px solid rgb(255 255 255 / 0.06);
                font-family: Inter, ui-sans-serif, system-ui, sans-serif;
            }
            .lang-menu__list {
                max-height: 220px;
                overflow-y: auto;
                display: flex;
                flex-direction: column;
                gap: 1px;
                padding: 0.3rem 0.4rem 0.5rem;
                scrollbar-width: thin;
                scrollbar-color: rgb(255 255 255 / 0.15) transparent;
            }
            .lang-menu__list::-webkit-scrollbar {
                width: 6px;
            }
            .lang-menu__list::-webkit-scrollbar-thumb {
                background: rgb(255 255 255 / 0.15);
                border-radius: 9999px;
            }
            .lang-menu__list::-webkit-scrollbar-track {
                background: transparent;
            }
            .lang-menu__item {
                display: flex;
                width: 100%;
                align-items: center;
                gap: 0.5rem;
                border-radius: 0.4rem;
                padding: 0.45rem 0.5rem;
                text-align: start;
                font-size: 13px;
                font-weight: 400;
                line-height: 1.2;
                color: rgb(255 255 255 / 0.65);
                background: transparent;
                border: 0;
                cursor: pointer;
                transition:
                    color 180ms ease,
                    background-color 180ms ease;
                font-family: Inter, ui-sans-serif, system-ui, sans-serif;
            }
            .lang-menu__item:hover,
            .lang-menu__item:focus-visible {
                color: #ffffff;
                background: rgb(255 255 255 / 0.07);
                outline: none;
            }
            .lang-menu__item[data-active='true'] {
                color: #ffffff;
                background: rgb(255 255 255 / 0.08);
            }
            .lang-menu__check {
                display: inline-flex;
                flex-shrink: 0;
                align-items: center;
                justify-content: center;
                width: 1rem;
                height: 1rem;
                color: #ffffff;
                opacity: 0;
                transform: scale(0.4);
                transition: opacity 180ms ease, transform 180ms cubic-bezier(0.32, 0.72, 0, 1);
            }
            .lang-menu__item[data-active='true'] .lang-menu__check {
                opacity: 1;
                transform: scale(1);
            }
            .lang-menu__code {
                flex-shrink: 0;
                font-family: 'IBM Plex Mono', ui-monospace, monospace;
                font-size: 9px;
                font-weight: 600;
                letter-spacing: 0.06em;
                line-height: 1;
                text-transform: uppercase;
                color: rgb(255 255 255 / 0.35);
                padding: 0.15rem 0.35rem;
                border-radius: 0.25rem;
                background: rgb(255 255 255 / 0.06);
                border: 1px solid rgb(255 255 255 / 0.06);
                margin-left: auto;
            }
            .lang-menu__item:hover .lang-menu__code,
            .lang-menu__item[data-active='true'] .lang-menu__code {
                color: rgb(255 255 255 / 0.6);
            }
            @media (prefers-reduced-motion: reduce) {
                .lang-menu { animation: none !important; }
                .lang-menu__check { transition: none !important; }
            }
            "
        </style>

        <div class="lang-menu">
            <div class="lang-menu__panel">
                <div class="lang-menu__header">
                    {move || translate(i18n.locale.get(), "nav.lang")}
                </div>
                <div
                    role="listbox"
                    aria-label=move || translate(i18n.locale.get(), "nav.lang")
                    class="lang-menu__list"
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
                                    <span class="lang-menu__check" aria-hidden="true">
                                        <svg class="h-2.5 w-2.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round">
                                            <path d="M20 6 9 17l-5-5"/>
                                        </svg>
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
