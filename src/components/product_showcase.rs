use leptos::prelude::*;
use leptos_router::components::A;

use crate::api::PublicProductSummary;
use crate::components::RevealButton;
use crate::i18n::{I18n, translate};

pub const PRODUCTS_STYLES: &str = r#"
.products-editorial {
  --products-mono: "IBM Plex Mono", ui-monospace, monospace;
}

.products-stats {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
  margin-top: 1.5rem;
}

@media (min-width: 640px) {
  .products-stats {
    margin-top: 2rem;
  }
}

.products-stat-pill {
  display: inline-flex;
  align-items: center;
  gap: 0.45rem;
  padding: 0.45rem 0.8rem;
  border-radius: 999px;
  border: 1px solid var(--color-line);
  background: var(--color-canvas);
  font-family: var(--products-mono);
  font-size: 0.6875rem;
  font-weight: 600;
  letter-spacing: 0.04em;
  color: var(--color-sage);
}

.products-stat-pill strong {
  font-weight: 600;
  color: var(--color-hero);
}

.products-stage-in {
  animation: products-panel-in 480ms cubic-bezier(0.16, 1, 0.3, 1) 60ms both;
}

.products-hero-panel {
  padding: 1rem;
  border-radius: 1rem;
  animation: products-panel-in 420ms cubic-bezier(0.16, 1, 0.3, 1) 80ms both;
}

@media (min-width: 640px) {
  .products-hero-panel {
    padding: 2rem;
    min-height: 0;
  }
}

@media (min-width: 1024px) {
  .products-hero-panel {
    padding: 2.5rem;
  }
}

