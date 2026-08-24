use leptos::ev;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::{use_params, use_query_map};
use leptos_router::params::Params;

use crate::components::RevealButton;
use crate::components::ui::skeleton::Skeleton;
use crate::i18n::{I18n, set_document_title, translate};
use crate::soft_load::{await_min_skeleton, loading_started};
use nexxupp_api::{
    ApiClient, PaginatedPostsResponse, PostResponse, PostSummaryResponse, TagResponse,
};

const NEWS_SHELL: &str = "w-full max-w-none mx-auto px-5 sm:px-6 md:px-8";
const NEWS_HEADER_Y: &str = "pt-16 sm:pt-20 md:pt-24 lg:pt-28 pb-6 sm:pb-8 md:pb-10";
const NEWS_CONTENT_Y: &str = "pb-6 sm:pb-10 md:pb-12 lg:pb-14";
const NEWS_HEADLINE: &str = "w-full max-w-none sm:max-w-[36rem] md:max-w-[38rem] lg:max-w-[36rem] xl:max-w-[38rem] text-[2rem] sm:text-[2.5rem] md:text-[2.875rem] lg:text-[3.25rem] xl:text-[3.5rem] font-semibold leading-[1.1] sm:leading-[1.08] tracking-[-0.025em] text-left text-hero";
const NEWS_PANEL: &str = "sm:p-8 sm:min-h-0 lg:p-10 p-4 rounded-2xl block w-full border border-line bg-canvas-muted overflow-hidden";
const NEWS_POST_BODY: &str = "max-w-5xl mx-auto w-full";

const PER_PAGE: i64 = 12;

#[component]
fn NewsMainHeader() -> impl IntoView {
    let i18n = I18n::use_ctx();

    view! {
        <header class="w-full min-w-0 flex flex-col items-start lg:flex-row lg:items-end lg:justify-between lg:gap-x-12 xl:gap-x-16">
            <div class="space-y-4 sm:space-y-5 max-w-none sm:max-w-[36rem] md:max-w-[38rem]">
                <h1 class=NEWS_HEADLINE>
                    {move || translate(i18n.locale.get(), "news.title")}
                </h1>
            </div>
        </header>
    }
}

fn format_date_pretty(value: &Option<String>) -> String {
    value
        .as_ref()
        .and_then(|s| {
            let parts: Vec<&str> = s.split('T').next()?.split('-').collect();
            if parts.len() != 3 {
                return None;
            }
            let month = match parts[1] {
                "01" => "January",
                "02" => "February",
                "03" => "March",
                "04" => "April",
                "05" => "May",
                "06" => "June",
                "07" => "July",
                "08" => "August",
                "09" => "September",
                "10" => "October",
                "11" => "November",
                "12" => "December",
                _ => return None,
            };
            let day = parts[2].trim_start_matches('0');
            Some(format!("{month} {day}, {year}", year = parts[0]))
        })
        .unwrap_or_default()
}

fn pick_image(cover: &Option<String>, og: &Option<String>) -> Option<String> {
    cover
        .clone()
        .filter(|s| !s.is_empty())
        .or_else(|| og.clone().filter(|s| !s.is_empty()))
}

/// Builds a small sliding window of page numbers around the current page,
/// e.g. current=6 total=20 -> [4, 5, 6, 7, 8].
fn pagination_window(current: i64, total: i64) -> Vec<i64> {
    if total <= 5 {
        return (1..=total).collect();
    }
    let mut start = (current - 2).max(1);
    let mut end = start + 4;
    if end > total {
        end = total;
        start = end - 4;
    }
    (start..=end).collect()
}

#[component]
fn SearchIcon() -> impl IntoView {
    view! {
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <circle cx="11" cy="11" r="7"></circle>
            <line x1="21" y1="21" x2="16.65" y2="16.65"></line>
        </svg>
    }
}

