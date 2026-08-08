use gloo_timers::future::TimeoutFuture;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::task::{spawn_local, tick};
use leptos_router::components::A;
use leptos_router::hooks::use_location;
use wasm_bindgen::JsCast;

use crate::components::nav_links::{NavLink, link_or_child_active};
use crate::i18n::{I18n, translate};

const PRIMARY_NAV_FLYOUT_ID: &str = "primary-nav-flyout";
const CLOSE_DELAY_MS: u32 = 140;
const APPLE_EASE: &str = "cubic-bezier(0.32, 0.72, 0, 1)";

#[component]
fn DesktopNavLink(
    link: NavLink,
    index: usize,
    active_dropdown: Signal<Option<usize>>,
    on_enter: Callback<usize>,
) -> impl IntoView {
    let location = use_location();
    let i18n = I18n::use_ctx();
    let link_for_class = link.clone();
    let link_for_aria = link.clone();
    let href = link.href;
    let name_key = link.name_key;
    let has_children = !link.children.is_empty();

    let is_open = move || active_dropdown.get() == Some(index);
    let state = move || if is_open() { "open" } else { "closed" };

    let trigger_class = move || {
        let _ = link_or_child_active(&location.pathname.get(), &link_for_class);
        "inline-flex w-max items-center justify-center gap-1 rounded-md px-2.5 py-1.5 text-[13px] font-medium leading-none tracking-[-0.01em] transition-[color,opacity] duration-200 outline-none focus-visible:ring-2 focus-visible:ring-white/20 focus-visible:outline-none disabled:pointer-events-none disabled:opacity-50 [font-family:Inter,ui-sans-serif,system-ui,sans-serif] text-white".to_string()
    };

    view! {
        <div
            class="relative"
            data-slot="navigation-menu-item"
            on:mouseenter=move |_: ev::MouseEvent| on_enter.run(index)
        >
            <A
                href=move || i18n.localize(href)
                attr:class=trigger_class
                attr:data-slot="navigation-menu-trigger"
                attr:data-state=state
                on:focus=move |_: ev::FocusEvent| on_enter.run(index)
                attr:aria-expanded=move || (is_open() && has_children).to_string()
                attr:aria-controls=has_children.then_some(PRIMARY_NAV_FLYOUT_ID)
                attr:aria-current=move || {
                    if link_or_child_active(&location.pathname.get(), &link_for_aria) {
                        "page"
                    } else {
                        "false"
                    }
                }
            >
                <span>{move || translate(i18n.locale.get(), name_key)}</span>
            </A>
        </div>
    }
}

