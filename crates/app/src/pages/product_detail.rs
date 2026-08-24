use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::use_params;
use leptos_router::params::Params;

use crate::app_urls::calendar_app_url;
use crate::components::RevealButton;
use crate::components::ui::skeleton::Skeleton;
use crate::i18n::{I18n, translate};
use crate::soft_load::{await_min_skeleton, loading_started};
use nexxupp_api::{ApiClient, ProductMediaKind, PublicProductDetail};

const DETAIL_SHELL: &str = "w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px]";

#[derive(Params, PartialEq, Clone)]
struct ProductParams {
    slug: Option<String>,
}

fn resolve_product_app_url(product: &PublicProductDetail) -> Option<String> {
    if let Some(url) = product.app_url.as_ref().filter(|u| !u.is_empty()) {
        return Some(url.clone());
    }
    if product.slug == "calendar" {
        return Some(calendar_app_url());
    }
    None
}

fn embed_video_url(url: &str, provider: &str) -> Option<String> {
    match provider {
        "youtube" => {
            if url.contains("youtu.be/") {
                url.split("youtu.be/")
                    .nth(1)
                    .map(|id| format!("https://www.youtube.com/embed/{id}"))
            } else if url.contains("watch?v=") {
                url.split("watch?v=")
                    .nth(1)
                    .and_then(|rest| rest.split('&').next())
                    .map(|id| format!("https://www.youtube.com/embed/{id}"))
            } else {
                Some(url.to_string())
            }
        }
        "vimeo" => {
            if url.contains("vimeo.com/") {
                url.split("vimeo.com/")
                    .nth(1)
                    .and_then(|id| id.split('/').next())
                    .map(|id| format!("https://player.vimeo.com/video/{id}"))
            } else {
                Some(url.to_string())
            }
        }
        _ => None,
    }
}

