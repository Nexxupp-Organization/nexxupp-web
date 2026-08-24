use std::sync::Arc;

use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;

use crate::components::RevealButton;
use crate::components::ui::skeleton::Skeleton;
use crate::i18n::{I18n, translate};
use crate::soft_load::{await_min_skeleton, loading_started};
use nexxupp_api::{ApiClient, HomePostsResponse, HomeShelfSlot, PostSummaryResponse};

const HOME_SLOTS: usize = 6;
const SHELL: &str = "w-full max-w-none mx-auto px-5 sm:px-6 md:px-8";
const HEADER_Y: &str = "pt-6 sm:pt-8 md:pt-10 pb-8 sm:pb-10";
const STAGE_Y: &str = "pb-16 sm:pb-20 md:pb-24";
const HEADLINE: &str = "font-sans font-semibold text-[2rem] sm:text-[2.5rem] md:text-[2.875rem] lg:text-[3.25rem] leading-[1.1] sm:leading-[1.08] tracking-[-0.025em] text-ink max-w-[18ch] sm:max-w-[20ch] md:max-w-[22ch]";

fn pick_image(cover: &Option<String>, og: &Option<String>) -> Option<String> {
    cover
        .clone()
        .filter(|s| !s.is_empty())
        .or_else(|| og.clone().filter(|s| !s.is_empty()))
}

#[derive(Clone, Copy, PartialEq)]
enum CardSize {
    Feature,
    Stack,
}

#[component]
fn NewsCard(post: Arc<PostSummaryResponse>, size: CardSize) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let slug = post.slug.clone();
    let title = post.title.clone();
    let excerpt = post.excerpt.clone().unwrap_or_default();
    let image = pick_image(&post.cover_image, &post.og_image);
    let read_time = post.read_time_minutes;
    let href = move || i18n.localize(&format!("/news/{slug}"));
    let feature = matches!(size, CardSize::Feature);

    view! {
        <A href=href attr:class="home-news-item flex h-full min-h-0 w-full flex-col no-underline">
            <div class="home-news-media relative min-h-0 w-full flex-1 overflow-hidden rounded-lg bg-[#0a0a0a]">
                {if let Some(url) = image {
                    view! {
                        <img
                            src=url
                            alt=title.clone()
                            loading="lazy"
                            decoding="async"
                            referrerpolicy="no-referrer"
                            class="absolute inset-0 h-full w-full object-cover"
                        />
                    }.into_any()
                } else {
                    view! {
                        <div class="absolute inset-0 bg-[#111]" aria-hidden="true"></div>
                    }.into_any()
                }}
            </div>
            <div class="home-news-copy shrink-0 pt-2.5 sm:pt-3">
                <p class=if feature {
                    "mb-1.5 text-[12px] font-medium tracking-[0.02em] text-muted tabular-nums"
                } else {
                    "mb-1 text-[11px] font-medium tracking-[0.02em] text-muted tabular-nums"
                }>
                    {read_time}
                    " "
                    {move || translate(i18n.locale.get(), "news.min_read")}
                </p>
                <h3 class=if feature {
                    "text-[1.15rem] sm:text-[1.35rem] md:text-[1.5rem] font-semibold leading-[1.2] tracking-[-0.02em] text-ink line-clamp-2"
                } else {
                    "text-[0.88rem] sm:text-[0.95rem] font-semibold leading-snug tracking-[-0.015em] text-ink line-clamp-2"
                }>
                    {title}
                </h3>
                {(feature && !excerpt.is_empty()).then(|| view! {
                    <p class="mt-1.5 text-[13px] sm:text-[14px] leading-relaxed text-body line-clamp-2">
                        {excerpt.clone()}
                    </p>
                })}
            </div>
        </A>
    }
}

/// Plan grid: slot 1 = feature (div1), slots 2–6 = side stack (div2–div6).
#[component]
fn NewsGrid(slots: Vec<HomeShelfSlot>) -> impl IntoView {
    let mut by_slot: [Option<Arc<PostSummaryResponse>>; HOME_SLOTS] = std::array::from_fn(|_| None);
    for s in slots {
        let idx = s.slot.saturating_sub(1) as usize;
        if idx < HOME_SLOTS {
            by_slot[idx] = s.post.map(Arc::new);
        }
    }

    let feature = by_slot[0].clone();
    let stack: Vec<(usize, Arc<PostSummaryResponse>)> = by_slot
        .iter()
        .enumerate()
        .skip(1)
        .filter_map(|(i, p)| p.clone().map(|post| (i, post)))
        .collect();

    let div_classes = ["div2", "div3", "div4", "div5", "div6"];

    view! {
        <div class="grid grid-cols-2 gap-x-3 gap-y-5 md:hidden">
            {feature.clone().map(|p| {
                view! {
                    <div class="col-span-2 min-h-[300px]">
                        <NewsCard post=p size=CardSize::Feature />
                    </div>
                }
            })}
            {stack
                .iter()
                .map(|(_, p)| {
                    view! {
                        <div class="min-h-0">
                            <NewsCard post=p.clone() size=CardSize::Stack />
                        </div>
                    }
                })
                .collect_view()}
        </div>

        <div class="home-news-parent hidden md:grid">
            <div class="div1">
                <div class="div1-sticky">
                    {feature.map(|p| {
                        view! { <NewsCard post=p size=CardSize::Feature /> }
                    })}
                </div>
            </div>
            {(1..HOME_SLOTS)
                .map(|i| {
                    let class = div_classes[i - 1];
                    let post = by_slot[i].clone();
                    view! {
                        <div class=class>
                            {post.map(|p| {
                                view! { <NewsCard post=p size=CardSize::Stack /> }
                            })}
                        </div>
                    }
                })
                .collect_view()}
        </div>
    }
}