/// Apple-style full-width falling nav sheet with animated height morph between tabs.
#[component]
pub fn DesktopNavbar(
    links: Signal<Vec<NavLink>>,
    /// Notifies parent when the falling sheet is open (for full-app backdrop blur).
    #[prop(optional)]
    on_hover_change: Option<Callback<bool>>,
) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let (active_dropdown, set_active_dropdown) = signal::<Option<usize>>(None);
    let (close_token, set_close_token) = signal(0u32);
    let nav_menu_ref: NodeRef<html::Div> = NodeRef::new();

    let notify_open = move |open: bool| {
        if let Some(cb) = on_hover_change {
            cb.run(open);
        }
    };

    let cancel_close = move || {
        set_close_token.update(|t| *t = t.wrapping_add(1));
    };

    let schedule_close = move || {
        set_close_token.update(|t| *t = t.wrapping_add(1));
        let token = close_token.get_untracked();
        spawn_local(async move {
            TimeoutFuture::new(CLOSE_DELAY_MS).await;
            if close_token.get_untracked() == token {
                set_active_dropdown.set(None);
                notify_open(false);
            }
        });
    };

    let links_for_enter = links;
    let on_tab_enter = Callback::new(move |idx: usize| {
        cancel_close();
        if links_for_enter.get()[idx].children.is_empty() {
            set_active_dropdown.set(None);
            notify_open(false);
            return;
        }
        set_active_dropdown.set(Some(idx));
        notify_open(true);
    });

    let close_sheet_now = move || {
        cancel_close();
        set_active_dropdown.set(None);
        notify_open(false);
    };

    let handle_menu_focus_out = move |e: ev::FocusEvent| {
        let still_inside = nav_menu_ref
            .get()
            .zip(e.related_target())
            .and_then(|(wrapper, target)| {
                target
                    .dyn_into::<web_sys::Node>()
                    .ok()
                    .map(|n| (wrapper, n))
            })
            .map(|(wrapper, node)| wrapper.contains(Some(&node)))
            .unwrap_or(false);
        if !still_inside {
            schedule_close();
        }
    };

    let links_for_view = links;
    let location = use_location();

    Effect::new(move |_| {
        let _ = location.pathname.get();
        close_sheet_now();
    });

    let sheet_open = Signal::derive(move || active_dropdown.get().is_some());

    // Measure the sheet content so the panel can animate its height when the
    // number of sublinks changes between tabs (CSS can't animate `auto` height).
    let panel_ref: NodeRef<html::Div> = NodeRef::new();
    let content_ref: NodeRef<html::Div> = NodeRef::new();

    Effect::new(move |_| {
        let _ = active_dropdown.get();
        let open = active_dropdown.get_untracked().is_some();
        spawn_local(async move {
            tick().await;
            if let (Some(panel), Some(content)) = (panel_ref.get(), content_ref.get()) {
                let target = if open {
                    content
                        .dyn_ref::<web_sys::Element>()
                        .map(|e| e.scroll_height())
                        .unwrap_or(0)
                } else {
                    0
                };
                if let Some(el) = panel.dyn_ref::<web_sys::HtmlElement>() {
                    let _ = el.style().set_property("height", &format!("{target}px"));
                }
            }
        });
    });

    view! {
        <style>
            {format!(
                r#"
            /* ── Apple global nav: full-width sheet with height morph ── */
            .apple-nav-sheet {{
                position: fixed;
                left: 0;
                right: 0;
                top: 4rem;
                z-index: 45;
                pointer-events: none;
            }}
            .apple-nav-sheet[data-open='true'] {{
                pointer-events: auto;
            }}

            .apple-nav-sheet__panel {{
                background: #000000;
                border-bottom: 1px solid rgb(255 255 255 / 0.08);
                overflow: hidden;
                height: 0;
                opacity: 0;
                transform: translate3d(0, -10px, 0);
                transition:
                    height 440ms {ease},
                    opacity 280ms {ease},
                    transform 440ms {ease};
                will-change: height, opacity, transform;
            }}
            .apple-nav-sheet[data-open='true'] .apple-nav-sheet__panel {{
                opacity: 1;
                transform: translate3d(0, 0, 0);
            }}

            .apple-nav-sheet__content {{
                width: 100%;
                max-width: 980px;
                margin: 0 auto;
                padding: 2.5rem 1.5rem 3rem;
                box-sizing: border-box;
            }}

            /* Content swap when switching tabs (different amount of links) */
            .apple-nav-sheet__swap {{
                animation: apple-nav-content-in 380ms {ease} both;
            }}
            @keyframes apple-nav-content-in {{
                from {{
                    opacity: 0;
                    transform: translate3d(0, 10px, 0);
                    filter: blur(4px);
                }}
                to {{
                    opacity: 1;
                    transform: translate3d(0, 0, 0);
                    filter: blur(0);
                }}
            }}

            .apple-nav-sheet__list {{
                display: flex;
                flex-direction: column;
                align-items: flex-start;
                gap: 0.15rem;
                list-style: none;
                margin: 0;
                padding: 0;
            }}

            .apple-nav-sheet__list li {{
                animation: apple-nav-link-in 360ms {ease} both;
            }}
            .apple-nav-sheet__list li:nth-child(1) {{ animation-delay: 30ms; }}
            .apple-nav-sheet__list li:nth-child(2) {{ animation-delay: 55ms; }}
            .apple-nav-sheet__list li:nth-child(3) {{ animation-delay: 80ms; }}
            .apple-nav-sheet__list li:nth-child(4) {{ animation-delay: 105ms; }}
            .apple-nav-sheet__list li:nth-child(5) {{ animation-delay: 130ms; }}
            .apple-nav-sheet__list li:nth-child(6) {{ animation-delay: 155ms; }}
            .apple-nav-sheet__list li:nth-child(7) {{ animation-delay: 180ms; }}
            .apple-nav-sheet__list li:nth-child(8) {{ animation-delay: 205ms; }}
            .apple-nav-sheet__list li:nth-child(9) {{ animation-delay: 230ms; }}
            .apple-nav-sheet__list li:nth-child(10) {{ animation-delay: 255ms; }}

            @keyframes apple-nav-link-in {{
                from {{
                    opacity: 0;
                    transform: translate3d(0, 8px, 0);
                }}
                to {{
                    opacity: 1;
                    transform: translate3d(0, 0, 0);
                }}
            }}

            .apple-nav-sheet__link {{
                display: inline-flex;
                align-items: center;
                padding: 0.35rem 0;
                font-size: 1.5rem;
                font-weight: 600;
                letter-spacing: -0.02em;
                line-height: 1.2;
                color: #f5f5f7;
                text-decoration: none;
                opacity: 0.9;
                transition: opacity 180ms ease, color 180ms ease;
            }}
            .apple-nav-sheet__link:hover,
            .apple-nav-sheet__link:focus-visible {{
                opacity: 1;
                color: #ffffff;
                outline: none;
            }}
            /* Dim non-hovered links once the mouse is inside the list (gap-safe,
               so moving between items doesn't toggle all back to white) */
            .apple-nav-sheet__list:hover li:not(:hover) .apple-nav-sheet__link {{
                opacity: 1;
                color: rgb(138 138 138);
            }}
            .nav-tabs:hover [data-slot='navigation-menu-trigger']:not(:hover):not([data-state='open']) {{
                color: rgb(138 138 138);
            }}

            @media (max-width: 767px) {{
                .apple-nav-sheet {{ display: none !important; }}
            }}

            @media (prefers-reduced-motion: reduce) {{
                .apple-nav-sheet__panel,
                .apple-nav-sheet__swap,
                .apple-nav-sheet__list li {{
                    transition: none !important;
                    animation: none !important;
                    filter: none !important;
                    transform: none !important;
                }}
            }}
            "#,
                ease = APPLE_EASE
            )}
        </style>

        <div
            class="group/navigation-menu relative flex max-w-max items-center justify-start"
            node_ref=nav_menu_ref
            on:mouseleave=move |_: ev::MouseEvent| schedule_close()
            on:focusout=handle_menu_focus_out
        >
            <div
                data-slot="navigation-menu-list"
                class="group nav-tabs flex list-none items-center justify-start gap-0.5"
            >
                {links
                    .get()
                    .into_iter()
                    .enumerate()
                    .map(|(i, link)| {
                        view! {
                            <DesktopNavLink
                                link=link
                                index=i
                                active_dropdown=Signal::from(active_dropdown)
                                on_enter=on_tab_enter
                            />
                        }
                    })
                    .collect_view()}
            </div>

            <div
                id=PRIMARY_NAV_FLYOUT_ID
                class="apple-nav-sheet"
                data-open=move || if sheet_open.get() { "true" } else { "false" }
                on:mouseenter=move |_| cancel_close()
                on:mouseleave=move |_| schedule_close()
            >
                <div
                    class="apple-nav-sheet__panel"
                    node_ref=panel_ref
                >
                    <div
                        class="apple-nav-sheet__content"
                        node_ref=content_ref
                    >
                        {move || {
                            let current_links = links_for_view.get();
                            let children = active_dropdown
                                .get()
                                .and_then(|idx| current_links.get(idx))
                                .map(|link| link.children.clone())
                                .unwrap_or_default();
                            view! {
                                <div
                                    class="apple-nav-sheet__swap"
                                >
                                    <ul class="apple-nav-sheet__list" role="list">
                                        {children
                                            .into_iter()
                                            .map(|sub| {
                                                let sub_href = sub.href.clone();
                                                let sub_name = sub.name;
                                                view! {
                                                    <li>
                                                        <A
                                                            href=move || i18n.localize(&sub_href)
                                                            attr:class="apple-nav-sheet__link"
                                                            attr:data-slot="navigation-menu-link"
                                                        >
                                                            {move || translate(i18n.locale.get(), &sub_name)}
                                                        </A>
                                                    </li>
                                                }
                                            })
                                            .collect_view()}
                                    </ul>
                                </div>
                            }
                        }}
                    </div>
                </div>
            </div>
        </div>
    }
}

