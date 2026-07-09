use leptos::ev;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_location;

use crate::auth_session::AuthSession;
use crate::components::{LangSwitcher, Logo};
use crate::i18n::{I18n, strip_locale_prefix, translate};

#[derive(Clone)]
struct SubLink {
    name_key: &'static str,
    href: &'static str,
}

#[derive(Clone)]
struct NavLink {
    name_key: &'static str,
    href: &'static str,
    children: Vec<SubLink>,
}

fn main_links() -> Vec<NavLink> {
    vec![
        NavLink {
            name_key: "nav.home",
            href: "/",
            children: vec![
                SubLink {
                    name_key: "nav.sub.overview",
                    href: "/",
                },
                SubLink {
                    name_key: "nav.sub.whats_new",
                    href: "/news",
                },
            ],
        },
        NavLink {
            name_key: "nav.about",
            href: "/about",
            children: vec![
                SubLink {
                    name_key: "nav.sub.our_story",
                    href: "/about/story",
                },
                SubLink {
                    name_key: "nav.sub.team",
                    href: "/about/team",
                },
                SubLink {
                    name_key: "nav.sub.careers",
                    href: "/about/careers",
                },
            ],
        },
        NavLink {
            name_key: "nav.news",
            href: "/news",
            children: vec![],
        },
        NavLink {
            name_key: "nav.products",
            href: "/products",
            children: vec![],
        },
        NavLink {
            name_key: "nav.calendar",
            href: "/calendar",
            children: vec![],
        },
        NavLink {
            name_key: "nav.contact",
            href: "/contact",
            children: vec![
                SubLink {
                    name_key: "nav.sub.support",
                    href: "/contact/support",
                },
                SubLink {
                    name_key: "nav.sub.sales",
                    href: "/contact/sales",
                },
            ],
        },
        NavLink {
            name_key: "nav.pricing",
            href: "/pricing",
            children: vec![
                SubLink {
                    name_key: "nav.sub.plans",
                    href: "/pricing/plans",
                },
                SubLink {
                    name_key: "nav.sub.enterprise",
                    href: "/pricing/enterprise",
                },
            ],
        },
    ]
}

fn mobile_auth_links(logged_in: bool) -> Vec<NavLink> {
    if logged_in {
        vec![NavLink {
            name_key: "nav.account",
            href: "/account",
            children: vec![],
        }]
    } else {
        vec![
            NavLink {
                name_key: "nav.login",
                href: "/auth",
                children: vec![],
            },
            NavLink {
                name_key: "nav.signup",
                href: "/auth?tab=register",
                children: vec![],
            },
        ]
    }
}

fn is_active_path(current: &str, href: &str) -> bool {
    let (stripped, _) = strip_locale_prefix(current);
    let href_path = href.split('?').next().unwrap_or(href);
    if href_path == "/" {
        return stripped == "/";
    }
    stripped == href_path || stripped.starts_with(&format!("{href_path}/"))
}

fn link_or_child_active(current: &str, link: &NavLink) -> bool {
    is_active_path(current, link.href)
        || link
            .children
            .iter()
            .any(|child| is_active_path(current, child.href))
}

#[component]
fn ChevronRight(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <svg
            class=class
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
        >
            <path d="m9 18 6-6-6-6"/>
        </svg>
    }
}

#[component]
fn ChevronLeft(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <svg
            class=class
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
        >
            <path d="m15 18-6-6 6-6"/>
        </svg>
    }
}