@keyframes products-panel-in {
  from {
    opacity: 0;
    transform: translateY(8px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

.products-showcase {
  display: flex;
  flex-direction: column;
  gap: 1.25rem;
}

.products-showcase-card {
  display: grid;
  grid-template-columns: 1fr;
  gap: 0;
  padding: 0;
  border-radius: 1.125rem;
  border: 1px solid var(--color-line);
  background: var(--color-canvas);
  overflow: hidden;
  animation: products-card-in 460ms cubic-bezier(0.16, 1, 0.3, 1) both;
  transition: border-color 220ms ease, box-shadow 220ms ease;
}

.products-showcase-card:hover {
  border-color: color-mix(in srgb, var(--color-brand) 20%, var(--color-line));
  box-shadow: 0 14px 36px -12px color-mix(in srgb, var(--color-brand) 12%, transparent);
}

@media (min-width: 768px) {
  .products-showcase-card {
    grid-template-columns: minmax(220px, 280px) minmax(0, 1fr);
    align-items: stretch;
  }
}

@keyframes products-card-in {
  from {
    opacity: 0;
    transform: translateY(10px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

.products-showcase-visual {
  position: relative;
  min-height: 11rem;
  background: linear-gradient(
    145deg,
    color-mix(in srgb, var(--color-brand) 10%, var(--color-canvas-elevated)),
    color-mix(in srgb, var(--color-brand) 4%, var(--color-canvas))
  );
}

@media (min-width: 768px) {
  .products-showcase-visual {
    min-height: 100%;
  }
}

.products-showcase-image {
  display: block;
  width: 100%;
  height: 100%;
  min-height: 11rem;
  object-fit: cover;
}

@media (min-width: 768px) {
  .products-showcase-image {
    min-height: 100%;
    position: absolute;
    inset: 0;
  }
}

.products-showcase-visual-overlay {
  position: absolute;
  inset: 0;
  background: linear-gradient(
    180deg,
    transparent 45%,
    color-mix(in srgb, var(--color-hero) 18%, transparent)
  );
  pointer-events: none;
}

.products-showcase-visual-tag {
  position: absolute;
  top: 0.85rem;
  left: 0.85rem;
  z-index: 1;
  padding: 0.3rem 0.65rem;
  border-radius: 999px;
  border: 1px solid color-mix(in srgb, white 35%, var(--color-line));
  background: color-mix(in srgb, var(--color-canvas) 82%, transparent);
  backdrop-filter: blur(8px);
  font-size: 0.625rem;
  font-weight: 600;
  letter-spacing: 0.1em;
  text-transform: uppercase;
  color: var(--color-sage-dark);
}

.products-monogram {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 100%;
  min-height: 11rem;
  font-size: 2.75rem;
  font-weight: 600;
  letter-spacing: -0.02em;
  color: var(--color-brand);
}

@media (min-width: 768px) {
  .products-monogram {
    position: absolute;
    inset: 0;
    min-height: 100%;
    font-size: 3.25rem;
  }
}

.products-showcase-body {
  display: flex;
  flex-direction: column;
  gap: 1rem;
  min-width: 0;
  padding: 1.25rem;
}

@media (min-width: 768px) {
  .products-showcase-body {
    padding: 1.75rem 2rem;
  }
}

.products-showcase-tagline {
  font-size: 1rem;
  font-weight: 400;
  line-height: 1.5;
  color: var(--color-sage-light);
  max-width: 40rem;
}

@media (min-width: 640px) {
  .products-showcase-tagline {
    font-size: 1.0625rem;
  }
}

.products-showcase-meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem 0.75rem;
}

.products-showcase-tag {
  font-size: 0.6875rem;
  font-weight: 600;
  letter-spacing: 0.1em;
  text-transform: uppercase;
  color: var(--color-sage-light);
}

.products-showcase-status {
  display: inline-flex;
  align-items: center;
  gap: 0.35rem;
  padding: 0.28rem 0.6rem;
  border-radius: 999px;
  border: 1px solid color-mix(in srgb, var(--color-brand) 20%, var(--color-line));
  background: color-mix(in srgb, var(--color-brand) 7%, var(--color-canvas));
  font-family: var(--products-mono);
  font-size: 0.625rem;
  font-weight: 600;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  color: var(--color-brand);
}

.products-showcase-status-dot {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: var(--color-brand);
}

.products-showcase-name {
  font-size: 1.5rem;
  font-weight: 600;
  letter-spacing: -0.025em;
  line-height: 1.2;
  color: var(--color-hero);
}

@media (min-width: 640px) {
  .products-showcase-name {
    font-size: 1.75rem;
  }
}

.products-showcase-desc {
  font-size: 0.9375rem;
  font-weight: 300;
  line-height: 1.65;
  color: var(--color-sage);
  max-width: 40rem;
}

.products-showcase-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.65rem;
  padding-top: 0.25rem;
}

.products-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.4rem;
  min-height: 2.5rem;
  padding: 0.55rem 1rem;
  border-radius: 0.65rem;
  font-size: 0.875rem;
  font-weight: 500;
  text-decoration: none;
  transition: background 180ms ease, color 180ms ease, border-color 180ms ease, transform 180ms ease;
}

.products-btn:hover {
  transform: translateY(-1px);
}

.products-btn-primary {
  background: var(--color-brand);
  color: var(--color-canvas);
  border: 1px solid var(--color-brand);
}

.products-btn-primary:hover {
  background: color-mix(in srgb, var(--color-brand) 88%, black);
  border-color: color-mix(in srgb, var(--color-brand) 88%, black);
}

.products-btn-ghost {
  background: transparent;
  color: var(--color-sage-dark);
  border: 1px solid var(--color-line);
}

.products-btn-ghost:hover {
  color: var(--color-brand);
  border-color: color-mix(in srgb, var(--color-brand) 24%, var(--color-line));
  background: color-mix(in srgb, var(--color-brand) 4%, var(--color-canvas));
}

.products-empty {
  text-align: center;
  padding: 3.5rem 1rem;
  border-radius: 1rem;
  border: 1px dashed color-mix(in srgb, var(--color-line) 80%, transparent);
  background: color-mix(in srgb, var(--color-canvas) 70%, transparent);
}

.products-empty p {
  font-size: 0.9375rem;
  font-weight: 300;
  line-height: 1.6;
  color: var(--color-sage);
  max-width: 24rem;
  margin: 0 auto;
}

.home-product-eyebrow {
  font-size: 0.8125rem;
  font-weight: 500;
  letter-spacing: 0.04em;
  color: var(--color-sage-light);
}

.home-product-headline {
  font-size: 1.875rem;
  font-weight: 600;
  line-height: 1.18;
  letter-spacing: -0.02em;
  color: var(--color-hero);
}

@media (min-width: 640px) {
  .home-product-headline {
    font-size: 2.125rem;
  }
}

@media (min-width: 768px) {
  .home-product-headline {
    font-size: 2.375rem;
  }
}

@media (min-width: 1024px) {
  .home-product-headline {
    font-size: 2.625rem;
  }
}

.home-product-lead {
  font-size: 1rem;
  font-weight: 300;
  line-height: 1.6;
  color: var(--color-sage);
}

@media (min-width: 640px) {
  .home-product-lead {
    font-size: 1.0625rem;
  }
}

.home-product-image {
  display: block;
  width: 100%;
  min-height: 220px;
  border-radius: 1rem;
  object-fit: cover;
  object-position: center;
}

@media (min-width: 640px) {
  .home-product-image {
    min-height: 280px;
    border-radius: 1rem;
  }
}

@media (min-width: 768px) {
  .home-product-image {
    min-height: 360px;
  }
}

@media (min-width: 1024px) {
  .home-product-image {
    min-height: 420px;
    border-radius: 1rem;
  }
}

.home-product-catalog-link {
  font-size: 0.875rem;
  font-weight: 500;
  color: var(--color-sage-dark);
  text-decoration: underline;
  text-decoration-color: color-mix(in srgb, var(--color-hero) 35%, transparent);
  text-underline-offset: 0.2em;
  transition: color 180ms ease, text-decoration-color 180ms ease;
}

.home-product-catalog-link:hover {
  color: var(--color-brand);
  text-decoration-color: color-mix(in srgb, var(--color-brand) 45%, transparent);
}
"#;

fn initial_of(text: &str) -> String {
    text.chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "?".to_string())
}

#[component]
pub fn ProductsStyles() -> impl IntoView {
    view! { <style>{PRODUCTS_STYLES}</style> }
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
                            <div class="home-product-image products-monogram">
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
        <article class="products-showcase-card">
            <div class="products-showcase-visual">
                {if let Some(url) = cover_image {
                    view! {
                        <img
                            src=url
                            alt=product.name.clone()
                            class="products-showcase-image"
                        />
                        <span class="products-showcase-visual-overlay" aria-hidden="true"></span>
                    }.into_any()
                } else {
                    view! {
                        <div class="products-monogram" aria-hidden="true">
                            {initial_of(&name_monogram)}
                        </div>
                    }.into_any()
                }}
                {(!tag.is_empty()).then(|| view! {
                    <span class="products-showcase-visual-tag">{tag.clone()}</span>
                })}
            </div>

            <div class="products-showcase-body">
                <div class="products-showcase-meta">
                    {product.is_live.then(|| view! {
                        <span class="products-showcase-status">
                            <span class="products-showcase-status-dot" aria-hidden="true"></span>
                            {move || translate(i18n.locale.get(), "products.status.live")}
                        </span>
                    })}
                </div>

                <h2 class="products-showcase-name">{name}</h2>
                {(!tagline.is_empty()).then(|| view! {
                    <p class="products-showcase-tagline">{tagline}</p>
                })}
                {(!description.is_empty()).then(|| view! {
                    <p class="products-showcase-desc">{description}</p>
                })}

                <div class="products-showcase-actions">
                    <A href=detail_href attr:class="products-btn products-btn-ghost">
                        <span>{move || translate(i18n.locale.get(), "products.learn_more")}</span>
                    </A>
                    <A
                        href=move || i18n.localize("/enable")
                        attr:class="products-btn products-btn-primary"
                    >
                        <span>{move || translate(i18n.locale.get(), "products.card.enable")}</span>
                        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                            <path d="M5 12h14"/>
                            <path d="m12 5 7 7-7 7"/>
                        </svg>
                    </A>
                    <A
                        href=move || i18n.localize("/auth")
                        attr:class="products-btn products-btn-ghost"
                    >
                        <span>{move || translate(i18n.locale.get(), "products.card.sign_in")}</span>
                    </A>
                </div>
            </div>
        </article>
    }
}