/// Secondary text action (e.g. Log in).
#[component]
pub fn NavTextLink(
    name_key: &'static str,
    href: &'static str,
    _is_active: Signal<bool>,
) -> impl IntoView {
    let i18n = I18n::use_ctx();

    let link_class = move || {
        "inline-flex h-9 shrink-0 items-center justify-center rounded-md px-3 text-[13px] font-medium leading-none tracking-[-0.01em] transition-[color,opacity] duration-200 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-white/20 [font-family:Inter,ui-sans-serif,system-ui,sans-serif] text-white".to_string()
    };

    view! {
        <A href=move || i18n.localize(href) attr:class=link_class>
            {move || translate(i18n.locale.get(), name_key)}
        </A>
    }
}

/// Primary filled CTA (e.g. Sign up). Matches the hero `RevealButton` treatment:
/// a black fill rises from the bottom on hover and inverts the label.
#[component]
pub fn NavPillButton(
    name_key: &'static str,
    href: &'static str,
    is_active: Signal<bool>,
) -> impl IntoView {
    let i18n = I18n::use_ctx();

    let link_class = move || {
        let base = "reveal-btn group relative inline-flex h-9 shrink-0 items-center justify-center overflow-hidden rounded-full bg-white px-4 text-[13px] font-medium leading-none tracking-[-0.01em] text-black transition-[transform,box-shadow] duration-300 ease-[cubic-bezier(0.32,0.72,0,1)] hover:scale-[1.02] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-white/25 focus-visible:ring-offset-2 focus-visible:ring-offset-black active:scale-[0.99] [font-family:Inter,ui-sans-serif,system-ui,sans-serif]";
        if is_active.get() {
            format!("{base} ring-2 ring-white/20 ring-offset-1 ring-offset-black")
        } else {
            base.to_string()
        }
    };

    view! {
        <style>
            "
            .reveal-btn__fill {
                position: absolute;
                inset: 0;
                z-index: 0;
                background: #000000;
                transform: translate3d(0, 101%, 0);
                transition: transform 420ms cubic-bezier(0.32, 0.72, 0, 1);
                border-radius: inherit;
                pointer-events: none;
            }
            .reveal-btn:hover .reveal-btn__fill,
            .reveal-btn:focus-visible .reveal-btn__fill {
                transform: translate3d(0, 0, 0);
            }
            .reveal-btn__label {
                position: relative;
                z-index: 1;
                color: #000000;
                transition: color 280ms cubic-bezier(0.32, 0.72, 0, 1) 40ms;
            }
            .reveal-btn:hover .reveal-btn__label,
            .reveal-btn:focus-visible .reveal-btn__label {
                color: #ffffff;
            }
            "
        </style>

        <A href=move || i18n.localize(href) attr:class=link_class>
            <span class="reveal-btn__fill" aria-hidden="true"></span>
            <span class="reveal-btn__label">
                {move || translate(i18n.locale.get(), name_key)}
            </span>
        </A>
    }
}

