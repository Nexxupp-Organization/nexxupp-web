use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;

use crate::components::ui::skeleton::Skeleton;
use crate::components::{CtaBanner, RevealButton};
use crate::i18n::{I18n, translate};
use nexxupp_api::{ApiClient, PostSummaryResponse};

#[component]
pub fn AboutPage() -> impl IntoView {
    let i18n = I18n::use_ctx();

    view! {
        <section class="relative w-full overflow-hidden">
            <div class="pointer-events-none absolute inset-0 -z-0" aria-hidden="true">
                <div class="absolute -top-24 right-[-8%] h-[28rem] w-[28rem] rounded-full bg-[radial-gradient(circle_at_center,var(--color-orb-mint)_0%,transparent_68%)] opacity-50 blur-2xl"></div>
                <div class="absolute top-[30%] left-[-10%] h-[22rem] w-[22rem] rounded-full bg-[radial-gradient(circle_at_center,var(--color-orb-peach)_0%,transparent_70%)] opacity-40 blur-2xl"></div>
                <div class="absolute bottom-[10%] right-[20%] h-[18rem] w-[18rem] rounded-full bg-[radial-gradient(circle_at_center,var(--color-orb-lavender)_0%,transparent_72%)] opacity-30 blur-3xl"></div>
            </div>

            <div class="w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px] pt-12 sm:pt-16 md:pt-20 relative z-10">
                <header class="mx-auto max-w-3xl text-center pt-4 sm:pt-8 md:pt-12 pb-10 sm:pb-12 md:pb-14">
                    <p class="text-[14px] font-medium tracking-tight text-white mb-4 sm:mb-5">
                        {move || translate(i18n.locale.get(), "company.label")}
                    </p>
                    <h1 class="text-[2rem] sm:text-[2.5rem] md:text-[3rem] lg:text-[4rem] font-semibold leading-[1.1] tracking-[-0.02em] text-hero mb-4 sm:mb-5">
                        {move || translate(i18n.locale.get(), "company.about")}
                    </h1>
                    <p class="mx-auto max-w-2xl text-[17px] font-light leading-relaxed text-white">
                        {move || translate(i18n.locale.get(), "company.mission")}
                    </p>
                </header>
            </div>

            <div class="w-full max-w-none mx-auto px-5 sm:px-6 md:px-8 relative z-10">
                <div class="overflow-hidden rounded-lg border border-hairline bg-surface-card shadow-[0_4px_24px_rgba(0,0,0,0.35)] mb-16 sm:mb-20">
                    <img
                        src="https://res.cloudinary.com/dzulab559/image/upload/w_1200,h_600,c_fill/v1785893363/Dreamy_Abstract_Flowers_rpkq1d.png"
                        alt="Nexxupp"
                        width="1200"
                        height="600"
                        class="block aspect-[2/1] w-full object-cover object-center"
                    />
                </div>
            </div>

            <div class="w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px] flex justify-center pb-16 sm:pb-20 relative z-10">
                <a href="/news/nws-natural-workflow-system-preview" class="inline-flex items-center justify-center h-11 px-6 rounded-full text-sm font-semibold bg-white text-black hover:bg-white/90 transition-colors">
                    Learn more
                </a>
            </div>

            <div class="w-full max-w-[1200px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px] mb-20 sm:mb-24 relative z-10">
                <div class="grid items-center gap-12 pb-8 lg:grid-cols-[1.15fr_1fr] lg:gap-16">
                    <div class="relative order-2 lg:order-1">
                        <div class="overflow-hidden rounded-2xl border border-hairline bg-surface-card shadow-[0_4px_24px_rgba(0,0,0,0.35)]">
                            <img
                                src="https://res.cloudinary.com/dzulab559/image/upload/w_1400,h_1050,c_fill/v1785894756/Vibrant_Floral_Composition_rljlsf.png"
                                alt="A vision of intelligence and memory"
                                width="1400"
                                height="900"
                                loading="lazy"
                                class="block aspect-[4/3] w-full object-cover object-center"
                            />
                        </div>
                        <div
                            class="absolute -bottom-8 -right-3 aspect-square w-36 rotate-3 overflow-hidden rounded-xl border border-hairline bg-surface-card shadow-[0_8px_30px_rgba(0,0,0,0.5)] sm:-right-6 sm:w-48"
                        >
                            <img
                                src="https://res.cloudinary.com/dzulab559/image/upload/w_400,h_400,c_fill/v1785893363/Dreamy_Abstract_Flowers_rpkq1d.png"
                                alt=""
                                width="400"
                                height="400"
                                loading="lazy"
                                class="block h-full w-full object-cover object-center"
                            />
                        </div>
                    </div>

                    <div class="flex flex-col items-start">
                        <h2 class="text-[2rem] sm:text-[2.5rem] lg:text-[3.25rem] font-semibold leading-[1.1] tracking-[-0.02em] text-white">
                            "Our vision"
                        </h2>
                        <p class="mt-6 max-w-xl text-[17px] font-light leading-relaxed text-white">
                            We believe AI&apos;s biggest limitation isn&apos;t intelligence, it&apos;s memory. Today&apos;s models can reason, write, and solve problems better than ever &mdash; but the moment a conversation ends, all of that understanding disappears with it. You&apos;re left starting over, re-explaining context you&apos;ve already given a dozen times before.
                        </p>
                        <RevealButton
                            href="/news/nws-natural-workflow-system-preview".to_string()
                            label_key="products.learn_more"
                            class="mt-8"
                        />
                    </div>
                </div>
            </div>

            <div class="w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px] pb-20 sm:pb-24 relative z-10">
                <p class="mx-auto max-w-3xl text-center text-[19px] font-light leading-relaxed text-white">
                    We&apos;re building autonomous AI systems that power the next generation of workspaces. By combining intelligent agents with long-term memory, we enable AI that remembers, adapts, and collaborates &mdash; helping people and organizations work smarter, faster, and with greater continuity.
                </p>
            </div>

            <CompanyNews />
            <CtaBanner />
        </section>
    }
}