#[component]
fn PostRow(post: PostSummaryResponse) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let href = post.slug.clone();
    let cover = pick_image(&post.cover_image, &post.og_image);
    let title = post.title.clone();
    let eyebrow = post.tags.first().map(|t| t.name.clone());
    let image_url = cover.filter(|s| !s.is_empty());
    let image_alt = title.clone();

    view! {
        <A
            href=move || i18n.localize(&format!("/news/{href}"))
            attr:class="flex flex-col h-full min-w-0 no-underline group"
        >
            <div class="overflow-hidden rounded-lg bg-canvas-elevated mb-4 aspect-[2/1]">
                {image_url.as_ref().map(|url| view! {
                    <img
                        src=url.clone()
                        alt=image_alt.clone()
                        loading="lazy"
                        decoding="async"
                        referrerpolicy="no-referrer"
                        class="h-full w-full object-cover"
                    />
                })}
                {image_url.is_none().then(|| view! {
                    <div class="flex h-full w-full items-end p-5">
                        <span class="font-mono text-xs font-medium tracking-wider uppercase text-sage-light">"Nexxupp"</span>
                    </div>
                })}
            </div>
            <div class="flex flex-col flex-1 min-w-0">
                {eyebrow.clone().map(|name| view! { <span class="block font-mono text-[0.75rem] font-semibold tracking-wider uppercase text-brand mb-2">{name}</span> })}
                <h3 class="sm:text-lg text-[1.0625rem] font-semibold tracking-tight leading-snug text-hero transition-all">{title.clone()}</h3>
            </div>
        </A>
    }
}

#[component]
fn FeaturedStory(post: PostSummaryResponse) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let href = format!("/news/{}", post.slug);
    let cover = pick_image(&post.cover_image, &post.og_image);
    let title = post.title.clone();
    let eyebrow = post
        .tags
        .first()
        .map(|t| t.name.clone())
        .unwrap_or_else(|| "Nexxupp".to_string());
    let image_url = cover.filter(|s| !s.is_empty());

    view! {
        <article class="block no-underline pb-10 mb-2">
            <div class="overflow-hidden rounded-lg bg-canvas-elevated mb-7 aspect-[2/1]">
                {image_url.as_ref().map(|url| view! {
                    <img
                        src=url.clone()
                        alt=title.clone()
                        loading="lazy"
                        decoding="async"
                        referrerpolicy="no-referrer"
                        class="block h-full w-full object-cover object-center"
                    />
                })}
                {image_url.is_none().then(|| view! {
                    <div class="flex h-full w-full items-end p-6">
                        <span class="font-mono text-xs font-medium tracking-wider uppercase text-sage-light">
                            {move || translate(i18n.locale.get(), "news.kicker")}
                        </span>
                    </div>
                })}
            </div>
            <div class="flex items-start justify-between gap-6">
                <div class="min-w-0">
                    <span class="block font-mono text-[0.75rem] font-semibold tracking-wider uppercase text-brand mb-2">{eyebrow}</span>
                    <h2 class="sm:text-[2.35rem] text-[1.85rem] font-semibold tracking-tight leading-tight text-hero">{title.clone()}</h2>
                </div>
                <RevealButton
                    href=href
                    label_key="news.read_article"
                    class="shrink-0 mt-1"
                />
            </div>
        </article>
    }
}

