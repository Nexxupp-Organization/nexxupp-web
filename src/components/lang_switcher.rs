//! Language switcher control (trigger + open state). Dropdown UI lives in `lang_dropdown`.

use leptos::ev;
use leptos::html::Div;
use leptos::leptos_dom::helpers::window_event_listener_untyped;
use leptos::prelude::*;
use leptos_router::hooks::{use_location, use_navigate};
use wasm_bindgen::JsCast;

use crate::components::lang_dropdown::LangDropdown;
use crate::i18n::{I18n, Locale, save_locale, switch_locale_path, translate};

#[component]
fn GlobeIcon(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <svg
            class=class
            width="14"
            height="14"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.75"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
        >
            <circle cx="12" cy="12" r="10"/>
            <path d="M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20"/>
            <path d="M2 12h20"/>
            <path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z"/>
        </svg>
    }
}

#[component]
pub fn LangSwitcher() -> impl IntoView {
    let i18n = I18n::use_ctx();
    let location = use_location();
    let navigate = use_navigate();
    let (open, set_open) = signal(false);
    let root_ref = NodeRef::<Div>::new();

    let switch_to = Callback::new(move |locale: Locale| {
        let path = switch_locale_path(&location.pathname.get(), locale);
        save_locale(locale);
        i18n.locale.set(locale);
        set_open.set(false);
        navigate(&path, Default::default());
    });

    Effect::new(move |_| {
        let _ = location.pathname.get();
        set_open.set(false);
    });

    Effect::new(move |_| {
        if !open.get() {
            return;
        }

        let root = root_ref.get_untracked();

        let pointer_handle = window_event_listener_untyped("pointerdown", move |ev| {
            let Some(target) = ev.target() else {
                set_open.set(false);
                return;
            };
            let Some(target_node) = target.dyn_ref::<web_sys::Node>() else {
                set_open.set(false);
                return;
            };
            if let Some(root_el) = root.as_ref()
                && root_el.contains(Some(target_node))
            {
                return;
            }
            set_open.set(false);
        });

        let key_handle = window_event_listener_untyped("keydown", move |ev| {
            if let Some(key_ev) = ev.dyn_ref::<web_sys::KeyboardEvent>()
                && key_ev.key() == "Escape"
            {
                set_open.set(false);
            }
        });

        on_cleanup(move || {
            pointer_handle.remove();
            key_handle.remove();
        });
    });

    view! {
        <style>
            "
            .lang-trigger {
                display: inline-flex;
                height: 2.25rem;
                align-items: center;
                gap: 0.4rem;
                border-radius: 9999px;
                border: 1px solid rgb(255 255 255 / 0.12);
                background: rgb(255 255 255 / 0.04);
                padding: 0 0.75rem 0 0.65rem;
                color: #a3a3a3;
                font-size: 13px;
                font-weight: 500;
                letter-spacing: -0.01em;
                line-height: 1;
                transition:
                    color 180ms cubic-bezier(0.32, 0.72, 0, 1),
                    background-color 180ms cubic-bezier(0.32, 0.72, 0, 1),
                    border-color 180ms cubic-bezier(0.32, 0.72, 0, 1),
                    box-shadow 180ms cubic-bezier(0.32, 0.72, 0, 1),
                    transform 180ms cubic-bezier(0.32, 0.72, 0, 1);
            }
            .lang-trigger:hover {
                color: #ffffff;
                background: rgb(255 255 255 / 0.08);
                border-color: rgb(255 255 255 / 0.18);
            }
            .lang-trigger[data-open='true'] {
                color: #ffffff;
                background: rgb(255 255 255 / 0.1);
                border-color: rgb(255 255 255 / 0.22);
                box-shadow: 0 0 0 3px rgb(255 255 255 / 0.06);
            }
            .lang-trigger:focus-visible {
                outline: none;
                box-shadow: 0 0 0 2px #000, 0 0 0 4px rgb(255 255 255 / 0.35);
            }
            .lang-trigger:active {
                transform: scale(0.98);
            }
            .lang-trigger__code {
                font-family: 'IBM Plex Mono', ui-monospace, monospace;
                font-size: 11px;
                font-weight: 600;
                letter-spacing: 0.06em;
                text-transform: uppercase;
                color: inherit;
                opacity: 0.9;
            }
            .lang-trigger__name {
                max-width: 5.5rem;
                overflow: hidden;
                text-overflow: ellipsis;
                white-space: nowrap;
            }
            .lang-trigger__chevron {
                width: 0.625rem;
                height: 0.625rem;
                flex-shrink: 0;
                opacity: 0.7;
                transition: transform 220ms cubic-bezier(0.32, 0.72, 0, 1), opacity 180ms ease;
            }
            .lang-trigger[data-open='true'] .lang-trigger__chevron {
                transform: rotate(180deg);
                opacity: 1;
            }
            @media (max-width: 639px) {
                .lang-trigger__name { display: none; }
            }
            "
        </style>

        <div class="relative shrink-0" node_ref=root_ref>
            <button
                type="button"
                class="lang-trigger"
                data-open=move || if open.get() { "true" } else { "false" }
                aria-label=move || translate(i18n.locale.get(), "nav.lang")
                aria-expanded=move || open.get().to_string()
                aria-haspopup="listbox"
                on:click=move |e: ev::MouseEvent| {
                    e.stop_propagation();
                    set_open.update(|v| *v = !*v);
                }
            >
                <GlobeIcon class="shrink-0 opacity-90".to_string()/>
                <span class="lang-trigger__code">
                    {move || i18n.locale.get().short_code()}
                </span>
                <span class="lang-trigger__name">
                    {move || translate(i18n.locale.get(), i18n.locale.get().lang_key())}
                </span>
                <svg
                    class="lang-trigger__chevron"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="2.25"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    aria-hidden="true"
                >
                    <path d="m6 9 6 6 6-6"/>
                </svg>
            </button>

            <Show when=move || open.get()>
                <LangDropdown on_select=switch_to />
            </Show>
        </div>
    }
}