/// Avatar button for logged-in users — shows user's avatar with dropdown on hover/click.
#[component]
pub fn NavAvatarButton(avatar_url: Option<String>, username: Option<String>) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let (open, set_open) = signal(false);

    let username_display = username.clone();
    let username_sub = username.clone();
    let display_name = Signal::derive(move || {
        username_display
            .as_deref()
            .filter(|s| !s.is_empty())
            .or_else(|| Some(i18n.locale.get().short_code()))
            .unwrap_or("User")
            .to_string()
    });
    let shown_username =
        Signal::derive(
            move || match username_sub.as_deref().filter(|s| !s.is_empty()) {
                Some(name) => name.to_string(),
                None => display_name.get(),
            },
        );

    view! {
        <div class="relative" on:mouseenter=move |_| set_open.set(true) on:mouseleave=move |_| set_open.set(false)>
            <button
                class="group relative flex h-9 w-9 shrink-0 items-center justify-center overflow-hidden rounded-full bg-white/5 border border-white/10 transition-[background-color,border-color] duration-200 hover:bg-white/10 hover:border-white/20 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-white/20 active:scale-[0.97]"
                on:click=move |_| set_open.update(|o| *o = !*o)
                aria-expanded=move || open.get().to_string()
                aria-haspopup="true"
                aria-label=move || translate(i18n.locale.get(), "nav.account")
            >
                {avatar_url.clone().filter(|s| !s.is_empty()).map(|url| view! {
                    <img
                        src=url
                        alt=move || format!("{} avatar", display_name.get())
                        class="h-full w-full object-cover"
                        loading="lazy"
                    />
                })}
                {avatar_url.clone().filter(|s| s.is_empty()).is_none().then(|| view! {
                    <div class="flex h-full w-full items-center justify-center bg-gradient-to-br from-brand/30 to-brand/10">
                        <span class="text-[12px] font-semibold text-white">
                            {move || display_name.get().chars().next().unwrap_or('U').to_uppercase().to_string()}
                        </span>
                    </div>
                })}
            </button>

            <Show when=move || open.get()>
                <div class="absolute right-0 top-full mt-2 z-50 w-56 animate-in fade-in-0 zoom-in-95 duration-150 origin-top-right">
                    <div class="rounded-xl border border-white/10 bg-canvas-elevated/95 backdrop-blur-xl shadow-[0_20px_40px_rgba(0,0,0,0.4)] overflow-hidden">
                        <div class="px-4 py-3 border-b border-white/10">
                            <p class="text-[13px] font-medium text-white">{move || display_name.get()}</p>
                            <p class="text-[11px] text-white/50 truncate mt-0.5">{move || shown_username.get()}</p>
                        </div>
                        <A
                            href=move || i18n.localize("/account")
                            attr:class="flex items-center gap-3 px-4 py-2.5 text-[13px] font-medium text-white/90 hover:text-white hover:bg-white/5 transition-colors"
                        >
                            <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M16 7a4 4 0 11-8 0 4 4 0 018 0zM12 14a7 7 0 00-7 7h14a7 7 0 00-7-7z"/></svg>
                            <span>{move || translate(i18n.locale.get(), "nav.account")}</span>
                        </A>
                        <A
                            href=move || i18n.localize("/news")
                            attr:class="flex items-center gap-3 px-4 py-2.5 text-[13px] font-medium text-white/90 hover:text-white hover:bg-white/5 transition-colors"
                        >
                            <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 20H5a2 2 0 01-2-2V6a2 2 0 012-2h10a2 2 0 012 2v2m2 13a2 2 0 01-2-2V7m2 13a2 2 0 002-2V9a2 2 0 00-2-2h-2m-4-3H9M7 16h6M7 8h6v4H7V8z"/></svg>
                            <span>{move || translate(i18n.locale.get(), "nav.news")}</span>
                        </A>
                        <A
                            href=move || i18n.localize("/products")
                            attr:class="flex items-center gap-3 px-4 py-2.5 text-[13px] font-medium text-white/90 hover:text-white hover:bg-white/5 transition-colors"
                        >
                            <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M20 7l-8-4-8 4m16 0l-8 4m8-4v10l-8 4m0-10L4 7m8 4v10M4 7v10l8 4"/></svg>
                            <span>{move || translate(i18n.locale.get(), "nav.products")}</span>
                        </A>
                        <hr class="border-white/10 mx-2 my-1"/>
                        <A
                            href=move || i18n.localize("/auth?logout=true")
                            attr:class="flex items-center gap-3 px-4 py-2.5 text-[13px] font-medium text-red-400 hover:text-red-300 hover:bg-red-400/10 transition-colors"
                        >
                            <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M17 16l4-4m0 0l-4-4m4 4H7m6 4v1a3 3 0 01-3 3H6a3 3 0 01-3-3V7a3 3 0 013-3h4a3 3 0 013 3v1"/></svg>
                            <span>{move || translate(i18n.locale.get(), "nav.logout")}</span>
                        </A>
                    </div>
                </div>
            </Show>
        </div>
    }
}