#[component]
fn TabsNav(tags: Vec<TagResponse>, active_tag: Option<String>) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let active = active_tag.unwrap_or_default();
    let active_all = active.clone();

    view! {
        <nav class="flex items-center gap-6" aria-label=move || translate(i18n.locale.get(), "news.categories")>
            <A
                href=move || i18n.localize("/news")
                attr:class=move || if active_all.is_empty() { "shrink-0 pb-[0.15rem] text-base font-medium text-sage-light no-underline border-b border-transparent whitespace-nowrap transition-all text-brand" } else { "shrink-0 pb-[0.15rem] text-base font-medium text-sage-light no-underline border-b border-transparent whitespace-nowrap transition-all" }
            >
                {move || translate(i18n.locale.get(), "news.all")}
            </A>
            {tags.into_iter().map(|t| {
                let is_active = t.slug == active;
                let slug = t.slug.clone();
                let name = t.name.clone();
                view! {
                    <A
                        href=move || i18n.localize(&format!("/news?tag={slug}"))
                        attr:class=move || if is_active { "shrink-0 pb-[0.15rem] text-base font-medium text-sage-light no-underline border-b border-transparent whitespace-nowrap transition-all text-brand" } else { "shrink-0 pb-[0.15rem] text-base font-medium text-sage-light no-underline border-b border-transparent whitespace-nowrap transition-all" }
                    >
                        {name}
                    </A>
                }
            }).collect_view()}
        </nav>
    }
}

#[component]
fn NewsSearch(
    value: ReadSignal<String>,
    active_query: ReadSignal<String>,
    on_input: Callback<ev::Event>,
    on_submit: Callback<ev::SubmitEvent>,
) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let open = RwSignal::new(false);

    Effect::new(move |_| {
        if !active_query.get().is_empty() {
            open.set(true);
        }
    });

    view! {
        <div class=move || {
            "inline-flex items-center gap-2"
        }>
            <button
                type="button"
                class=move || {
                    if open.get() {
                        "inline-flex items-center justify-center w-[2.15rem] h-[2.15rem] shrink-0 text-sage-light bg-transparent border border-line rounded-lg transition-all text-brand border-line/70 bg-brand/10"
                    } else {
                        "inline-flex items-center justify-center w-[2.15rem] h-[2.15rem] shrink-0 text-sage-light bg-transparent border border-line rounded-lg transition-all"
                    }
                }
                on:click=move |_| open.update(|v| *v = !*v)
                aria-label=move || translate(i18n.locale.get(), "news.search")
                aria-expanded=move || open.get()
            >
                <SearchIcon />
            </button>

            <form on:submit=move |e| on_submit.run(e) class=move || {
                if open.get() {
                    "flex items-center w-[180px] opacity-100 overflow-visible border-b border-transparent pb-[0.3rem] transition-all"
                } else {
                    "flex items-center w-0 opacity-0 overflow-hidden border-b border-transparent pb-[0.3rem] pointer-events-none transition-all"
                }
            }>
                <input
                    id=""
                    type="search"
                    prop:value=move || value.get()
                    on:input=move |e| on_input.run(e)
                    placeholder=move || translate(i18n.locale.get(), "news.search_placeholder")
                    class="border-0 bg-transparent text-[13px] text-brand w-full min-w-0"
                    aria-label=move || translate(i18n.locale.get(), "news.search")
                />
            </form>
        </div>
    }
}

#[component]
fn NewsPagination(page: i64, total_pages: i64, on_page: Callback<i64>) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let window = pagination_window(page, total_pages);

    view! {
        {(total_pages > 1).then(|| view! {
            <nav class="flex items-center justify-center gap-[0.4rem] pt-10" aria-label=move || translate(i18n.locale.get(), "news.pagination")>
                <button
                    type="button"
                    disabled=move || page <= 1
                    on:click=move |_| { if page > 1 { on_page.run(page - 1); } }
                    class="inline-flex items-center justify-center w-[1.85rem] h-[1.85rem] text-sage-light transition-all"
                    aria-label=move || translate(i18n.locale.get(), "news.prev")
                >
                    "←"
                </button>
                {window.into_iter().map(|p| {
                    let is_active = p == page;
                    view! {
                        <button
                            type="button"
                            on:click=move |_| on_page.run(p)
                            class=if is_active { "inline-flex items-center justify-center min-w-[1.85rem] h-[1.85rem] font-mono text-xs text-sage-light rounded-full transition-all text-canvas-elevated bg-brand" } else { "inline-flex items-center justify-center min-w-[1.85rem] h-[1.85rem] font-mono text-xs text-sage-light rounded-full transition-all" }
                        >
                            {p}
                        </button>
                    }
                }).collect_view()}
                <button
                    type="button"
                    disabled=move || page >= total_pages
                    on:click=move |_| { if page < total_pages { on_page.run(page + 1); } }
                    class="inline-flex items-center justify-center w-[1.85rem] h-[1.85rem] text-sage-light transition-all"
                    aria-label=move || translate(i18n.locale.get(), "news.next")
                >
                    "→"
                </button>
            </nav>
        })}
    }
}