#[component]
fn ProductDetailBody(product: PublicProductDetail) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let images: Vec<_> = product
        .media
        .iter()
        .filter(|m| m.kind == ProductMediaKind::Image)
        .collect();
    let videos: Vec<_> = product
        .media
        .iter()
        .filter(|m| m.kind == ProductMediaKind::Video)
        .collect();

    view! {
        <div class="relative">

            {/* ── Atmospheric Orbs ────────────────── */}
            <div class="pointer-events-none absolute inset-0 -z-0 overflow-hidden" aria-hidden="true">
                <div class="absolute -top-24 right-[-8%] h-[28rem] w-[28rem] rounded-full bg-[radial-gradient(circle_at_center,var(--color-orb-mint)_0%,transparent_68%)] opacity-40 blur-2xl"></div>
                <div class="absolute top-[20%] left-[-10%] h-[22rem] w-[22rem] rounded-full bg-[radial-gradient(circle_at_center,var(--color-orb-peach)_0%,transparent_70%)] opacity-30 blur-2xl"></div>
                <div class="absolute bottom-[30%] right-[20%] h-[18rem] w-[18rem] rounded-full bg-[radial-gradient(circle_at_center,var(--color-orb-lavender)_0%,transparent_72%)] opacity-30 blur-3xl"></div>
            </div>

            {/* ── Hero ─────────────────────────────── */}
            <div class="pb-16 sm:pb-20 md:pb-24">
                {if let Some(url) = product.hero_image.clone() {
                    view! {
                        <div class="relative overflow-hidden rounded-lg border border-hairline bg-surface-card shadow-[0_4px_24px_rgba(0,0,0,0.35)]">
                            <img
                                src=url
                                alt=product.name.clone()
                                class="w-full aspect-[21/9] object-cover"
                            />
                            <div class="absolute inset-0 bg-gradient-to-t from-black/70 via-black/20 to-transparent"></div>
                            <div class="absolute inset-0 flex flex-col items-center justify-center p-6 sm:p-12 text-center">
                                <div class="flex flex-wrap items-center justify-center gap-2 mb-4">
                                    {product.tag.clone().map(|tag| view! {
                                        <span class="text-xs font-semibold uppercase tracking-[0.1em] text-white/70">{tag}</span>
                                    })}
                                    {product.is_live.then(|| view! {
                                        <span class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full border border-white/20 bg-white/10 text-white/80 text-[0.625rem] font-semibold uppercase tracking-wider">
                                            <span class="w-1.5 h-1.5 rounded-full bg-white"></span>
                                            {move || translate(i18n.locale.get(), "products.status.live")}
                                        </span>
                                    })}
                                </div>
                                <h1 class="font-sans font-semibold text-[2rem] sm:text-[2.5rem] md:text-[2.875rem] lg:text-[3.25rem] leading-[1.1] tracking-[-0.025em] text-ink max-w-[18ch] sm:max-w-[20ch]">
                                    {product.name.clone()}
                                </h1>
                                {product.tagline.clone().map(|tagline| view! {
                                    <p class="mt-3 text-base sm:text-lg text-body max-w-2xl">{tagline}</p>
                                })}
                            </div>
                        </div>
                    }.into_any()
                } else {
                    view! {
                        <div class="text-center max-w-3xl mx-auto space-y-5">
                            <div class="flex flex-wrap items-center justify-center gap-2">
                                {product.tag.clone().map(|tag| view! {
                                    <span class="text-xs font-semibold uppercase tracking-[0.1em] text-muted">{tag}</span>
                                })}
                                {product.is_live.then(|| view! {
                                    <span class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full border border-white/20 bg-white/5 text-white/70 text-[0.625rem] font-semibold uppercase tracking-wider">
                                        <span class="w-1.5 h-1.5 rounded-full bg-white"></span>
                                        {move || translate(i18n.locale.get(), "products.status.live")}
                                    </span>
                                })}
                            </div>
                            <h1 class="font-sans font-semibold text-[2rem] sm:text-[2.5rem] md:text-[2.875rem] lg:text-[3.25rem] leading-[1.1] tracking-[-0.025em] text-ink">
                                {product.name.clone()}
                            </h1>
                            {product.tagline.clone().map(|tagline| view! {
                                <p class="text-lg text-body leading-relaxed max-w-[60ch] mx-auto">{tagline}</p>
                            })}
                        </div>
                    }.into_any()
                }}
            </div>

            {/* ── Description ──────────────────────────── */}
            {product.description.clone().map(|desc| view! {
                <div class="pb-16 sm:pb-20 md:pb-24 text-center">
                    <p class="text-base sm:text-lg text-body leading-relaxed max-w-[50ch] mx-auto">{desc}</p>
                </div>
            })}

            {/* ── Features Grid ────────────────────────── */}
            {(!product.features.is_empty()).then(|| view! {
                <div class="pb-16 sm:pb-20 md:pb-24 space-y-8">
                    <div class="text-center space-y-3">
                        <h2 class="font-sans font-semibold text-[1.25rem] sm:text-[1.5rem] leading-[1.2] tracking-[-0.02em] text-ink">
                            {move || translate(i18n.locale.get(), "products.detail.features")}
                        </h2>
                        <p class="text-sm text-muted">
                            {move || translate(i18n.locale.get(), "products.detail.features_desc")}
                        </p>
                    </div>
                    <div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
                        {product.features.iter().map(|feature| view! {
                            <div class="group rounded-xl border border-hairline bg-surface-card p-5 transition-all hover:border-line hover:shadow-[0_4px_20px_rgba(0,0,0,0.3)]">
                                <div class="flex items-start gap-3">
                                    <div class="mt-0.5 w-5 h-5 rounded-full bg-white/10 shrink-0 flex items-center justify-center">
                                        <svg width="10" height="10" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" class="text-white">
                                            <polyline points="20 6 9 17 4 12"></polyline>
                                        </svg>
                                    </div>
                                    <span class="text-sm sm:text-base text-body leading-relaxed group-hover:text-ink transition-colors">{feature.clone()}</span>
                                </div>
                            </div>
                        }).collect_view()}
                    </div>
                </div>
            })}

            {/* ── Long Description (rich HTML) ─────────── */}
            {product.long_description.clone().map(|body| view! {
                <div class="pb-16 sm:pb-20 md:pb-24">
                    <div inner_html=body class="max-w-3xl mx-auto space-y-6 text-body leading-relaxed
                        [&_h2]:font-sans [&_h2]:font-semibold [&_h2]:text-[1.25rem] [&_h2]:sm:text-[1.5rem] [&_h2]:leading-[1.2] [&_h2]:tracking-[-0.02em] [&_h2]:text-ink [&_h2]:mt-12 [&_h2]:mb-4
                        [&_h3]:font-sans [&_h3]:font-semibold [&_h3]:text-[1.125rem] [&_h3]:leading-[1.2] [&_h3]:text-ink [&_h3]:mt-10 [&_h3]:mb-3
                        [&_p]:text-base [&_p]:sm:text-lg [&_p]:leading-relaxed [&_p]:mb-5
                        [&_ul]:list-disc [&_ul]:pl-6 [&_ul]:space-y-2 [&_ul]:mb-6
                        [&_img]:w-full [&_img]:rounded-lg [&_img]:my-10 [&_img]:border [&_img]:border-hairline [&_img]:shadow-[0_4px_24px_rgba(0,0,0,0.35)]
                        [&_blockquote]:border-l-2 [&_blockquote]:border-white/20 [&_blockquote]:pl-6 [&_blockquote]:py-2 [&_blockquote]:my-8 [&_blockquote]:text-base [&_blockquote]:sm:text-lg [&_blockquote]:italic [&_blockquote]:text-muted
                        [&_strong]:font-semibold [&_strong]:text-ink
                        [&_a]:text-ink [&_a]:underline [&_a]:underline-offset-2 [&_a]:decoration-white/30 [&_a]:hover:decoration-white
                        [&_hr]:border-hairline [&_hr]:my-12"></div>
                </div>
            })}

            {/* ── Image Gallery ────────────────────────── */}
            {(!images.is_empty()).then(|| view! {
                <div class="pb-16 sm:pb-20 md:pb-24 space-y-8">
                    <div class="text-center space-y-3">
                        <h2 class="font-sans font-semibold text-[1.25rem] sm:text-[1.5rem] leading-[1.2] tracking-[-0.02em] text-ink">
                            {move || translate(i18n.locale.get(), "products.detail.gallery")}
                        </h2>
                        <p class="text-sm text-muted">
                            {move || translate(i18n.locale.get(), "products.detail.gallery_desc")}
                        </p>
                    </div>
                    <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                        {images.into_iter().map(|item| view! {
                            <figure class="group rounded-lg overflow-hidden border border-hairline bg-surface-card shadow-[0_4px_16px_rgba(0,0,0,0.3)] transition-all hover:shadow-[0_8px_28px_rgba(0,0,0,0.45)]">
                                <img
                                    src=item.url.clone()
                                    alt=item.alt_text.clone().unwrap_or_else(|| product.name.clone())
                                    class="w-full aspect-[4/3] object-cover transition-transform duration-500 group-hover:scale-105"
                                />
                                {item.caption.clone().map(|caption| view! {
                                    <figcaption class="px-5 py-4 text-sm text-muted border-t border-hairline">{caption}</figcaption>
                                })}
                            </figure>
                        }).collect_view()}
                    </div>
                </div>
            })}

            {/* ── Videos ──────────────────────────────── */}
            {(!videos.is_empty()).then(|| view! {
                <div class="pb-16 sm:pb-20 md:pb-24 space-y-8">
                    <div class="text-center space-y-3">
                        <h2 class="font-sans font-semibold text-[1.25rem] sm:text-[1.5rem] leading-[1.2] tracking-[-0.02em] text-ink">
                            {move || translate(i18n.locale.get(), "products.detail.video")}
                        </h2>
                        <p class="text-sm text-muted">
                            {move || translate(i18n.locale.get(), "products.detail.video_desc")}
                        </p>
                    </div>
                    <div class="grid gap-6">
                        {videos.into_iter().map(|item| {
                            let embed = embed_video_url(&item.url, &item.provider);
                            view! {
                                <figure class="space-y-3">
                                    {if let Some(src) = embed {
                                        view! {
                                            <div class="relative w-full aspect-video rounded-[1.25rem] overflow-hidden border border-hairline bg-surface-card shadow-[0_4px_24px_rgba(0,0,0,0.35)]">
                                                <iframe
                                                    src=src
                                                    class="absolute inset-0 w-full h-full"
                                                    title=item.alt_text.clone().unwrap_or_else(|| product.name.clone())
                                                    allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture"
                                                    allowfullscreen=true
                                                ></iframe>
                                            </div>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <video
                                                src=item.url.clone()
                                                controls=true
                                                class="w-full rounded-[1.25rem] border border-hairline shadow-[0_4px_24px_rgba(0,0,0,0.35)]"
                                            ></video>
                                        }.into_any()
                                    }}
                                    {item.caption.clone().map(|caption| view! {
                                        <figcaption class="text-sm text-muted">{caption}</figcaption>
                                    })}
                                </figure>
                            }
                        }).collect_view()}
                    </div>
                </div>
            })}

            {/* ── CTA Section ─────────────────────────── */}
            <div class="pb-16 sm:pb-20 md:pb-24">
                <div class="relative rounded-[1.25rem] border border-hairline bg-[#0a0a0a] p-10 sm:p-14 md:p-16 text-center overflow-hidden">
                    <div class="pointer-events-none absolute inset-0 -z-0" aria-hidden="true">
                        <div class="absolute -top-20 -right-20 h-60 w-60 rounded-full bg-[radial-gradient(circle_at_center,var(--color-orb-mint)_0%,transparent_68%)] opacity-20 blur-3xl"></div>
                        <div class="absolute -bottom-20 -left-20 h-60 w-60 rounded-full bg-[radial-gradient(circle_at_center,var(--color-orb-lavender)_0%,transparent_72%)] opacity-20 blur-3xl"></div>
                    </div>
                    <div class="max-w-lg mx-auto space-y-6 relative">
                        <h2 class="font-sans font-semibold text-[1.5rem] sm:text-[2rem] leading-[1.15] tracking-[-0.025em] text-ink">
                            {move || translate(i18n.locale.get(), "products.detail.ready")}
                        </h2>
                        <p class="text-base text-body">
                            {move || translate(i18n.locale.get(), "products.detail.ready_desc")}
                        </p>
                        <div class="flex flex-wrap justify-center gap-3 pt-2">
                            <A
                                href=move || i18n.localize("/enable")
                                attr:class="inline-flex items-center justify-center min-h-11 px-6 rounded-full text-sm font-semibold bg-white text-black border border-white hover:bg-white/90 transition-colors"
                            >
                                <span>{move || translate(i18n.locale.get(), "products.card.enable")}</span>
                            </A>
                            <A
                                href=move || i18n.localize("/auth")
                                attr:class="inline-flex items-center justify-center min-h-11 px-6 rounded-full text-sm font-semibold bg-transparent text-body border border-hairline hover:text-ink hover:border-line transition-colors"
                            >
                                <span>{move || translate(i18n.locale.get(), "products.card.sign_in")}</span>
                            </A>
                            {resolve_product_app_url(&product).map(|url| view! {
                                <a href=url target="_blank" rel="noopener noreferrer" class="inline-flex items-center justify-center min-h-11 px-6 rounded-full text-sm font-semibold bg-white/5 text-white border border-white/20 hover:bg-white/10 hover:border-white/30 transition-colors">
                                    <span>{move || translate(i18n.locale.get(), "products.detail.open_app")}</span>
                                </a>
                            })}
                            {product.docs_url.clone().map(|url| view! {
                                <a href=url target="_blank" rel="noopener noreferrer" class="inline-flex items-center justify-center min-h-11 px-6 rounded-full text-sm font-semibold bg-transparent text-body border border-hairline hover:text-ink hover:border-line transition-colors">
                                    <span>{move || translate(i18n.locale.get(), "products.detail.docs")}</span>
                                </a>
                            })}
                        </div>
                    </div>
                </div>
            </div>

        </div>
    }
}