#[component]
fn NewsGridSkeleton() -> impl IntoView {
    view! {
        <div class="grid grid-cols-2 gap-3 md:hidden" aria-hidden="true">
            <Skeleton class="col-span-2 min-h-[280px] rounded-xl" />
            <Skeleton class="aspect-square rounded-lg" />
            <Skeleton class="aspect-square rounded-lg" />
        </div>
        <div class="home-news-parent hidden md:grid" aria-hidden="true">
            <div class="div1"><div class="div1-sticky"><Skeleton class="w-full h-full rounded-xl" /></div></div>
            <div class="div2"><Skeleton class="w-full h-full rounded-lg" /></div>
            <div class="div3"><Skeleton class="w-full h-full rounded-lg" /></div>
            <div class="div4"><Skeleton class="w-full h-full rounded-lg" /></div>
            <div class="div5"><Skeleton class="w-full h-full rounded-lg" /></div>
            <div class="div6"><Skeleton class="w-full h-full rounded-lg" /></div>
        </div>
    }
}

#[component]
pub fn HomeNewsSpotlight() -> impl IntoView {
    let i18n = I18n::use_ctx();
    let api = expect_context::<ApiClient>();
    let (feed, set_feed) = signal::<Option<HomePostsResponse>>(None);
    let (loading, set_loading) = signal(true);
    let (load_error, set_load_error) = signal(false);
    let (reload_tick, set_reload_tick) = signal(0u32);

    Effect::new({
        let api = api.clone();
        move |_| {
            let _ = reload_tick.get();
            let api = api.clone();
            let locale = i18n.locale.get().url_segment().to_string();
            set_loading.set(true);
            set_load_error.set(false);
            let started = loading_started();

            spawn_local(async move {
                match api.news_home(&locale).await {
                    Ok(response) => {
                        set_feed.set(Some(response));
                        set_load_error.set(false);
                    }
                    Err(err) => {
                        leptos::logging::error!("failed to load home news: {err:?}");
                        set_feed.set(None);
                        set_load_error.set(true);
                    }
                }
                await_min_skeleton(started).await;
                set_loading.set(false);
            });
        }
    });

    view! {
        <style>
            "
            /*
              Same plan: 5 cols, left feature + 5 right cells.
              Right cards use square media (not stretched tall strips).
              Rows auto-size from the side cards so nothing looks gross.
            */
            .home-news-parent {
                display: grid;
                /* left 3 cols slightly wider, right 2 cols for nice squares */
                grid-template-columns:
                    minmax(0, 1.12fr) minmax(0, 1.12fr) minmax(0, 1.12fr)
                    minmax(0, 1fr) minmax(0, 1fr);
                /* 5 bands for 5 side cards (was 10 half-rows) — same placement idea */
                grid-template-rows: repeat(5, auto);
                gap: 14px 16px;
                height: auto;
                align-items: stretch;
            }

            .home-news-parent > .div1 {
                grid-column: 1 / span 3;
                grid-row: 1 / span 5; /* full left beside all side cards */
                min-height: 0;
                position: relative;
                align-self: stretch;
                /* Fill the cell height so the sticky feature matches the cards column exactly */
                display: grid;
                grid-template-rows: minmax(0, 1fr);
            }
            .div1-sticky {
                position: sticky;
                top: 5rem;
                width: 100%;
                min-height: 0;
                /* Cap at the viewport so it pins; otherwise it matches the cards column bottom */
                max-height: calc(100dvh - 5.5rem);
            }
            .div1-sticky > .home-news-item {
                width: 100%;
                height: 100%;
            }
            .div1-sticky .home-news-media {
                flex: 1 1 auto;
                min-height: 0;
                width: 100%;
            }
            .div1-sticky.home-news-skel {
                width: 100%;
                height: 100%;
            }

            .home-news-parent > .div2 {
                grid-column: 4 / span 2;
                grid-row: 1;
                min-height: 0;
            }
            .home-news-parent > .div3 {
                grid-column: 4 / span 2;
                grid-row: 2;
                min-height: 0;
            }
            .home-news-parent > .div4 {
                grid-column: 4 / span 2;
                grid-row: 3;
                min-height: 0;
            }
            .home-news-parent > .div5 {
                grid-column: 4 / span 2;
                grid-row: 4;
                min-height: 0;
            }
            .home-news-parent > .div6 {
                grid-column: 4 / span 2;
                grid-row: 5;
                min-height: 0;
            }

            /* Small cards: true square image + title under — no tall rectangles */
            .home-news-parent > .div2 > .home-news-item,
            .home-news-parent > .div3 > .home-news-item,
            .home-news-parent > .div4 > .home-news-item,
            .home-news-parent > .div5 > .home-news-item,
            .home-news-parent > .div6 > .home-news-item {
                height: auto;
            }
            .home-news-parent > .div2 .home-news-media,
            .home-news-parent > .div3 .home-news-media,
            .home-news-parent > .div4 .home-news-media,
            .home-news-parent > .div5 .home-news-media,
            .home-news-parent > .div6 .home-news-media {
                flex: 0 0 auto;
                width: 100%;
                aspect-ratio: 1 / 1;
                height: auto;
            }
            .home-news-parent > .div2 .home-news-copy,
            .home-news-parent > .div3 .home-news-copy,
            .home-news-parent > .div4 .home-news-copy,
            .home-news-parent > .div5 .home-news-copy,
            .home-news-parent > .div6 .home-news-copy {
                flex: 0 0 auto;
            }
            /* Soften side titles a bit */
            .home-news-parent > .div2 h3,
            .home-news-parent > .div3 h3,
            .home-news-parent > .div4 h3,
            .home-news-parent > .div5 h3,
            .home-news-parent > .div6 h3 {
                font-size: 0.9rem;
                line-height: 1.3;
            }

            .home-news-media {
                box-shadow: 0 4px 20px rgba(0, 0, 0, 0.28);
            }
            .home-news-item:focus-visible {
                outline: none;
            }
            .home-news-item:focus-visible .home-news-media {
                box-shadow: 0 0 0 2px #000, 0 0 0 4px rgb(255 255 255 / 0.28);
            }

            .home-news-skel {
                background: linear-gradient(110deg, #0a0a0a 0%, #151515 45%, #0a0a0a 80%);
                background-size: 200% 100%;
                animation: home-news-shimmer 1.4s ease-in-out infinite;
            }
            @keyframes home-news-shimmer {
                0% { background-position: 100% 0; }
                100% { background-position: -100% 0; }
            }
            @media (prefers-reduced-motion: reduce) {
                .home-news-skel { animation: none !important; }
            }

            /* Mobile stack cards stay square-ish */
            @media (max-width: 767px) {
                .home-news-item .home-news-media {
                    aspect-ratio: 1 / 1;
                    flex: 0 0 auto;
                    width: 100%;
                }
                .col-span-2 .home-news-media {
                    aspect-ratio: 16 / 11;
                }
            }
            "
        </style>

        <section class="relative w-full overflow-x-clip" aria-labelledby="home-news-heading">
            <div class=format!("relative z-10 {SHELL} {HEADER_Y}")>
                <div class="flex flex-col items-start gap-8 lg:flex-row lg:items-end lg:justify-between lg:gap-x-16">
                    <div class="min-w-0 space-y-4 sm:space-y-5">
                        <h2 id="home-news-heading" class=HEADLINE>
                            {move || translate(i18n.locale.get(), "news.title")}
                        </h2>
                    </div>
                    <RevealButton
                        href="/news".to_string()
                        label_key="home.hero.explore_news"
                        class="lg:mb-1.5"
                    />
                </div>
            </div>

            <div class=format!("relative z-10 {SHELL} {STAGE_Y}")>
                {move || {
                    if loading.get() {
                        view! { <NewsGridSkeleton /> }.into_any()
                    } else if load_error.get() {
                        view! {
                            <div class="space-y-8 animate-fade-up">
                                <NewsGridSkeleton />
                                <div class="rounded-xl px-6 py-16 text-center text-[15px] text-body">
                                    {translate(i18n.locale.get(), "news.error")}
                                    <div class="mt-5">
                                        <button
                                            type="button"
                                            class="inline-flex items-center justify-center min-h-10 px-5 rounded-xl text-sm font-semibold text-canvas bg-brand border border-brand cursor-pointer transition-all"
                                            on:click=move |_| set_reload_tick.update(|n| *n += 1)
                                        >
                                            {move || translate(i18n.locale.get(), "news.action.retry")}
                                        </button>
                                    </div>
                                </div>
                            </div>
                        }.into_any()
                    } else if let Some(response) = feed.get() {
                        let has_any = response.slots.iter().any(|s| s.post.is_some());
                        if !has_any {
                            view! {
                                <div class="rounded-xl px-6 py-16 text-center text-[15px] text-body">
                                    {translate(i18n.locale.get(), "news.empty")}
                                </div>
                            }.into_any()
                        } else {
                            view! {
                                <div>
                                    <NewsGrid slots=response.slots />
                                </div>
                            }.into_any()
                        }
                    } else {
                        view! { <span class="hidden"></span> }.into_any()
                    }
                }}
            </div>
        </section>
    }
}
