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
                gap: 0.375rem;
                border-radius: 0.375rem;
                background: transparent;
                padding: 0 0.625rem;
                color: #ffffff;
                font-size: 13px;
                font-weight: 500;
                letter-spacing: 0.02em;
                line-height: 1;
                text-transform: uppercase;
                transition:
                    color 200ms ease,
                    background-color 200ms ease;
                font-family: Inter, ui-sans-serif, system-ui, sans-serif;
            }
            .lang-trigger:hover {
                color: #ffffff;
                background: rgb(255 255 255 / 0.05);
            }
            .lang-trigger[data-open='true'] {
                color: #ffffff;
                background: rgb(255 255 255 / 0.08);
            }
            .lang-trigger:focus-visible {
                outline: none;
                box-shadow: 0 0 0 1.5px rgb(255 255 255 / 0.25);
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
                <GlobeIcon class="shrink-0 opacity-80".to_string()/>
                <span>{move || i18n.locale.get().short_code()}</span>
            </button>

            <Show when=move || open.get()>
                <LangDropdown on_select=switch_to />
            </Show>
        </div>
    }
}