const NEWS_TAG_FILTERS: [&str; 2] = ["engineering", "research"];

fn is_engineering_or_research(post: &PostSummaryResponse) -> bool {
    post.tags.iter().any(|t| {
        let name = t.name.to_lowercase();
        let slug = t.slug.to_lowercase();
        NEWS_TAG_FILTERS.contains(&name.as_str()) || NEWS_TAG_FILTERS.contains(&slug.as_str())
    })
}

#[component]
fn CompanyNewsCard(post: PostSummaryResponse) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let href = post.slug.clone();
    let title = post.title.clone();
    let eyebrow = post
        .tags
        .iter()
        .find(|t| {
            let name = t.name.to_lowercase();
            let slug = t.slug.to_lowercase();
            NEWS_TAG_FILTERS.contains(&name.as_str()) || NEWS_TAG_FILTERS.contains(&slug.as_str())
        })
        .map(|t| t.name.clone())
        .or_else(|| post.tags.first().map(|t| t.name.clone()));
    let cover = post
        .cover_image
        .clone()
        .filter(|s| !s.is_empty())
        .or_else(|| post.og_image.clone().filter(|s| !s.is_empty()));

    view! {
        <A
            href=move || i18n.localize(&format!("/news/{href}"))
            attr:class="group flex h-full min-w-0 flex-col no-underline"
        >
            <div class="mb-4 aspect-[2/1] overflow-hidden rounded-lg bg-canvas-elevated">
                {cover.as_ref().map(|url| view! {
                    <img
                        src=url.clone()
                        alt=title.clone()
                        loading="lazy"
                        decoding="async"
                        referrerpolicy="no-referrer"
                        class="h-full w-full object-cover transition-transform duration-500 group-hover:scale-[1.03]"
                    />
                })}
                {cover.is_none().then(|| view! {
                    <div class="flex h-full w-full items-end p-5">
                        <span class="font-mono text-xs font-medium tracking-wider uppercase text-sage-light">"Nexxupp"</span>
                    </div>
                })}
            </div>
            <div class="flex min-w-0 flex-1 flex-col">
                {eyebrow.clone().map(|name| view! {
                    <span class="mb-2 block font-mono text-[0.75rem] font-semibold tracking-wider uppercase text-brand">{name}</span>
                })}
                <h3 class="text-[1.0625rem] font-semibold leading-snug tracking-tight text-hero sm:text-lg">
                    {title}
                </h3>
            </div>
        </A>
    }
}