#[component]
fn DesktopNavLink(
    link: NavLink,
    index: usize,
    active_dropdown: Signal<Option<usize>>,
    on_enter: Callback<usize>,
    on_leave: Callback<()>,
) -> impl IntoView {
    let location = use_location();
    let i18n = I18n::use_ctx();
    let link_for_label = link.clone();
    let href = link.href;
    let name_key = link.name_key;
    let children = link.children.clone();
    let has_children = !children.is_empty();

    let is_open = move || active_dropdown.get() == Some(index);

    view! {
        <div
            class="relative py-2"
            on:mouseenter=move |_| on_enter.run(index)
            on:mouseleave=move |_| on_leave.run(())
        >
            <A
                href=move || i18n.localize(href)
                attr:class="group relative block text-[12px] font-normal tracking-tight select-none focus-visible:outline-none focus-visible:text-brand rounded-sm"
            >
                <span class=move || format!(
                    "block leading-4 transition-colors duration-200 ease-out group-hover:text-brand {}",
                    if link_or_child_active(&location.pathname.get(), &link_for_label) {
                        "text-brand"
                    } else {
                        "text-[#1a1a1a] group-hover:text-brand"
                    }
                )>
                    {move || translate(i18n.locale.get(), name_key)}
                </span>
            </A>

            <Show when=move || has_children fallback=|| ()>
                <div
                    class=move || format!(
                        "absolute left-1/2 top-full pt-3 -translate-x-1/2 origin-top transition-all duration-300 ease-[cubic-bezier(0.16,1,0.3,1)] transform-gpu {}",
                        if is_open() {
                            "opacity-100 scale-100 translate-y-0 pointer-events-auto"
                        } else {
                            "opacity-0 scale-95 -translate-y-1 pointer-events-none"
                        }
                    )
                >
                    // Caret pointing back up at the active tab
                    <div class="absolute left-1/2 top-1.5 -translate-x-1/2 w-2.5 h-2.5 rotate-45 bg-canvas-elevated ring-1 ring-black/[0.06] rounded-[2px]"></div>

                    <div class="relative flex flex-col items-stretch gap-0.5 min-w-[180px] rounded-2xl bg-canvas-elevated/95 backdrop-blur-2xl shadow-xl shadow-black/[0.12] ring-1 ring-black/[0.06] p-2">
                        {children
                            .clone()
                            .into_iter()
                            .enumerate()
                            .map(|(child_i, sub)| {
                                let sub_href = sub.href;
                                let sub_key = sub.name_key;
                                let delay_style = format!("transition-delay: {}ms;", child_i * 25);
                                view! {
                                    <A
                                        href=move || i18n.localize(sub_href)
                                        attr:style=delay_style
                                        attr:class=move || format!(
                                            "group/item flex items-center justify-between gap-3 text-[13px] font-normal tracking-tight text-[#1a1a1a] rounded-[10px] px-3 py-2.5 whitespace-nowrap transition-all duration-200 ease-out hover:bg-[#294024]/[0.06] hover:text-[#294024] hover:pl-4 {}",
                                            if is_open() { "opacity-100 translate-x-0" } else { "opacity-0 -translate-x-1" }
                                        )
                                    >
                                        <span>{move || translate(i18n.locale.get(), sub_key)}</span>
                                        <span class="opacity-0 group-hover/item:opacity-100 -translate-x-1 group-hover/item:translate-x-0 transition-all duration-200 ease-out text-[#294024]">
                                            <ChevronRight class="w-3.5 h-3.5".to_string()/>
                                        </span>
                                    </A>
                                }
                            })
                            .collect_view()}
                    </div>
                </div>
            </Show>
        </div>
    }
}

#[component]
fn NavPillButton(
    name_key: &'static str,
    href: &'static str,
    is_active: Signal<bool>,
) -> impl IntoView {
    let i18n = I18n::use_ctx();

    const PILL_COLOR: &str = "#294024";
    const PILL_COLOR_HOVER: &str = "#1e2f1a";

    let link_class = move || {
        format!(
            "reveal-btn reveal-btn-nav group relative isolate inline-flex shrink-0 items-center gap-1.5 px-4 py-[7px] select-none overflow-hidden rounded-full focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-offset-1 focus-visible:ring-offset-canvas{}",
            if is_active.get() {
                " reveal-btn-nav--active"
            } else {
                ""
            }
        )
    };

    let button_style = format!(
        "background-color: {PILL_COLOR} !important; --reveal-btn-color: {PILL_COLOR}; --reveal-btn-color-hover: {PILL_COLOR_HOVER};"
    );

    view! {
        <A href=move || i18n.localize(href) attr:class=link_class attr:style=button_style>
            <span
                class="reveal-btn-fill"
                style=format!("background-color: {PILL_COLOR_HOVER} !important;")
                aria-hidden="true"
            ></span>

            <span
                class="reveal-btn-label relative z-10 text-[13px] font-medium tracking-tight"
                style="color: #ffffff !important;"
            >
                {move || translate(i18n.locale.get(), name_key)}
            </span>
        </A>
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
            attr:class="flex items-center justify-between w-full px-3 py-3 rounded-xl transition-colors duration-150 active:bg-canvas-muted/80"
        >
            <span class=move || format!(
                "text-[19px] font-semibold tracking-tight transition-colors duration-150 {}",
                if is_active_path(&location.pathname.get(), href) {
                    "text-brand"
                } else {
                    "text-sage group-active:text-brand"
                }
            )>
                {move || translate(i18n.locale.get(), label_key)}
            </span>
        </A>
    }
}