#[component]
pub fn ProductDetailPage() -> impl IntoView {
    let i18n = I18n::use_ctx();
    let api = expect_context::<ApiClient>();
    let params = use_params::<ProductParams>();
    let (product, set_product) = signal::<Option<PublicProductDetail>>(None);
    let (loading, set_loading) = signal(true);
    let (not_found, set_not_found) = signal(false);
    let (load_error, set_load_error) = signal(false);
    let (reload_tick, set_reload_tick) = signal(0u32);

    Effect::new({
        let api = api.clone();
        move |_| {
            let _ = reload_tick.get();
            let slug = params.get().ok().and_then(|p| p.slug.clone());
            let Some(slug) = slug.filter(|s| !s.is_empty()) else {
                set_not_found.set(true);
                set_loading.set(false);
                return;
            };

            let api = api.clone();
            let locale = i18n.locale.get().url_segment().to_string();
            set_loading.set(true);
            set_not_found.set(false);
            set_load_error.set(false);
            let started = loading_started();

            spawn_local(async move {
                match api.catalog_product(&slug, &locale).await {
                    Ok(detail) => {
                        set_product.set(Some(detail));
                        set_not_found.set(false);
                    }
                    Err(nexxupp_api::ApiError::Api { status: 404, .. }) => {
                        set_product.set(None);
                        set_not_found.set(true);
                    }
                    Err(_) => {
                        set_product.set(None);
                        set_load_error.set(true);
                    }
                }
                await_min_skeleton(started).await;
                set_loading.set(false);
            });
        }
    });

    view! {
        <section class="w-full overflow-x-hidden pb-12 sm:pb-16">
            <div class=format!("{DETAIL_SHELL} pt-16 sm:pt-20 md:pt-24 lg:pt-28 pb-6 sm:pb-8")>
                <A
                    href=move || i18n.localize("/products")
                    attr:class="inline-flex items-center gap-2 text-sm text-sage hover:text-brand transition-colors"
                >
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                        <path d="m15 18-6-6 6-6"/>
                    </svg>
                    <span>{move || translate(i18n.locale.get(), "products.detail.back")}</span>
                </A>
            </div>

            <div class=format!("{DETAIL_SHELL} space-y-8")>
                {move || if loading.get() {
                    view! {
                        <div class="space-y-6" aria-busy="true">
                            <Skeleton class="h-64 rounded-2xl" />
                            <Skeleton class="h-10 w-2/5" />
                            <Skeleton class="h-4 w-full max-w-2xl" />
                            <Skeleton class="h-4 w-5/6 max-w-xl" />
                        </div>
                    }.into_any()
                } else if not_found.get() {
                    view! {
                        <div class="text-center py-16 space-y-4">
                            <div class="w-16 h-16 mx-auto rounded-2xl bg-brand/10 text-brand flex items-center justify-center text-2xl font-semibold">
                                ?
                            </div>
                            <h1 class="text-2xl font-semibold text-hero">
                                {translate(i18n.locale.get(), "products.detail.not_found")}
                            </h1>
                            <RevealButton href="/products".to_string() label_key="products.detail.back" class="mx-auto" />
                        </div>
                    }.into_any()
                } else if load_error.get() {
                    view! {
                        <div class="space-y-6 animate-fade-up">
                            <div class="space-y-6" aria-busy="true">
                                <Skeleton class="h-64 rounded-2xl" />
                                <Skeleton class="h-10 w-2/5" />
                                <Skeleton class="h-4 w-full max-w-2xl" />
                                <Skeleton class="h-4 w-5/6 max-w-xl" />
                            </div>
                            <div class="text-center py-10">
                                <p class="text-sage">{translate(i18n.locale.get(), "products.error")}</p>
                                <button
                                    type="button"
                                    class="mt-5 inline-flex items-center justify-center min-h-10 px-5 rounded-xl text-sm font-semibold text-canvas bg-brand border border-brand cursor-pointer transition-all"
                                    on:click=move |_| set_reload_tick.update(|n| *n += 1)
                                >
                                    {move || translate(i18n.locale.get(), "news.action.retry")}
                                </button>
                            </div>
                        </div>
                    }.into_any()
                } else if let Some(detail) = product.get() {
                    view! { <ProductDetailBody product=detail /> }.into_any()
                } else {
                    view! { <span class="hidden" aria-hidden="true"></span> }.into_any()
                }}
            </div>
        </section>
    }
}
