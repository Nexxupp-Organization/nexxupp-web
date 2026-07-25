use leptos::ev;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_location;

use crate::auth_session::AuthSession;
use crate::components::nav_links::{
    NavLink, is_active_path, link_or_child_active, mobile_auth_links,
};
use crate::i18n::{I18n, translate};

#[component]
fn ChevronRight(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <svg
            class=class
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.75"
            stroke-linecap="round"
            stroke-linejoin="round"
        >
            <path d="m9 18 6-6-6-6"/>
        </svg>
    }
}

#[component]
pub fn ChevronLeft(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <svg
            class=class
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.75"
            stroke-linecap="round"
            stroke-linejoin="round"
        >
            <path d="m15 18-6-6 6-6"/>
        </svg>
    }
}

#[component]
fn MobileNavLink(
    label_key: &'static str,
    href: &'static str,
    on_navigate: Callback<ev::MouseEvent>,
) -> impl IntoView {
    let location = use_location();
    let i18n = I18n::use_ctx();

    view! {
        <A
            href=move || i18n.localize(href)
            on:click=move |e| on_navigate.run(e)
            attr:class="flex items-center justify-between w-full px-3 py-3 rounded-md transition-colors duration-150 active:bg-white/10"
        >
            <span class=move || format!(
                "text-[1.25rem] font-semibold tracking-tight transition-colors duration-150 {}",
                if is_active_path(&location.pathname.get(), href) {
                    "text-white"
                } else {
                    "text-[#a3a3a3] group-active:text-white"
                }
            )>
                {move || translate(i18n.locale.get(), label_key)}
            </span>
        </A>
    }
}

#[component]
pub fn MenuToggle(is_open: ReadSignal<bool>, on_toggle: Callback<ev::MouseEvent>) -> impl IntoView {
    view! {
        <div class="hidden max-md:flex items-center justify-center min-w-11 min-h-11 -me-2">
            <button
                type="button"
                on:click=move |e| on_toggle.run(e)
                class="relative block w-5 h-5 cursor-pointer bg-transparent border-0 p-0 shrink-0"
                aria-label=move || if is_open.get() { "Close menu" } else { "Open menu" }
                aria-expanded=move || is_open.get().to_string()
                aria-controls="mobile-nav-drawer"
            >
                <div class=move || format!(
                    "absolute left-0 top-1/2 w-full h-0.5 -mt-px bg-white rounded-sm transition-transform duration-300 {}",
                    if is_open.get() { "translate-y-0 rotate-45" } else { "-translate-y-[5px]" }
                )></div>
                <div class=move || format!(
                    "absolute left-0 top-1/2 w-full h-0.5 -mt-px bg-white rounded-sm transition-all duration-300 {}",
                    if is_open.get() { "scale-x-0 opacity-0" } else { "" }
                )></div>
                <div class=move || format!(
                    "absolute left-0 top-1/2 w-full h-0.5 -mt-px bg-white rounded-sm transition-transform duration-300 {}",
                    if is_open.get() { "translate-y-0 -rotate-45" } else { "translate-y-[5px]" }
                )></div>
            </button>
        </div>
    }
}

#[component]
fn MobileNavExpandable(
    label_key: &'static str,
    link: NavLink,
    on_open: Callback<ev::MouseEvent>,
) -> impl IntoView {
    let location = use_location();
    let i18n = I18n::use_ctx();
    let link_for_active = link.clone();

    view! {
        <button
            on:click=move |e| on_open.run(e)
            class="flex items-center justify-between w-full px-3 py-3 rounded-md transition-colors duration-150 active:bg-white/10"
        >
            <span class=move || format!(
                "text-[1.25rem] font-semibold tracking-tight transition-colors duration-150 {}",
                if link_or_child_active(&location.pathname.get(), &link_for_active) {
                    "text-white"
                } else {
                    "text-[#a3a3a3] group-active:text-white"
                }
            )>
                {move || translate(i18n.locale.get(), label_key)}
            </span>
            <ChevronRight class="w-[18px] h-[18px] text-[#737373] shrink-0".to_string()/>
        </button>
    }
}