#[component]
fn MenuToggle(is_open: ReadSignal<bool>, on_toggle: Callback<ev::MouseEvent>) -> impl IntoView {
    view! {
        <div class="menu-toggle-hit">
            <button
                type="button"
                on:click=move |e| on_toggle.run(e)
                class=move || format!(
                    "menu-toggle {}",
                    if is_open.get() { "menu-toggle-open" } else { "" }
                )
                aria-label=move || if is_open.get() { "Close menu" } else { "Open menu" }
                aria-expanded=move || is_open.get().to_string()
                aria-controls="mobile-nav-drawer"
            >
                <div class="menu-toggle-bar menu-toggle-bar-top"></div>
                <div class="menu-toggle-bar menu-toggle-bar-mid"></div>
                <div class="menu-toggle-bar menu-toggle-bar-bot"></div>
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
            class="flex items-center justify-between w-full px-3 py-3 rounded-xl transition-colors duration-150 active:bg-canvas-muted/80"
        >
            <span class=move || format!(
                "text-[19px] font-semibold tracking-tight transition-colors duration-150 {}",
                if link_or_child_active(&location.pathname.get(), &link_for_active) {
                    "text-brand"
                } else {
                    "text-sage group-active:text-brand"
                }
            )>
                {move || translate(i18n.locale.get(), label_key)}
            </span>
            <ChevronRight class="w-[18px] h-[18px] text-sage-faint shrink-0".to_string()/>
        </button>
    }
}

