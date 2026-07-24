//! Language selection dropdown panel (list of locales).
use leptos::prelude::*;
use crate::i18n::{I18n, Locale, translate};

#[component]
fn CheckIcon() -> impl IntoView {
    view! {
        <svg
            class="h-3.5 w-3.5 shrink-0 text-white"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2.5"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
        >
            <path d="M20 6 9 17l-5-5"/>
        </svg>
    }
}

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
                padding-top: 0.5rem;
                animation: lang-menu-in 220ms cubic-bezier(0.32, 0.72, 0, 1) both;
            }
            @keyframes lang-menu-in {
                from {
                    opacity: 0;
                    transform: translate3d(0, -6px, 0);
                }
                to {
                    opacity: 1;
                    transform: translate3d(0, 0, 0);
                }
            }
            .lang-menu__panel {
                width: min(220px, calc(100vw - 2.5rem));
                overflow: hidden;
                border-radius: 0.875rem;
                border: 1px solid rgb(255 255 255 / 0.1);
                background: rgb(18 18 18 / 0.92);
                backdrop-filter: blur(24px) saturate(1.4);
                -webkit-backdrop-filter: blur(24px) saturate(1.4);
                box-shadow:
                    0 0 0 1px rgb(0 0 0 / 0.4),
                    0 16px 40px -12px rgb(0 0 0 / 0.65);
            }
            .lang-menu__item {
                display: flex;
                width: 100%;
                align-items: center;
                gap: 0.5rem;
                border-radius: 0.55rem;
                padding: 0.55rem 0.65rem;
                text-align: start;
                font-size: 13px;
                font-weight: 500;
                letter-spacing: -0.01em;
                color: #a3a3a3;
                background: transparent;
                border: 0;
                cursor: pointer;
                transition:
                    color 150ms ease,
                    background-color 150ms ease;
            }
            .lang-menu__item:hover,
            .lang-menu__item:focus-visible {
                color: #ffffff;
                background: rgb(255 255 255 / 0.08);
                outline: none;
            }
            .lang-menu__item[data-active='true'] {
                color: #ffffff;
                background: rgb(255 255 255 / 0.1);
            }
            .lang-menu__code {
                font-family: 'IBM Plex Mono', ui-monospace, monospace;
                font-size: 10px;
                font-weight: 600;
                letter-spacing: 0.08em;
                text-transform: uppercase;
                color: #737373;
            }
            .lang-menu__item:hover .lang-menu__code,
            .lang-menu__item[data-active='true'] .lang-menu__code {
                color: #a3a3a3;
            }
            @media (prefers-reduced-motion: reduce) {
                .lang-menu { animation: none !important; }
            }
            "
        </style>

        <div class="lang-menu">
            <div class="lang-menu__panel">
                <div class="px-3.5 pb-1.5 pt-3">
                    <span class="text-[11px] font-semibold uppercase tracking-[0.08em] text-[#737373]">
                        {move || translate(i18n.locale.get(), "nav.lang")}
                    </span>
                </div>
                <div
                    role="listbox"
                    aria-label=move || translate(i18n.locale.get(), "nav.lang")
                    class="max-h-[min(260px,50dvh)] space-y-0.5 overflow-y-auto px-1.5 pb-1.5"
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
                                    <span class="flex w-3.5 shrink-0 items-center justify-center">
                                        <Show when=is_active fallback=|| view! { <span class="h-3.5 w-3.5"></span> }>
                                            <CheckIcon/>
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