#[component]
fn CompanyNews() -> impl IntoView {
    let i18n = I18n::use_ctx();
    let api = expect_context::<ApiClient>();
    let (posts, set_posts) = signal::<Option<Vec<PostSummaryResponse>>>(None);
    let (loading, set_loading) = signal(true);
    let (load_error, set_load_error) = signal(false);
    let (reload_tick, set_reload_tick) = signal(0u32);

    Effect::new(move |_| {
        let _ = reload_tick.get();
        let _ = i18n.locale.get();
        let locale = i18n.locale.get().api_locale().to_string();
        let api = api.clone();
        set_loading.set(true);
        set_load_error.set(false);
        spawn_local(async move {
            match api.news_posts(1, 100, &locale).await {
                Ok(data) => {
                    let filtered: Vec<_> = data
                        .posts
                        .into_iter()
                        .filter(is_engineering_or_research)
                        .take(3)
                        .collect();
                    set_posts.set(Some(filtered));
                    set_load_error.set(false);
                }
                Err(_) => {
                    set_posts.set(None);
                    set_load_error.set(true);
                }
            }
            set_loading.set(false);
        });
    });

    view! {
        <section class="relative z-10 w-full max-w-none mx-auto px-5 sm:px-6 md:px-8 pb-20 sm:pb-24">
            <div class="mb-8 flex items-end justify-between gap-6 sm:mb-10">
                <h2 class="text-[2rem] sm:text-[2.5rem] font-semibold tracking-tight text-white">
                    {move || translate(i18n.locale.get(), "company.news_heading")}
                </h2>
                <A href=move || i18n.localize("/news") attr:class="shrink-0 text-sm font-medium text-white/70 no-underline transition-colors hover:text-white">
                    {move || translate(i18n.locale.get(), "news.more_posts")}
                </A>
            </div>

            {move || {
                if loading.get() {
                    view! {
                        <div class="sm:grid-cols-[repeat(2,_minmax(0,_1fr))] sm:gap-[1.75rem_1.5rem] lg:grid-cols-[repeat(3,_minmax(0,_1fr))] lg:gap-[2rem_1.75rem] grid grid-cols-[minmax(0,_1fr)] gap-7" aria-busy="true">
                            {(0..3).map(|_| view! {
                                <div class="flex h-full min-w-0 flex-col">
                                    <Skeleton class="mb-4 aspect-[2/1] rounded-lg" />
                                    <div class="space-y-2.5">
                                        <Skeleton class="h-2 w-14" />
                                        <Skeleton class="h-4 w-full" />
                                    </div>
                                </div>
                            }).collect_view()}
                        </div>
                    }.into_any()
                } else if load_error.get() {
                    view! {
                        <div class="space-y-8 animate-fade-up">
                            <div class="sm:grid-cols-[repeat(2,_minmax(0,_1fr))] sm:gap-[1.75rem_1.5rem] lg:grid-cols-[repeat(3,_minmax(0,_1fr))] lg:gap-[2rem_1.75rem] grid grid-cols-[minmax(0,_1fr)] gap-7" aria-busy="true">
                                {(0..3).map(|_| view! {
                                    <div class="flex h-full min-w-0 flex-col">
                                        <Skeleton class="mb-4 aspect-[2/1] rounded-lg" />
                                        <div class="space-y-2.5">
                                            <Skeleton class="h-2 w-14" />
                                            <Skeleton class="h-4 w-full" />
                                        </div>
                                    </div>
                                }).collect_view()}
                            </div>
                            <div class="rounded-xl px-6 py-10 text-center text-[15px] text-body">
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
                } else if let Some(list) = posts.get() {
                    if list.is_empty() {
                        view! { <span class="hidden" aria-hidden="true"></span> }.into_any()
                    } else {
                        view! {
                            <div class="sm:grid-cols-[repeat(2,_minmax(0,_1fr))] sm:gap-[1.75rem_1.5rem] lg:grid-cols-[repeat(3,_minmax(0,_1fr))] lg:gap-[2rem_1.75rem] grid grid-cols-[minmax(0,_1fr)] gap-7">
                                {list.into_iter().map(|post| view! { <CompanyNewsCard post=post /> }).collect_view()}
                            </div>
                        }.into_any()
                    }
                } else {
                    view! { <span class="hidden" aria-hidden="true"></span> }.into_any()
                }
            }}
        </section>
    }
}