#[component]
pub fn Navbar() -> impl IntoView {
    let location = use_location();
    let i18n = I18n::use_ctx();
    let session = AuthSession::use_ctx();
    let (is_open, set_open) = signal(false);
    let (active_screen, set_active_screen) = signal::<Option<usize>>(None);

    let main_links = main_links();
    let link_count = main_links.len();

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

    let (active_dropdown, set_active_dropdown) = signal::<Option<usize>>(None);

    let on_dropdown_enter = Callback::new(move |i: usize| {
        set_active_dropdown.set(Some(i));
    });

    let on_dropdown_leave = Callback::new(move |_: ()| {
        set_active_dropdown.set(None);
    });

    Effect::new(move |_| {
        let _ = location.pathname.get();
        set_open.set(false);
        set_active_screen.set(None);
    });

    Effect::new(move |_| {
        if is_open.get() {
            if let Some(window) = web_sys::window() {
                if let Some(document) = window.document() {
                    if let Some(body) = document.body() {
                        let _ =
                            body.set_attribute("style", "overflow: hidden; touch-action: none;");
                    }
                }
            }
        } else if let Some(window) = web_sys::window() {
            if let Some(document) = window.document() {
                if let Some(body) = document.body() {
                    let _ = body.remove_attribute("style");
                }
            }
        }
    });

    view! {
        <nav
            class=move || format!(
                "sticky top-0 z-50 w-full h-[44px] flex items-center selection:bg-transparent backdrop-blur-xl {}",
                if is_open.get() { "bg-canvas" } else { "bg-canvas/90" }
            )
            on:keydown=move |ev: ev::KeyboardEvent| {
                if ev.key() == "Escape" {
                    set_open.set(false);
                    set_active_screen.set(None);
                }
            }
        >
            <div class="w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px] flex items-center justify-between h-full relative">

                <div class="flex items-center z-50 min-w-0 sm:min-w-[200px]">
                    <Show
                        when=move || is_open.get() && active_screen.get().is_some()
                        fallback=move || {
                            view! {
                                <div class=move || format!(
                                    "flex items-center gap-2 transition-opacity duration-300 {}",
                                    if is_open.get() {
                                        "opacity-0 pointer-events-none md:opacity-100 md:pointer-events-auto"
                                    } else {
                                        "opacity-100"
                                    }
                                )>
                                    <A href=move || i18n.localize("/") attr:class="group shrink-0 hover:opacity-80 transition-opacity duration-200">
                                        <Logo />
                                    </A>
                                    <LangSwitcher />
                                </div>
                            }
                        }
                    >
                        <button
                            on:click=move |_| set_active_screen.set(None)
                            class="md:hidden flex items-center justify-center min-w-[44px] min-h-[44px] -ms-2 active:opacity-70 transition-opacity"
                            aria-label=move || translate(i18n.locale.get(), "nav.back")
                        >
                            <ChevronLeft class="w-[18px] h-[18px] text-sage rtl:rotate-180 shrink-0".to_string()/>
                        </button>
                    </Show>
                </div>

                <div class="hidden md:block flex-1"></div>

                <div class="flex items-center gap-3 md:gap-5 z-50">
                    <div class="hidden md:flex items-center gap-7">
                        {main_links
                            .clone()
                            .into_iter()
                            .enumerate()
                            .map(|(i, link)| view! {
                                <DesktopNavLink
                                    link=link
                                    index=i
                                    active_dropdown=Signal::from(active_dropdown)
                                    on_enter=on_dropdown_enter
                                    on_leave=on_dropdown_leave
                                />
                            })
                            .collect_view()}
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

                <div
                    on:click=move |e| close_menu_cb.run(e)
                    class=move || format!(
                        "fixed top-[44px] inset-x-0 bottom-0 md:hidden bg-brand/10 backdrop-blur-[2px] transition-opacity duration-300 ease-in-out z-30 {}",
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
                        "absolute top-[44px] inset-x-0 md:hidden bg-canvas transition-all duration-500 ease-[cubic-bezier(0.32,0.72,0,1)] grid z-40 {}",
                        if is_open.get() {
                            "grid-rows-[1fr] h-[calc(100dvh-44px)]"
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
                                    {main_links
                                        .clone()
                                        .into_iter()
                                        .enumerate()
                                        .map(|(i, link)| {
                                            let has_children = !link.children.is_empty();
                                            let href = link.href;
                                            let name_key = link.name_key;
                                            let on_open = Callback::new(move |_| set_active_screen.set(Some(i)));

                                            if has_children {
                                                view! {
                                                    <MobileNavExpandable
                                                        label_key=name_key
                                                        link=link
                                                        on_open=on_open
                                                    />
                                                }.into_any()
                                            } else {
                                                view! {
                                                    <MobileNavLink
                                                        label_key=name_key
                                                        href=href
                                                        on_navigate=close_menu_cb
                                                    />
                                                }.into_any()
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
                                                            on_navigate=close_menu_cb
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
                                    {(0..link_count).map(|i| {
                                        let links_for_screen = main_links.clone();
                                        let parent = links_for_screen[i].clone();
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
                                                        let sub_href = sub.href;
                                                        let sub_key = sub.name_key;
                                                        view! {
                                                            <A
                                                                href=move || i18n.localize(sub_href)
                                                                on:click=move |e| close_menu_cb.run(e)
                                                                attr:class=move || format!(
                                                                    "group flex items-center w-full px-3 py-3 rounded-xl transition-colors duration-150 active:bg-canvas-muted/80 {}",
                                                                    if is_active_path(&location.pathname.get(), sub_href) {
                                                                        "text-brand"
                                                                    } else {
                                                                        "text-sage group-active:text-brand"
                                                                    }
                                                                )
                                                            >
                                                                <span class="text-[19px] font-semibold tracking-tight">
                                                                    {move || translate(i18n.locale.get(), sub_key)}
                                                                </span>
                                                            </A>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                        </div>
                    </div>
                </div>

            </div>
        </nav>
    }
}