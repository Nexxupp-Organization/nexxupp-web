use gloo_timers::future::TimeoutFuture;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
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
        let active = link_or_child_active(&location.pathname.get(), &link_for_class);
        let open = is_open();
        format!(
            "inline-flex w-max items-center justify-center gap-1 rounded-md px-2.5 py-1.5 text-[12px] sm:text-[13px] md:text-[13px] font-normal leading-none tracking-[-0.01em] transition-colors duration-200 outline-none focus-visible:ring-2 focus-visible:ring-white/20 focus-visible:outline-none disabled:pointer-events-none disabled:opacity-50 [font-family:Inter,ui-sans-serif,system-ui,sans-serif] {}",
            if open || active {
                "text-white"
            } else {
                "text-[#f5f5f7]/80 hover:text-white"
            }
        )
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

fn measure_panel_height(content_ref: NodeRef<html::Div>) -> f64 {
    content_ref
        .get()
        .map(|el| el.scroll_height() as f64)
        .unwrap_or(0.0)
        .max(0.0)
}

/// Apple-style full-width falling nav sheet with animated height morph between tabs.
#[component]
pub fn DesktopNavbar(
    links: Vec<NavLink>,
    /// Notifies parent when the falling sheet is open (for full-app backdrop blur).
    #[prop(optional)]
    on_hover_change: Option<Callback<bool>>,
) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let (active_dropdown, set_active_dropdown) = signal::<Option<usize>>(None);
    let (panel_height, set_panel_height) = signal(0.0_f64);
    let (content_gen, set_content_gen) = signal(0u32);
    let (close_token, set_close_token) = signal(0u32);
    let content_ref: NodeRef<html::Div> = NodeRef::new();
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
                set_panel_height.set(0.0);
                notify_open(false);
            }
        });
    };

    let measure_and_set_height = move || {
        let h = measure_panel_height(content_ref);
        if h > 1.0 {
            set_panel_height.set(h);
        }
    };

    let remesure_after_paint = move || {
        spawn_local(async move {
            // Double rAF-ish: layout after content swap, then again after fonts/styles.
            TimeoutFuture::new(0).await;
            measure_and_set_height();
            TimeoutFuture::new(32).await;
            measure_and_set_height();
            TimeoutFuture::new(80).await;
            measure_and_set_height();
        });
    };

    let links_for_enter = links.clone();
    let on_tab_enter = Callback::new(move |idx: usize| {
        cancel_close();
        if links_for_enter[idx].children.is_empty() {
            set_active_dropdown.set(None);
            set_panel_height.set(0.0);
            notify_open(false);
            return;
        }

        let prev = active_dropdown.get_untracked();
        let switching = prev.is_some() && prev != Some(idx);

        set_active_dropdown.set(Some(idx));
        set_content_gen.update(|g| *g = g.wrapping_add(1));
        notify_open(true);

        if switching {
            // Keep previous height until new content measures — then morph.
            remesure_after_paint();
        } else if prev.is_none() {
            // First open: start from 0, then animate to measured height.
            set_panel_height.set(0.0);
            remesure_after_paint();
        } else {
            remesure_after_paint();
        }
    });

    let close_sheet_now = move || {
        cancel_close();
        set_active_dropdown.set(None);
        set_panel_height.set(0.0);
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

    let links_for_view = links.clone();
    let location = use_location();

    Effect::new(move |_| {
        let _ = location.pathname.get();
        close_sheet_now();
    });

    // Remeasure if locale changes while open (translated labels can change height).
    Effect::new(move |_| {
        let _ = i18n.locale.get();
        if active_dropdown.get_untracked().is_some() {
            remesure_after_paint();
        }
    });

    let sheet_open = Signal::derive(move || active_dropdown.get().is_some());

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
                transition: opacity 160ms ease, color 160ms ease;
            }}
            .apple-nav-sheet__link:hover,
            .apple-nav-sheet__link:focus-visible {{
                opacity: 1;
                color: #2997ff;
                outline: none;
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
            on:focusout=handle_menu_focus_out
        >
            <div
                data-slot="navigation-menu-list"
                class="group flex list-none items-center justify-start gap-0.5"
            >
                {links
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
                    style=move || {
                        let h = panel_height.get();
                        if sheet_open.get() && h > 0.0 {
                            format!("height: {h}px;")
                        } else {
                            "height: 0px;".to_string()
                        }
                    }
                >
                    // Content is always laid out for measurement; height clip does the fall/morph.
                    <div
                        node_ref=content_ref
                        class="apple-nav-sheet__content"
                    >
                        // Reactive remount on gen change → replays content + staggered link animations
                        {move || {
                            let swap_id = content_gen.get();
                            let children = active_dropdown
                                .get()
                                .map(|idx| links_for_view[idx].children.clone())
                                .unwrap_or_default();
                            view! {
                                <div
                                    class="apple-nav-sheet__swap"
                                    data-swap=swap_id.to_string()
                                >
                                    <ul class="apple-nav-sheet__list" role="list">
                                        {children
                                            .into_iter()
                                            .map(|sub| {
                                                let sub_href = sub.href;
                                                let sub_key = sub.name_key;
                                                view! {
                                                    <li>
                                                        <A
                                                            href=move || i18n.localize(sub_href)
                                                            attr:class="apple-nav-sheet__link"
                                                            attr:data-slot="navigation-menu-link"
                                                        >
                                                            {move || translate(i18n.locale.get(), sub_key)}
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
    is_active: Signal<bool>,
) -> impl IntoView {
    let i18n = I18n::use_ctx();

    let link_class = move || {
        format!(
            "inline-flex h-9 shrink-0 items-center justify-center rounded-md px-3 text-[14px] font-medium leading-none tracking-[-0.01em] transition-colors duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-white/20 {}",
            if is_active.get() {
                "text-white"
            } else {
                "text-[#a3a3a3] hover:text-white"
            }
        )
    };

    view! {
        <A href=move || i18n.localize(href) attr:class=link_class>
            {move || translate(i18n.locale.get(), name_key)}
        </A>
    }
}

/// Primary filled CTA (e.g. Sign up).
#[component]
pub fn NavPillButton(
    name_key: &'static str,
    href: &'static str,
    is_active: Signal<bool>,
) -> impl IntoView {
    let i18n = I18n::use_ctx();

    let link_class = move || {
        format!(
            "inline-flex h-9 shrink-0 items-center justify-center rounded-full bg-white px-4 text-[13px] font-semibold leading-none tracking-[-0.01em] text-black transition-all duration-150 hover:bg-[#e5e5e5] hover:scale-[1.02] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-white/25 focus-visible:ring-offset-2 focus-visible:ring-offset-black active:scale-[0.99] {}",
            if is_active.get() {
                "ring-2 ring-white/20 ring-offset-1 ring-offset-black"
            } else {
                ""
            }
        )
    };

    view! {
        <A href=move || i18n.localize(href) attr:class=link_class>
            {move || translate(i18n.locale.get(), name_key)}
        </A>
    }
}