#[component]
fn NewsSkeletonFeed() -> impl IntoView {
    view! {
        <div class="sm:grid-cols-[repeat(2,_minmax(0,_1fr))] sm:gap-[1.75rem 1.5rem] lg:grid-cols-[repeat(3,_minmax(0,_1fr))] lg:gap-[2rem 1.75rem] grid grid-cols-[minmax(0,_1fr)] gap-7 pt-1" aria-busy="true" aria-live="polite">
            {(0..6).map(|_| view! {
                <div class="flex flex-col h-full min-w-0 no-underline">
                    <Skeleton class="mb-4 aspect-[4/3] rounded-2xl" />
                    <div class="space-y-2.5">
                        <Skeleton class="h-2 w-14" />
                        <Skeleton class="h-4 w-full" />
                        <Skeleton class="h-3 w-full" />
                        <Skeleton class="h-3 w-4/5" />
                    </div>
                </div>
            }).collect_view()}
        </div>
    }
}

#[component]
fn NewsStatePanel(
    title_key: &'static str,
    body_key: &'static str,
    #[prop(optional)] on_retry: Option<Callback<()>>,
) -> impl IntoView {
    let i18n = I18n::use_ctx();

    view! {
        <div class="flex items-center justify-center py-[5rem] px-0 animate-fade-up">
            <div class="max-w-[360px] text-center px-7 py-9">
                <div class="w-14 h-14 mx-auto mb-5 rounded-full bg-[#171717] flex items-center justify-center border border-[#262626]" aria-hidden="true">
                    <svg width="26" height="26" viewBox="0 0 24 24" fill="none" stroke="#f2f2f2" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
                        <circle cx="12" cy="12" r="10"/>
                        <line x1="12" y1="8" x2="12" y2="13"/>
                        <line x1="12" y1="16" x2="12.01" y2="16"/>
                    </svg>
                </div>
                <h2 class="text-[17px] font-semibold text-[#f2f2f2] m-0 mb-2">{move || translate(i18n.locale.get(), title_key)}</h2>
                <p class="text-[14px] leading-relaxed text-[#8a8a8a] m-0 mb-6">{move || translate(i18n.locale.get(), body_key)}</p>
                {on_retry.map(|retry| view! {
                    <button type="button" class="inline-flex items-center gap-2 rounded-lg bg-[#f2f2f2] text-black px-5 py-[10px] text-[14px] font-medium cursor-pointer transition-[background,transform] duration-150 hover:bg-[#d4d4d4] active:scale-[0.97]" on:click=move |_| retry.run(())>
                        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                            <polyline points="1 4 1 10 7 10"/>
                            <path d="M3.51 15a9 9 0 1 0 2.13-9.36L1 10"/>
                        </svg>
                        {move || translate(i18n.locale.get(), "news.action.retry")}
                    </button>
                })}
            </div>
        </div>
    }
}

