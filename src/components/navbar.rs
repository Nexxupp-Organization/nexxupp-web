use leptos::ev;
use leptos::leptos_dom::helpers::window_event_listener_untyped;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::use_location;

use crate::api::{ApiClient, TagResponse};
use crate::auth_session::AuthSession;
use crate::components::desktop_navbar::{DesktopNavbar, NavPillButton};
use crate::components::mobile_nav_drawer::{ChevronLeft, MenuToggle, MobileNavDrawer};
use crate::components::nav_links::{is_active_path, main_links, main_links_with_news_tags};
use crate::components::{LangSwitcher, Logo};
use crate::i18n::{I18n, translate};

#[component]
pub fn Navbar() -> impl IntoView {
    let location = use_location();
    let i18n = I18n::use_ctx();
    let session = AuthSession::use_ctx();
    let (is_open, set_open) = signal(false);
    let (active_screen, set_active_screen) = signal::<Option<usize>>(None);
    let (scrolled, set_scrolled) = signal(false);
    let (nav_tabs_hovered, set_nav_tabs_hovered) = signal(false);

    let main_links = main_links();
    let (news_tags, set_news_tags) = signal::<Option<Vec<TagResponse>>>(None);

    spawn_local({
        let api = expect_context::<ApiClient>();
        async move {
            if let Ok(tags) = api.news_tags().await {
                set_news_tags.set(Some(tags));
            }
        }
    });

    let (nav_links, set_nav_links) = signal(main_links.clone());

    Effect::new(move |_| {
        if let Some(tags) = news_tags.get() {
            set_nav_links.set(main_links_with_news_tags(&tags));
        }
    });

    let desktop_links = nav_links;
    let mobile_links = nav_links;

    let auth_pill_is_active =
        Signal::derive(move || is_active_path(&location.pathname.get(), "/auth"));
    let account_pill_is_active =
        Signal::derive(move || is_active_path(&location.pathname.get(), "/account"));

    let close_menu_cb = Callback::new(move |_: ev::MouseEvent| {
        set_open.set(false);
        set_active_screen.set(None);
    });

    let toggle_menu = move |_: ev::MouseEvent| {
        if is_open.get() {
            set_open.set(false);
            set_active_screen.set(None);
        } else {
            set_open.set(true);
        }
    };

    Effect::new(move |_| {
        let _ = location.pathname.get();
        set_open.set(false);
        set_active_screen.set(None);
    });

    Effect::new(move |_| {
        if is_open.get() {
            if let Some(window) = web_sys::window()
                && let Some(document) = window.document()
                && let Some(body) = document.body()
            {
                let _ = body.set_attribute("style", "overflow: hidden; touch-action: none;");
            }
        } else if let Some(window) = web_sys::window()
            && let Some(document) = window.document()
            && let Some(body) = document.body()
        {
            let _ = body.remove_attribute("style");
        }
    });

    // Solidify bar after leaving the top of the page (ElevenLabs-style scroll treatment).
    Effect::new(move |_| {
        let update = move || {
            if let Some(window) = web_sys::window() {
                let y = window.scroll_y().unwrap_or(0.0);
                set_scrolled.set(y > 8.0);
            }
        };
        update();
        let handle = window_event_listener_untyped("scroll", move |_| update());
        on_cleanup(move || drop(handle));
    });

    view! {
        <style>
            "
            .nx-navbar {
                transition:
                    background-color 220ms cubic-bezier(0.22, 1, 0.36, 1),
                    border-color 220ms cubic-bezier(0.22, 1, 0.36, 1),
                    backdrop-filter 220ms cubic-bezier(0.22, 1, 0.36, 1),
                    -webkit-backdrop-filter 220ms cubic-bezier(0.22, 1, 0.36, 1);
            }
            .nx-navbar[data-scrolled='false'] {
                background-color: transparent;
                border-bottom-color: transparent;
                backdrop-filter: none;
                -webkit-backdrop-filter: none;
            }
            .nx-navbar[data-scrolled='true'] {
                background-color: color-mix(in srgb, var(--color-canvas) 82%, transparent);
                border-bottom-color: transparent;
                backdrop-filter: blur(16px) saturate(1.4);
                -webkit-backdrop-filter: blur(16px) saturate(1.4);
            }
            .nx-navbar[data-menu-open='true'] {
                background-color: var(--color-canvas);
                border-bottom-color: transparent;
                backdrop-filter: none;
                -webkit-backdrop-filter: none;
            }
            .nx-nav-backdrop {
                position: fixed;
                inset: 0;
                z-index: 40;
                pointer-events: none;
                background: rgb(0 0 0 / 0.45);
                backdrop-filter: blur(14px) saturate(1.2);
                -webkit-backdrop-filter: blur(14px) saturate(1.2);
                opacity: 0;
                visibility: hidden;
                transition:
                    opacity 220ms cubic-bezier(0.22, 1, 0.36, 1),
                    visibility 0ms linear 220ms;
            }
            .nx-nav-backdrop[data-open='true'] {
                opacity: 1;
                visibility: visible;
                transition:
                    opacity 320ms cubic-bezier(0.32, 0.72, 0, 1),
                    visibility 0ms linear 0ms;
            }
            /* Solid black bar while the Apple sheet is open (continuous with the panel) */
            .nx-navbar[data-sheet-open='true'] {
                background-color: #000000 !important;
                backdrop-filter: none !important;
                -webkit-backdrop-filter: none !important;
            }
            @media (prefers-reduced-motion: reduce) {
                .nx-nav-backdrop {
                    transition: none !important;
                }
            }
            "
        </style>

        // Full-app blur when desktop nav tabs are hovered
        <div
            class="nx-nav-backdrop hidden md:block"
            data-open=move || if nav_tabs_hovered.get() { "true" } else { "false" }
            aria-hidden="true"
        ></div>

        <nav
            class="nx-navbar sticky top-0 z-50 flex h-16 w-full items-center border-0 selection:bg-transparent"
            style="font-family: Inter, ui-sans-serif, system-ui, sans-serif;"
            data-scrolled=move || if scrolled.get() { "true" } else { "false" }
            data-menu-open=move || if is_open.get() { "true" } else { "false" }
            data-sheet-open=move || if nav_tabs_hovered.get() { "true" } else { "false" }
            on:keydown=move |ev: ev::KeyboardEvent| {
                if ev.key() == "Escape" {
                    set_open.set(false);
                    set_active_screen.set(None);
                    set_nav_tabs_hovered.set(false);
                }
            }
        >
            // 3-zone bar: [Logo] [Nav links] [Auth CTAs]
            <div class="relative flex h-full w-full max-w-none items-center gap-6 px-5 sm:px-6 md:px-8">
                // Left — logo (or mobile back when in a sub-screen)
                <div class="relative z-50 flex shrink-0 items-center">
                    <Show
                        when=move || is_open.get() && active_screen.get().is_some()
                        fallback=move || {
                            view! {
                                <div class=move || format!(
                                    "flex shrink-0 items-center transition-opacity duration-200 {}",
                                    if is_open.get() {
                                        "opacity-0 pointer-events-none md:opacity-100 md:pointer-events-auto"
                                    } else {
                                        "opacity-100"
                                    }
                                )>
                                    <A
                                        href=move || i18n.localize("/")
                                        attr:class="group shrink-0 transition-opacity duration-150 hover:opacity-70"
                                    >
                                        <Logo />
                                    </A>
                                </div>
                            }
                        }
                    >
                        <button
                            on:click=move |_| set_active_screen.set(None)
                            class="md:hidden flex items-center justify-center min-w-[44px] min-h-[44px] -ms-2 active:opacity-60 transition-opacity"
                            aria-label=move || translate(i18n.locale.get(), "nav.back")
                        >
                            <ChevronLeft class="w-[18px] h-[18px] text-white rtl:rotate-180 shrink-0".to_string()/>
                        </button>
                    </Show>
                </div>

                // Center — primary product/site links (desktop)
                <div class="relative z-50 hidden min-w-0 flex-1 items-center md:flex">
                    <DesktopNavbar
                        links=desktop_links.into()
                        on_hover_change=Callback::new(move |hovered| {
                            set_nav_tabs_hovered.set(hovered);
                        })
                    />
                </div>

                // Right — lang + Try Nexxupp / Account
                <div class="relative z-50 ms-auto flex shrink-0 items-center gap-2 sm:gap-3">
                    <div class="hidden md:flex items-center">
                        <LangSwitcher />
                    </div>

                    <Show when=move || !session.checking.get()>
                        <div class="hidden md:flex items-center">
                            {move || if session.logged_in.get() {
                                view! {
                                    <NavPillButton
                                        name_key="nav.account"
                                        href="/account"
                                        is_active=account_pill_is_active
                                    />
                                }.into_any()
                            } else {
                                view! {
                                    <NavPillButton
                                        name_key="nav.start"
                                        href="/auth"
                                        is_active=auth_pill_is_active
                                    />
                                }.into_any()
                            }}
                        </div>
                    </Show>

                    <MenuToggle
                        is_open=is_open
                        on_toggle=Callback::new(toggle_menu)
                    />
                </div>

                <MobileNavDrawer
                    links=mobile_links.into()
                    is_open=is_open
                    active_screen=active_screen
                    set_active_screen=set_active_screen
                    on_close=close_menu_cb
                />
            </div>
        </nav>
    }
}
