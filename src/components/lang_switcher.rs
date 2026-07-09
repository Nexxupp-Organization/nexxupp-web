use leptos::ev;
use leptos::html::Div;
use leptos::leptos_dom::helpers::window_event_listener_untyped;
use leptos::prelude::*;
use leptos_router::hooks::{use_location, use_navigate};
use wasm_bindgen::JsCast;

use crate::i18n::{I18n, Locale, save_locale, switch_locale_path, translate};

#[component]
fn GlobeIcon(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <svg
            class=class
            width="13"
            height="13"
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
fn CheckIcon() -> impl IntoView {
    view! {
        <svg
            class="w-3 h-3 shrink-0 text-brand"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2.25"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
        >
            <path d="M20 6 9 17l-5-5"/>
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
        let _ = navigate(&path, Default::default());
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
            if let Some(root_el) = root.as_ref() {
                if root_el.contains(Some(target_node)) {
                    return;
                }
            }
            set_open.set(false);
        });

        let key_handle = window_event_listener_untyped("keydown", move |ev| {
            if let Some(key_ev) = ev.dyn_ref::<web_sys::KeyboardEvent>() {
                if key_ev.key() == "Escape" {
                    set_open.set(false);
                }
            }
        });

        on_cleanup(move || {
            pointer_handle.remove();
            key_handle.remove();
        });
    });

    view! {
        <div class="relative shrink-0" node_ref=root_ref>
            <button
                type="button"
                class=move || format!(
                    "lang-switcher-btn group inline-flex items-center gap-1.5 rounded-full px-2.5 py-1.5 min-h-[32px] text-[12px] font-medium tracking-tight text-brand transition-all duration-200 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-brand/25 focus-visible:ring-offset-1 focus-visible:ring-offset-canvas {}",
                    if open.get() { "lang-switcher-btn--open" } else { "" }
                )
                aria-label=move || translate(i18n.locale.get(), "nav.lang")
                aria-expanded=move || open.get().to_string()
                aria-haspopup="listbox"
                on:click=move |e: ev::MouseEvent| {
                    e.stop_propagation();
                    set_open.update(|v| *v = !*v);
                }
            >
                <GlobeIcon class="shrink-0 text-sage group-hover:text-brand transition-colors duration-200".to_string()/>
                <span class="font-mono text-[10px] font-semibold tracking-[0.08em] text-brand/90 uppercase">
                    {move || i18n.locale.get().short_code()}
                </span>
                <span class="hidden sm:inline max-w-[88px] truncate text-[12px] font-normal text-sage-dark">
                    {move || translate(i18n.locale.get(), i18n.locale.get().lang_key())}
                </span>
                <svg
                    class=move || format!(
                        "w-2.5 h-2.5 shrink-0 text-sage-light transition-transform duration-200 {}",
                        if open.get() { "rotate-180" } else { "" }
                    )
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="2"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    aria-hidden="true"
                >
                    <path d="m6 9 6 6 6-6"/>
                </svg>
            </button>

            <Show when=move || open.get()>
                <div class="lang-dropdown-anchor absolute z-[60] start-0 end-auto sm:end-0 top-full pt-2">
                    <div class="lang-dropdown-caret absolute start-4 sm:start-auto sm:end-4 top-1 w-2.5 h-2.5 rotate-45 rounded-[2px]"></div>

                    <div class="lang-dropdown-panel relative w-[min(196px,calc(100vw-2.5rem))] overflow-hidden">
                        <div class="lang-dropdown-header px-3 pt-2.5 pb-2">
                            <span class="text-[9px] font-semibold uppercase tracking-[0.14em] text-sage-light">
                                {move || translate(i18n.locale.get(), "nav.lang")}
                            </span>
                        </div>

                        <div
                            role="listbox"
                            class="lang-dropdown-scroll max-h-[min(240px,50dvh)] overflow-y-auto px-1.5 pb-1.5"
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
                                            class=move || format!(
                                                "lang-dropdown-item group/item flex items-center gap-2 w-full text-start px-2.5 py-2 rounded-[10px] text-[13px] tracking-tight transition-all duration-150 {}",
                                                if is_active() {
                                                    "lang-dropdown-item--active text-brand font-medium"
                                                } else {
                                                    "text-[#1a1a1a] hover:text-brand"
                                                }
                                            )
                                            on:click=move |_| switch_to.run(locale)
                                        >
                                            <span class="w-3.5 shrink-0 flex items-center justify-center">
                                                <Show when=is_active fallback=|| view! { <span class="w-3 h-3"></span> }>
                                                    <CheckIcon/>
                                                </Show>
                                            </span>
                                            <span class="flex-1 min-w-0 truncate">
                                                {move || translate(i18n.locale.get(), locale.lang_key())}
                                            </span>
                                            <span class="font-mono text-[9px] font-semibold tracking-[0.1em] uppercase text-sage-light group-hover/item:text-sage">
                                                {locale.short_code()}
                                            </span>
                                        </button>
                                    }
                                })
                                .collect_view()}
                        </div>
                    </div>
                </div>
            </Show>
        </div>
    }
}