#[component]
pub fn NewsPage() -> impl IntoView {
    let i18n = I18n::use_ctx();
    let api = expect_context::<ApiClient>();
    let query = use_query_map();

    let (page, set_page) = signal(1i64);
    let (search_input, set_search_input) = signal(String::new());
    let (search_query, set_search_query) = signal(String::new());

    let selected_tag = move || query.get().get("tag").unwrap_or_default();

    let (posts, set_posts) = signal::<Option<PaginatedPostsResponse>>(None);
    let (posts_loading, set_posts_loading) = signal(true);
    let (posts_error, set_posts_error) = signal(false);
    let (posts_reload, set_posts_reload) = signal(0u32);

    let (tags, set_tags) = signal::<Option<Vec<TagResponse>>>(None);
    let (tags_loading, set_tags_loading) = signal(true);

    Effect::new({
        let api = api.clone();
        move |_| {
            let api = api.clone();
            set_tags_loading.set(true);
            let started = loading_started();
            spawn_local(async move {
                match api.news_tags().await {
                    Ok(data) => set_tags.set(Some(data)),
                    Err(_) => set_tags.set(None),
                }
                await_min_skeleton(started).await;
                set_tags_loading.set(false);
            });
        }
    });

    Effect::new(move |_| {
        let _ = selected_tag();
        let _ = search_query.get();
        let _ = i18n.locale.get();
        set_page.set(1);
    });

    let retry_posts = Callback::new(move |_: ()| set_posts_reload.update(|n| *n += 1));

    Effect::new({
        let api = api.clone();
        move |_| {
            let _ = posts_reload.get();
            let current_page = page.get();
            let tag = selected_tag();
            let q = search_query.get();
            let locale = i18n.locale.get().api_locale().to_string();
            let api = api.clone();
            set_posts_loading.set(true);
            set_posts_error.set(false);
            let started = loading_started();
            spawn_local(async move {
                let result = if !q.trim().is_empty() {
                    api.news_search(q.trim(), current_page, PER_PAGE, &locale)
                        .await
                } else if !tag.is_empty() {
                    api.news_posts_by_tag(&tag, current_page, PER_PAGE, &locale)
                        .await
                } else {
                    api.news_posts(current_page, PER_PAGE, &locale).await
                };

                match result {
                    Ok(data) => set_posts.set(Some(data)),
                    Err(_) => {
                        set_posts.set(None);
                        set_posts_error.set(true);
                    }
                }
                await_min_skeleton(started).await;
                set_posts_loading.set(false);
            });
        }
    });

    let on_search_input = Callback::new(move |ev: ev::Event| {
        set_search_input.set(event_target_value(&ev));
    });

    let on_search_submit = Callback::new(move |ev: ev::SubmitEvent| {
        ev.prevent_default();
        set_search_query.set(search_input.get_untracked());
    });

    let active_tag_name = move || {
        let slug = selected_tag();
        if slug.is_empty() {
            return None;
        }
        tags.get()
            .and_then(|list| list.iter().find(|t| t.slug == slug).map(|t| t.name.clone()))
    };

    let show_featured = move || {
        page.get() == 1 && search_query.get().trim().is_empty() && selected_tag().is_empty()
    };

    Effect::new(move |_| {
        let page_title = translate(i18n.locale.get(), "news.title");
        set_document_title(&format!("{page_title} | Nexxupp"));
    });

    view! {
            <section class="w-full overflow-x-hidden">
    <div class=format!("{NEWS_SHELL} {NEWS_HEADER_Y} animate-fade-up")>
                    <NewsMainHeader />
                </div>

                <div class=format!("{NEWS_SHELL} {NEWS_CONTENT_Y} space-y-6 sm:space-y-8")>
                    <div class="space-y-5">
                        <div class="flex items-center justify-between gap-[1rem 1.5rem]">
                            {move || if tags_loading.get() {
                                view! {
                                    <div class="flex gap-4">
                                        {(0..4).map(|_| view! { <Skeleton class="h-4 w-14" /> }).collect_view()}
                                    </div>
                                }.into_any()
                            } else if let Some(tag_list) = tags.get() {
                                let active = selected_tag();
                                let active_opt = if active.is_empty() { None } else { Some(active) };
                                view! { <TabsNav tags=tag_list active_tag=active_opt /> }.into_any()
                            } else {
                                view! { <span class="hidden" aria-hidden="true"></span> }.into_any()
                            }}

                            <div class="flex items-center gap-3 ml-[auto]">
                                <NewsSearch
                                    value=search_input
                                    active_query=search_query
                                    on_input=on_search_input
                                    on_submit=on_search_submit
                                />
                            </div>
                        </div>
                        {move || {
                            let tag_name = active_tag_name();
                            let q = search_query.get();
                            if !q.is_empty() || tag_name.is_some() {
                                Some(view! {
                                    <div class="flex items-center gap-[0.6rem] text-[13px] text-sage">
                                        <span>
                                            {move || if !q.is_empty() {
                                                format!("{} \"{}\"", translate(i18n.locale.get(), "news.search_results"), q)
                                            } else {
                                                format!(
                                                    "{} {}",
                                                    translate(i18n.locale.get(), "news.filtered_by"),
                                                    tag_name.clone().unwrap_or_default()
                                                )
                                            }}
                                        </span>
                                        <A href=move || i18n.localize("/news")>
                                            {move || translate(i18n.locale.get(), "news.clear_filter")}
                                        </A>
                                    </div>
                                })
                            } else {
                                None
                            }
                        }}
                    </div>

                    <main class="min-w-0">
                        {move || if posts_loading.get() {
                            view! { <NewsSkeletonFeed /> }.into_any()
                        } else if posts_error.get() {
                            view! {
                                <div class="space-y-10 animate-fade-up">
                                    <NewsSkeletonFeed />
                                    <NewsStatePanel
                                        title_key="news.error"
                                        body_key="news.error_hint"
                                        on_retry=retry_posts
                                    />
                                </div>
                            }.into_any()
                        } else if let Some(PaginatedPostsResponse { posts, total_pages, page, .. }) = posts.get() {
                            if posts.is_empty() {
                                view! {
                                    <NewsStatePanel
                                        title_key="news.no_results"
                                        body_key="news.empty_hint"
                                    />
                                }.into_any()
                            } else {
                                let use_featured = show_featured();
                                let featured = if use_featured { posts.first().cloned() } else { None };
                                let list_posts: Vec<_> = if use_featured {
                                    posts.into_iter().skip(1).collect()
                                } else {
                                    posts
                                };
                                view! {
                                    <div class="animate-fade-up">
                                        {featured.map(|post| view! { <FeaturedStory post=post /> })}
                                        <div class="sm:grid-cols-[repeat(2,_minmax(0,_1fr))] sm:gap-[1.75rem 1.5rem] lg:grid-cols-[repeat(3,_minmax(0,_1fr))] lg:gap-[2rem 1.75rem] grid grid-cols-[minmax(0,_1fr)] gap-7 pt-1">
                                            {list_posts.into_iter().map(|post| view! {
                                                <PostRow post=post />
                                            }).collect_view()}
                                        </div>
                                        <NewsPagination
                                            page=page
                                            total_pages=total_pages
                                            on_page=Callback::new(move |p| set_page.set(p))
                                        />
                                    </div>
                                }.into_any()
                            }
                        } else {
                            view! { <span class="hidden" aria-hidden="true"></span> }.into_any()
                        }}
                    </main>
                </div>
            </section>
        }
}

