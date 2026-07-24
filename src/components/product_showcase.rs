use leptos::prelude::*;
use leptos_router::components::A;

use crate::api::PublicProductSummary;
use crate::components::RevealButton;
use crate::i18n::{I18n, translate};

pub 
fn initial_of(text: &str) -> String {
    text.chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "?".to_string())
}

#[component]
pub fn HomeProductSpotlightCard(product: PublicProductSummary) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let slug = product.slug.clone();
    let name = product.name.clone();
    let tag = product.tag.clone().unwrap_or_default();
    let tagline = product.tagline.clone().unwrap_or_default();
    let description = product.description.clone().unwrap_or_default();
    let lead = if !tagline.is_empty() {
        tagline
    } else {
        description
    };
    let cover_image = product
        .hero_image
        .clone()
        .or_else(|| product.card_image.clone());
    let detail_path = format!("/products/{slug}");
    let detail_path_for_href = detail_path.clone();
    let detail_href = move || i18n.localize(&detail_path_for_href);
    let name_monogram = name.clone();

    view! {
        <article class="w-full">
            <div class="w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px] pb-6 sm:pb-8 md:pb-10">
                <div class="flex flex-col items-start lg:flex-row lg:items-end lg:justify-between lg:gap-x-12 xl:gap-x-16">
                    <div class="w-full max-w-none sm:max-w-[36rem] md:max-w-[38rem] space-y-3 sm:space-y-4">
                        <p class="home-product-eyebrow">
                            {move || {
                                let live = translate(i18n.locale.get(), "products.status.live");
                                if !tag.is_empty() && product.is_live {
                                    format!("{tag} · {live}")
                                } else if !tag.is_empty() {
                                    tag.clone()
                                } else if product.is_live {
                                    live
                                } else {
                                    String::new()
                                }
                            }}
                        </p>
                        <h2 class="home-product-headline">{name}</h2>
                        {(!lead.is_empty()).then(|| view! {
                            <p class="home-product-lead max-w-2xl">{lead}</p>
                        })}
                    </div>

                    <RevealButton
                        href=detail_path.clone()
                        label_key="products.learn_more"
                        class="mt-6 sm:mt-8 md:mt-10 lg:mt-0 lg:mb-1.5 lg:shrink-0"
                    />
                </div>
            </div>

            <div class="w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px] pb-8 sm:pb-10 md:pb-12 lg:pb-14">
                <A href=detail_href>
                    {if let Some(url) = cover_image {
                        view! {
                            <img
                                src=url
                                alt=product.name.clone()
                                class="home-product-image"
                            />
                        }.into_any()
                    } else {
                        view! {
                            <div class="home-product-image absolute inset-0 flex items-center justify-center text-4xl font-semibold text-brand/20">
                                {initial_of(&name_monogram)}
                            </div>
                        }.into_any()
                    }}
                </A>

                <div class="mt-5 sm:mt-6 flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
                    <RevealButton
                        href="/enable".to_string()
                        label_key="products.card.enable"
                    />
                    <A
                        href=move || i18n.localize("/products")
                        attr:class="home-product-catalog-link"
                    >
                        <span>{move || translate(i18n.locale.get(), "home.products.view_all")}</span>
                    </A>
                </div>
            </div>
        </article>
    }
}

#[component]
pub fn ProductCard(product: PublicProductSummary) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let slug = product.slug.clone();
    let name = product.name.clone();
    let name_monogram = name.clone();
    let tag = product.tag.clone().unwrap_or_default();
    let tagline = product.tagline.clone().unwrap_or_default();
    let description = product.description.clone().unwrap_or_default();
    let cover_image = product
        .card_image
        .clone()
        .or_else(|| product.hero_image.clone());
    let detail_href = move || i18n.localize(&format!("/products/{slug}"));

    view! {
        <article class="group flex flex-col rounded-2xl border border-line bg-canvas overflow-hidden transition-shadow hover:shadow-md">
            <div class="relative aspect-[16/10] bg-canvas-muted overflow-hidden">
                {if let Some(url) = cover_image {
                    view! {
                        <img
                            src=url
                            alt=product.name.clone()
                            class="w-full h-full object-cover"
                        />
                        <span class="absolute inset-0 bg-gradient-to-t from-brand/40 to-transparent" aria-hidden="true"></span>
                    }.into_any()
                } else {
                    view! {
                        <div class="absolute inset-0 flex items-center justify-center text-4xl font-semibold text-brand/20" aria-hidden="true">
                            {initial_of(&name_monogram)}
                        </div>
                    }.into_any()
                }}
                {(!tag.is_empty()).then(|| view! {
                    <span class="absolute top-3 left-3 inline-flex px-2 py-1 rounded-full bg-canvas/90 text-[10px] font-semibold uppercase tracking-wider text-brand">{tag.clone()}</span>
                })}
            </div>

            <div class="flex flex-col gap-3 p-5 flex-1">
                <div>
                    {product.is_live.then(|| view! {
                        <span class="text-xs font-medium text-sage">
                            <span aria-hidden="true"></span>
                            {move || translate(i18n.locale.get(), "products.status.live")}
                        </span>
                    })}
                </div>

                <h2 class="text-lg font-semibold tracking-tight text-hero">{name}</h2>
                {(!tagline.is_empty()).then(|| view! {
                    <p>{tagline}</p>
                })}
                {(!description.is_empty()).then(|| view! {
                    <p class="text-sm text-sage leading-relaxed line-clamp-3">{description}</p>
                })}

                <div class="flex flex-wrap gap-2 mt-auto pt-2">
                    <A href=detail_href attr:class="inline-flex items-center justify-center min-h-10 px-4 rounded-xl text-sm font-semibold transition-colors bg-transparent text-sage-dark border border-line hover:bg-canvas-muted">
                        <span>{move || translate(i18n.locale.get(), "products.learn_more")}</span>
                    </A>
                    <A
                        href=move || i18n.localize("/enable")
                        attr:class="inline-flex items-center justify-center min-h-10 px-4 rounded-xl text-sm font-semibold transition-colors bg-brand text-canvas border border-brand hover:bg-hero"
                    >
                        <span>{move || translate(i18n.locale.get(), "products.card.enable")}</span>
                        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                            <path d="M5 12h14"/>
                            <path d="m12 5 7 7-7 7"/>
                        </svg>
                    </A>
                    <A
                        href=move || i18n.localize("/auth")
                        attr:class="inline-flex items-center justify-center min-h-10 px-4 rounded-xl text-sm font-semibold transition-colors bg-transparent text-sage-dark border border-line hover:bg-canvas-muted"
                    >
                        <span>{move || translate(i18n.locale.get(), "products.card.sign_in")}</span>
                    </A>
                </div>
            </div>
        </article>
    }
}