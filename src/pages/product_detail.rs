use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::use_params;
use leptos_router::params::Params;

use crate::api::{ApiClient, ProductMediaKind, PublicProductDetail};
use crate::app_urls::calendar_app_url;
use crate::components::RevealButton;
use crate::i18n::{I18n, translate};
use crate::soft_load::{await_min_skeleton, loading_started};

const DETAIL_SHELL: &str = "w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px]";
const DETAIL_HEADLINE: &str = "text-[2rem] sm:text-[2.5rem] md:text-[3rem] font-semibold leading-[1.12] tracking-[-0.025em] text-hero";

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
        <div class="space-y-10 sm:space-y-12">
            {product.hero_image.clone().map(|url| view! {
                <img
                    src=url
                    alt=product.name.clone()
                    class="w-full rounded-2xl object-cover max-h-[420px] border border-line"
                />
            })}

            <div class="space-y-4 max-w-3xl">
                <div class="flex flex-wrap items-center gap-2 gap-y-2">
                    {product.tag.clone().map(|tag| view! {
                        <span class="text-xs font-semibold uppercase tracking-[0.1em] text-sage-light">{tag}</span>
                    })}
                    {product.is_live.then(|| view! {
                        <span class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full border border-brand/20 bg-brand/5 text-brand text-[0.625rem] font-semibold uppercase tracking-wider">
                            <span class="w-1.5 h-1.5 rounded-full bg-brand"></span>
                            {move || translate(i18n.locale.get(), "products.status.live")}
                        </span>
                    })}
                </div>

                <h1 class=DETAIL_HEADLINE>{product.name.clone()}</h1>
                {product.tagline.clone().map(|tagline| view! {
                    <p class="text-lg text-sage leading-relaxed">{tagline}</p>
                })}
                {product.description.clone().map(|desc| view! {
                    <p class="text-base text-sage leading-relaxed">{desc}</p>
                })}
            </div>

            {(!product.features.is_empty()).then(|| view! {
                <div class="space-y-4">
                    <h2 class="text-sm font-semibold uppercase tracking-[0.08em] text-sage-light">
                        {move || translate(i18n.locale.get(), "products.detail.features")}
                    </h2>
                    <ul class="grid gap-2 sm:grid-cols-2 max-w-3xl">
                        {product.features.iter().map(|feature| view! {
                            <li class="flex items-start gap-2 text-sage">
                                <span class="mt-2 w-1.5 h-1.5 rounded-full bg-brand shrink-0"></span>
                                <span>{feature.clone()}</span>
                            </li>
                        }).collect_view()}
                    </ul>
                </div>
            })}

            {product.long_description.clone().map(|body| view! {
                <div class="max-w-3xl space-y-4 text-sage leading-relaxed">
                    {body.split("\n\n").filter(|p| !p.trim().is_empty()).map(|paragraph| view! {
                        <p>{paragraph.trim().to_string()}</p>
                    }).collect_view()}
                </div>
            })}

            {(!images.is_empty()).then(|| view! {
                <div class="space-y-4">
                    <h2 class="text-sm font-semibold uppercase tracking-[0.08em] text-sage-light">
                        {move || translate(i18n.locale.get(), "products.detail.gallery")}
                    </h2>
                    <div class="grid gap-4 sm:grid-cols-2">
                        {images.into_iter().map(|item| view! {
                            <figure class="rounded-xl overflow-hidden border border-line bg-canvas">
                                <img
                                    src=item.url.clone()
                                    alt=item.alt_text.clone().unwrap_or_else(|| product.name.clone())
                                    class="w-full aspect-[4/3] object-cover"
                                />
                                {item.caption.clone().map(|caption| view! {
                                    <figcaption class="px-3 py-2 text-sm text-sage-light">{caption}</figcaption>
                                })}
                            </figure>
                        }).collect_view()}
                    </div>
                </div>
            })}

            {(!videos.is_empty()).then(|| view! {
                <div class="space-y-4">
                    <h2 class="text-sm font-semibold uppercase tracking-[0.08em] text-sage-light">
                        {move || translate(i18n.locale.get(), "products.detail.video")}
                    </h2>
                    <div class="grid gap-6">
                        {videos.into_iter().map(|item| {
                            let embed = embed_video_url(&item.url, &item.provider);
                            view! {
                                <figure class="space-y-2">
                                    {if let Some(src) = embed {
                                        view! {
                                            <div class="relative w-full aspect-video rounded-xl overflow-hidden border border-line bg-canvas-muted">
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
                                                class="w-full rounded-xl border border-line"
                                            ></video>
                                        }.into_any()
                                    }}
                                    {item.caption.clone().map(|caption| view! {
                                        <figcaption class="text-sm text-sage-light">{caption}</figcaption>
                                    })}
                                </figure>
                            }
                        }).collect_view()}
                    </div>
                </div>
            })}

            <div class="flex flex-wrap gap-3 pt-2">
                <A
                    href=move || i18n.localize("/enable")
                    attr:class="inline-flex items-center justify-center min-h-10 px-4 rounded-[0.65rem] text-sm font-medium bg-brand text-canvas border border-brand"
                >
                    <span>{move || translate(i18n.locale.get(), "products.card.enable")}</span>
                </A>
                <A
                    href=move || i18n.localize("/auth")
                    attr:class="inline-flex items-center justify-center min-h-10 px-4 rounded-[0.65rem] text-sm font-medium bg-transparent text-sage-dark border border-line"
                >
                    <span>{move || translate(i18n.locale.get(), "products.card.sign_in")}</span>
                </A>
                {resolve_product_app_url(&product).map(|url| view! {
                    <a href=url target="_blank" rel="noopener noreferrer" class="inline-flex items-center justify-center min-h-10 px-4 rounded-[0.65rem] text-sm font-medium bg-brand text-canvas border border-brand">
                        <span>{move || translate(i18n.locale.get(), "products.detail.open_app")}</span>
                    </a>
                })}
                {product.docs_url.clone().map(|url| view! {
                    <a href=url target="_blank" rel="noopener noreferrer" class="inline-flex items-center justify-center min-h-10 px-4 rounded-[0.65rem] text-sm font-medium bg-transparent text-sage-dark border border-line">
                        <span>{move || translate(i18n.locale.get(), "products.detail.docs")}</span>
                    </a>
                })}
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

    Effect::new({
        let api = api.clone();
        move |_| {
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
                    Err(crate::api::ApiError::Api { status: 404, .. }) => {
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
                        <div class="space-y-6 animate-pulse" aria-busy="true">
                            <div class="h-64 rounded-2xl bg-line/30"></div>
                            <div class="h-10 w-2/5 bg-line/30 rounded"></div>
                            <div class="h-4 w-full max-w-2xl bg-line/30 rounded"></div>
                            <div class="h-4 w-5/6 max-w-xl bg-line/30 rounded"></div>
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
                        <div class="text-center py-16">
                            <p class="text-sage">{translate(i18n.locale.get(), "products.error")}</p>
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