#[derive(Params, PartialEq, Clone)]
struct NewsPostParams {
    slug: Option<String>,
}

#[component]
pub fn NewsPostPage() -> impl IntoView {
    let i18n = I18n::use_ctx();
    let api = expect_context::<ApiClient>();
    let params = use_params::<NewsPostParams>();

    let slug = move || {
        params
            .get()
            .ok()
            .and_then(|p| p.slug.clone())
            .filter(|s| !s.is_empty())
            .unwrap_or_default()
    };

    let (post, set_post) = signal::<Option<PostResponse>>(None);
    let (post_loading, set_post_loading) = signal(true);
    let (post_error, set_post_error) = signal(false);
    let (post_reload, set_post_reload) = signal(0u32);

    let retry_post = Callback::new(move |_: ()| set_post_reload.update(|n| *n += 1));

    let (suggestions, set_suggestions) = signal::<Option<Vec<PostSummaryResponse>>>(None);

    Effect::new({
        let api = api.clone();
        move |_| {
            let _ = slug();
            let locale = i18n.locale.get().api_locale().to_string();
            let api = api.clone();
            spawn_local(async move {
                if let Ok(data) = api.news_posts(1, 20, &locale).await {
                    let mut posts = data.posts;
                    let mut i = posts.len();
                    while i > 1 {
                        i -= 1;
                        let j = (js_sys::Math::random() * (i as f64 + 1.0)).floor() as usize;
                        posts.swap(i, j);
                    }
                    let picked: Vec<_> = posts.into_iter().take(3).collect();
                    set_suggestions.set(Some(picked));
                }
            });
        }
    });

    Effect::new(move |_| {
        let _ = post_reload.get();
        let s = slug();
        let locale = i18n.locale.get().api_locale().to_string();
        let api = api.clone();
        set_post_loading.set(true);
        set_post_error.set(false);
        set_post.set(None);

        if s.is_empty() {
            set_post_error.set(true);
            set_post_loading.set(false);
            return;
        }

        let started = loading_started();
        spawn_local(async move {
            match api.news_post(&s, &locale).await {
                Ok(data) => set_post.set(Some(data)),
                Err(_) => set_post_error.set(true),
            }
            await_min_skeleton(started).await;
            set_post_loading.set(false);
        });
    });

    Effect::new(move |_| {
        if let Some(p) = post.get() {
            let title = p
                .seo_title
                .clone()
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| p.title.clone());
            set_document_title(&format!("{title} | Nexxupp"));
        } else if post_error.get() {
            let err = translate(i18n.locale.get(), "news.post_error");
            set_document_title(&format!("{err} | Nexxupp"));
        }
    });

    view! {
            <section class="w-full overflow-x-hidden">
    {move || if post_loading.get() {
                    view! {
                        <>
                            <div class=format!("{NEWS_SHELL} {NEWS_HEADER_Y} animate-fade-up")>
                                <div class="space-y-4 max-w-3xl">
                                    <Skeleton class="h-4 w-24" />
                                    <Skeleton class="h-10 w-3/4" />
                                </div>
                            </div>
                            <div class=format!("{NEWS_SHELL} {NEWS_CONTENT_Y} animate-fade-up")>
                                <div class=NEWS_PANEL>
                                    <div class=format!("{NEWS_POST_BODY} space-y-3")>
                                        <Skeleton class="h-3 w-full" />
                                        <Skeleton class="h-3 w-full" />
                                        <Skeleton class="h-3 w-5/6" />
                                    </div>
                                </div>
                            </div>
                        </>
                    }.into_any()
                } else if post_error.get() {
                    view! {
                        <>
                            <div class=format!("{NEWS_SHELL} {NEWS_HEADER_Y} animate-fade-up")>
                                <A href=move || i18n.localize("/news") attr:class="inline-flex items-center gap-[0.4rem] text-[13px] font-medium text-sage-light no-underline transition-all">
                                    "← "
                                    {move || translate(i18n.locale.get(), "news.back")}
                                </A>
                            </div>
                            <div class=format!("{NEWS_SHELL} {NEWS_CONTENT_Y} animate-fade-up")>
                                <div class=NEWS_PANEL>
                                    <div class=format!("{NEWS_POST_BODY} space-y-3")>
                                        <Skeleton class="h-3 w-full" />
                                        <Skeleton class="h-3 w-full" />
                                        <Skeleton class="h-3 w-5/6" />
                                    </div>
                                    <NewsStatePanel
                                        title_key="news.post_error"
                                        body_key="news.post_error_hint"
                                        on_retry=retry_post
                                    />
                                </div>
                            </div>
                        </>
                    }.into_any()
                } else if let Some(p) = post.get() {
                    let published = format_date_pretty(&p.published_at);
                    let title = p.title.clone();
                    view! {
                        <div class=format!("{NEWS_SHELL} {NEWS_HEADER_Y} {NEWS_CONTENT_Y} content-reveal")>
                            <NewsPostDetail post=p published=published title=title />
                            {move || suggestions.get().filter(|s| !s.is_empty()).map(|posts| view! {
                                <section class="mt-16 sm:mt-20">
                                    <h2 class="text-[1.5rem] font-semibold tracking-tight text-hero mb-6">More from Nexxupp</h2>
                                    <div class="sm:grid-cols-[repeat(2,_minmax(0,_1fr))] sm:gap-[1.75rem 1.5rem] lg:grid-cols-[repeat(3,_minmax(0,_1fr))] lg:gap-[2rem 1.75rem] grid grid-cols-[minmax(0,_1fr)] gap-7">
                                        {posts.into_iter().map(|post| view! { <PostRow post=post /> }).collect_view()}
                                    </div>
                                </section>
                            })}
                        </div>
                    }.into_any()
                } else {
                    view! { <span class="hidden" aria-hidden="true"></span> }.into_any()
                }}
            </section>
        }
}