#[component]
pub fn MobileNavDrawer(
    links: Signal<Vec<NavLink>>,
    is_open: ReadSignal<bool>,
    active_screen: ReadSignal<Option<usize>>,
    set_active_screen: WriteSignal<Option<usize>>,
    on_close: Callback<ev::MouseEvent>,
) -> impl IntoView {
    let location = use_location();
    let i18n = I18n::use_ctx();
    let session = AuthSession::use_ctx();
    let links_for_root = links.clone();
    let links_for_screens = links;

    view! {
        <div
            on:click=move |e| on_close.run(e)
            class=move || format!(
                "fixed top-16 inset-x-0 bottom-0 md:hidden bg-black/5 backdrop-blur-[2px] transition-opacity duration-300 ease-in-out z-30 {}",
                if is_open.get() {
                    "opacity-100 pointer-events-auto"
                } else {
                    "opacity-0 pointer-events-none"
                }
            )
        ></div>

        <div
            id="mobile-nav-drawer"
            class=move || format!(
                "absolute top-16 inset-x-0 md:hidden bg-canvas transition-all duration-500 ease-[cubic-bezier(0.32,0.72,0,1)] grid z-40 {}",
                if is_open.get() {
                    "grid-rows-[1fr] h-[calc(100dvh-4rem)]"
                } else {
                    "grid-rows-[0fr] h-0"
                }
            )
            style="overflow: hidden"
        >
            <div class="min-h-0 overflow-hidden">
                <div
                    class="flex w-[200%] h-full"
                    style=move || {
                        let rtl = i18n.locale.get().is_rtl();
                        if !is_open.get() {
                            "transform: translateX(0%); transition: none;".to_string()
                        } else if active_screen.get().is_some() {
                            if rtl {
                                "transform: translateX(50%); transition: transform 420ms cubic-bezier(0.32, 0.72, 0, 1);".to_string()
                            } else {
                                "transform: translateX(-50%); transition: transform 420ms cubic-bezier(0.32, 0.72, 0, 1);".to_string()
                            }
                        } else {
                            "transform: translateX(0%); transition: transform 420ms cubic-bezier(0.32, 0.72, 0, 1);".to_string()
                        }
                    }
                >
                    <div class="w-1/2 shrink-0 flex flex-col pb-8">
                        <div class="px-2 pt-3 sm:px-3">
                            {move || links_for_root
                                .get()
                                .into_iter()
                                .enumerate()
                                .map(|(i, link)| {
                                    let has_children = !link.children.is_empty();
                                    let href = link.href;
                                    let name_key = link.name_key;
                                    let on_open =
                                        Callback::new(move |_| set_active_screen.set(Some(i)));

                                    if has_children {
                                        view! {
                                            <MobileNavExpandable
                                                label_key=name_key
                                                link=link
                                                on_open=on_open
                                            />
                                        }
                                        .into_any()
                                    } else {
                                        view! {
                                            <MobileNavLink
                                                label_key=name_key
                                                href=href
                                                on_navigate=on_close
                                            />
                                        }
                                        .into_any()
                                    }
                                })
                                .collect_view()}

                            <Show when=move || !session.checking.get()>
                                {move || {
                                    mobile_auth_links(session.logged_in.get())
                                        .into_iter()
                                        .map(|link| {
                                            let href = link.href;
                                            let name_key = link.name_key;
                                            view! {
                                                <MobileNavLink
                                                    label_key=name_key
                                                    href=href
                                                    on_navigate=on_close
                                                />
                                            }
                                        })
                                        .collect_view()
                                }}
                            </Show>
                        </div>
                    </div>

                    <div class="w-1/2 shrink-0 flex flex-col pb-8">
                        <div class="px-2 pt-3 sm:px-3 flex flex-col">
                            {move || {
                                let links = links_for_screens.get();
                                (0..links.len()).map(|i| {
                                    let parent = links[i].clone();
                                    view! {
                                        <div class=move || format!(
                                            "flex-col {}",
                                            if active_screen.get() == Some(i) { "flex" } else { "hidden" }
                                        )>
                                            {parent
                                                .children
                                                .clone()
                                                .into_iter()
                                                .map(|sub| {
                                                    let sub_name = sub.name;
                                                    let sub_href_a = sub.href.clone();
                                                    let sub_href_b = sub.href;
                                                    view! {
                                                        <A
                                                            href=move || i18n.localize(&sub_href_a)
                                                            on:click=move |e| on_close.run(e)
                                                            attr:class=move || format!(
                                                                "group flex items-center w-full px-3 py-3 rounded-md transition-colors duration-150 active:bg-white/10 {}",
                                                                if is_active_path(&location.pathname.get(), &sub_href_b) {
                                                                    "text-white"
                                                                } else {
                                                                    "text-[#a3a3a3] group-active:text-white"
                                                                }
                                                            )
                                                        >
                                                            <span class="text-[19px] font-semibold tracking-tight">
                                                                {move || translate(i18n.locale.get(), &sub_name)}
                                                            </span>
                                                        </A>
                                                    }
                                                })
                                                .collect_view()}
                                        </div>
                                    }
                                })
                                .collect_view()
                            }}
                        </div>
                    </div>
                </div>
            </div>
        </div>
    }
}