#[component]
fn NewsPostHero(title: String, cover: Option<String>, og: Option<String>) -> impl IntoView {
    let image_url = pick_image(&cover, &og);

    view! {
        {match image_url {
            Some(url) => view! {
                <div class="w-full mb-8">
                    <div class="overflow-hidden rounded-lg w-full aspect-[2/1]">
                        <img
                            src=url
                            alt=title.clone()
                            loading="eager"
                            decoding="async"
                            referrerpolicy="no-referrer"
                            class="h-full w-full object-cover"
                        />
                    </div>
                </div>
            }.into_any(),
            None => view! {
                <div class="w-full mb-8">
                    <div class="overflow-hidden rounded-2xl w-full flex h-full items-end p-6"></div>
                </div>
            }.into_any(),
        }}
    }
}

#[component]
fn NewsPostDetail(post: PostResponse, published: String, title: String) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let content = post.content.clone();
    let excerpt = post.excerpt.clone().unwrap_or_default();
    let eyebrow = post.tags.first().map(|t| t.name.clone());
    let cover = post.cover_image.clone();
    let og = post.og_image.clone();

    view! {
        <article class="w-full">
            <div class="max-w-[42rem] mx-auto">
                <div class="mb-10 sm:mb-12 space-y-6">
                    <div class="flex items-center justify-center gap-2 font-mono text-[0.75rem] font-semibold tracking-wider uppercase">
                        <time class="text-hero">{published.clone()}</time>
                        {eyebrow.clone().map(|name| view! {
                            <span class="text-hero">{name}</span>
                        })}
                    </div>
                    <h1 class="sm:text-[2.875rem] sm:leading-tight lg:text-[3.125rem] lg:tracking-tight text-[2.375rem] font-semibold leading-tight tracking-tight text-hero text-center">{title.clone()}</h1>
                    {(!excerpt.is_empty()).then(|| view! {
                        <p class="text-[1.0625rem] font-light leading-relaxed text-hero text-center">{excerpt}</p>
                    })}
                </div>
            </div>

            <div class="max-w-4xl mx-auto mb-10 sm:mb-12">
                <NewsPostHero title=title cover=cover og=og />
            </div>

            <div class="max-w-[42rem] mx-auto space-y-6">
                {(post.locale_fallback).then(|| view! {
                    <p class="text-sm text-hero px-4 py-2 rounded-xl border border-line/80 bg-canvas/60">
                        {move || translate(i18n.locale.get(), "news.fallback")}
                    </p>
                })}
            <hr class="h-px bg-line border-0" />

            <div inner_html=content class="prose-custom space-y-4 text-hero"></div>
            </div>
        </article>
    }
}
