use std::sync::Arc;

use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;

use crate::api::{ApiClient, PublicProductSummary, PublicProductsListResponse};
use crate::components::RevealButton;
use crate::i18n::{I18n, translate};
use crate::soft_load::{await_min_skeleton, loading_started};

const MAX_VISIBLE: usize = 2;
const SHELL: &str = "w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px]";
const HEADER_Y: &str = "pb-6 sm:pb-8 md:pb-10";
const STAGE_Y: &str = "pb-8 sm:pb-10 md:pb-12 lg:pb-14";
const HEADLINE: &str = "w-full max-w-none sm:max-w-[36rem] md:max-w-[38rem] lg:max-w-[36rem] xl:max-w-[38rem] text-[2.375rem] sm:text-[2.625rem] md:text-[2.875rem] lg:text-[3.125rem] xl:text-[3.375rem] font-semibold leading-[1.14] sm:leading-[1.12] lg:leading-[1.15] tracking-[-0.02em] lg:tracking-[-0.025em] text-left text-hero";

const CARD_STYLES: &str = r#"
.hp-bento {
  perspective: 1800px;
}

/* ── card shell ── */
.hp-card {
  position: relative;
  display: block;
  border-radius: 1.25rem;
  overflow: hidden;
  transform-style: preserve-3d;
  transition: transform 0.55s cubic-bezier(0.22, 1, 0.36, 1),
              box-shadow 0.55s cubic-bezier(0.22, 1, 0.36, 1);
  animation: hp-rise 0.65s cubic-bezier(0.22, 1, 0.36, 1) both;
  will-change: transform;
}

.hp-card:nth-child(1) { animation-delay: 0.02s; }
.hp-card:nth-child(2) { animation-delay: 0.10s; }

@keyframes hp-rise {
  from { opacity: 0; transform: translateY(28px) scale(0.97); }
  to   { opacity: 1; transform: translateY(0)   scale(1); }
}

/* ── hover tilts ── */
.hp-card:hover {
  transform: rotateX(1.8deg) rotateY(-2.2deg) translateY(-5px);
  box-shadow: 0 24px 48px -12px color-mix(in srgb, var(--color-hero) 18%, transparent);
}

.hp-card-hero:hover {
  transform: rotateX(1.2deg) rotateY(-1.6deg) translateY(-7px);
  box-shadow: 0 32px 64px -16px color-mix(in srgb, var(--color-hero) 22%, transparent);
}

.hp-card-wide:hover {
  transform: rotateX(1deg) rotateY(-1.2deg) translateY(-4px);
  box-shadow: 0 20px 40px -10px color-mix(in srgb, var(--color-hero) 16%, transparent);
}

/* ── ghost index numeral ── */
.hp-ghost-index {
  position: absolute;
  top: -0.18em;
  left: -0.02em;
  font-size: clamp(5.5rem, 14vw, 10rem);
  font-weight: 800;
  line-height: 1;
  letter-spacing: -0.06em;
  color: color-mix(in srgb, var(--color-canvas) 12%, transparent);
  pointer-events: none;
  user-select: none;
  z-index: 1;
  transition: transform 0.65s cubic-bezier(0.22, 1, 0.36, 1),
              color 0.45s ease;
}

.hp-card-hero .hp-ghost-index {
  font-size: clamp(6.5rem, 18vw, 12rem);
}

.hp-card:hover .hp-ghost-index {
  transform: translateY(-8px) scale(1.06);
  color: color-mix(in srgb, var(--color-canvas) 20%, transparent);
}

/* ── image layer ── */
.hp-image {
  width: 100%;
  height: 100%;
  object-fit: cover;
  object-position: center;
  transition: transform 1s cubic-bezier(0.22, 1, 0.36, 1),
              filter 0.6s ease;
  filter: saturate(0.88) brightness(0.97);
}

.hp-card:hover .hp-image {
  transform: scale(1.08);
  filter: saturate(1.06) brightness(1.02);
}

/* ── duotone overlay ── */
.hp-duotone {
  position: absolute;
  inset: 0;
  z-index: 1;
  background: linear-gradient(
    155deg,
    color-mix(in srgb, var(--color-brand) 55%, transparent) 0%,
    color-mix(in srgb, var(--color-hero) 50%, transparent) 100%
  );
  mix-blend-mode: color;
  opacity: 0;
  transition: opacity 0.5s ease;
}

.hp-card:hover .hp-duotone {
  opacity: 0.8;
}

/* ── gradient scrim ── */
.hp-scrim {
  position: absolute;
  inset: 0;
  z-index: 2;
  background: linear-gradient(
    to top,
    color-mix(in srgb, var(--color-hero) 94%, black) 0%,
    color-mix(in srgb, var(--color-hero) 50%, transparent) 40%,
    color-mix(in srgb, var(--color-hero) 12%, transparent) 65%,
    transparent 82%
  );
}

/* wide card gets a directional scrim */
.hp-card-wide .hp-scrim {
  background: linear-gradient(
    to right,
    color-mix(in srgb, var(--color-hero) 92%, black) 0%,
    color-mix(in srgb, var(--color-hero) 50%, transparent) 45%,
    transparent 75%
  );
}

@media (max-width: 639px) {
  .hp-card-wide .hp-scrim {
    background: linear-gradient(
      to top,
      color-mix(in srgb, var(--color-hero) 94%, black) 0%,
      color-mix(in srgb, var(--color-hero) 50%, transparent) 40%,
      transparent 80%
    );
  }
}

/* ── arrow pill ── */
.hp-arrow {
  width: 2.25rem;
  height: 2.25rem;
  border-radius: 999px;
  border: 1px solid color-mix(in srgb, white 22%, transparent);
  background: color-mix(in srgb, white 6%, transparent);
  backdrop-filter: blur(8px);
  -webkit-backdrop-filter: blur(8px);
  display: flex;
  align-items: center;
  justify-content: center;
  transform: rotate(-45deg) scale(0.8);
  opacity: 0;
  transition: transform 0.45s cubic-bezier(0.22, 1, 0.36, 1),
              opacity 0.3s ease,
              background 0.3s ease,
              border-color 0.3s ease;
}

.hp-card:hover .hp-arrow {
  transform: rotate(0deg) scale(1);
  opacity: 1;
  background: var(--color-canvas);
  border-color: transparent;
}

.hp-card:hover .hp-arrow svg {
  color: var(--color-brand);
}

/* ── mobile snap rail ── */
.hp-rail {
  display: flex;
  gap: 0.875rem;
  overflow-x: auto;
  scroll-snap-type: x mandatory;
  -webkit-overflow-scrolling: touch;
  scrollbar-width: none;
  margin: 0 -1.25rem;
  padding: 0 1.25rem 0.5rem;
}

.hp-rail::-webkit-scrollbar { display: none; }

.hp-rail > * {
  scroll-snap-align: start;
  flex: 0 0 82%;
}

@media (min-width: 420px) {
  .hp-rail > * { flex: 0 0 68%; }
}

/* ── tag pill ── */
.hp-tag {
  display: inline-flex;
  align-items: center;
  gap: 0.375rem;
  padding: 0.2rem 0.6rem;
  border-radius: 999px;
  background: color-mix(in srgb, white 10%, transparent);
  backdrop-filter: blur(6px);
  -webkit-backdrop-filter: blur(6px);
  border: 1px solid color-mix(in srgb, white 12%, transparent);
  font-size: 0.625rem;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.12em;
  color: color-mix(in srgb, var(--color-canvas) 80%, transparent);
  transition: background 0.3s ease, border-color 0.3s ease;
}

.hp-card:hover .hp-tag {
  background: color-mix(in srgb, white 16%, transparent);
  border-color: color-mix(in srgb, white 20%, transparent);
}

/* ── live dot pulse ── */
.hp-live-dot {
  width: 0.375rem;
  height: 0.375rem;
  border-radius: 50%;
  background: var(--color-sage-light, #a8b5a0);
  animation: hp-pulse 2.2s ease-in-out infinite;
}

@keyframes hp-pulse {
  0%, 100% { opacity: 0.6; transform: scale(1); }
  50% { opacity: 1; transform: scale(1.35); }
}

/* ── skeleton shimmer ── */
.hp-skeleton {
  background: linear-gradient(
    90deg,
    color-mix(in srgb, var(--color-line) 30%, transparent) 25%,
    color-mix(in srgb, var(--color-line) 50%, transparent) 50%,
    color-mix(in srgb, var(--color-line) 30%, transparent) 75%
  );
  background-size: 200% 100%;
  animation: hp-shimmer 1.6s ease infinite;
}

@keyframes hp-shimmer {
  0%   { background-position: 200% 0; }
  100% { background-position: -200% 0; }
}

/* ── monogram fallback ── */
.hp-monogram {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  background: color-mix(in srgb, var(--color-line) 40%, var(--color-canvas));
}

.hp-monogram span {
  font-size: 3.5rem;
  font-weight: 700;
  letter-spacing: -0.03em;
  color: color-mix(in srgb, var(--color-hero) 25%, transparent);
  transition: transform 0.6s cubic-bezier(0.22, 1, 0.36, 1);
}

.hp-card:hover .hp-monogram span {
  transform: scale(1.12);
}
"#;

fn card_image(product: &PublicProductSummary) -> Option<String> {
    product
        .hero_image
        .clone()
        .or_else(|| product.card_image.clone())
}

fn card_blurb(product: &PublicProductSummary) -> String {
    product
        .tagline
        .clone()
        .or_else(|| product.description.clone())
        .unwrap_or_default()
}

fn initial_of(text: &str) -> String {
    text.chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "?".to_string())
}

#[derive(Clone, Copy, PartialEq)]
enum CardVariant {
    Standard,
    Wide,
}

#[component]
fn CardStyles() -> impl IntoView {
    view! { <style>{CARD_STYLES}</style> }
}

#[component]
fn ProductCard(
    product: Arc<PublicProductSummary>,
    index_label: &'static str,
    variant: CardVariant,
) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let slug = product.slug.clone();
    let name = product.name.clone();
    let name_for_monogram = name.clone();
    let tag = product.tag.clone().unwrap_or_default();
    let blurb = card_blurb(&product);
    let image = card_image(&product);
    let is_live = product.is_live;
    let href = move || i18n.localize(&format!("/products/{slug}"));

    let card_class = match variant {
        CardVariant::Standard => {
            "hp-card w-full h-full min-h-[220px] sm:min-h-[240px] lg:min-h-[260px]"
        }
        CardVariant::Wide => {
            "hp-card hp-card-wide w-full h-full min-h-[220px] sm:min-h-[240px] lg:min-h-[260px]"
        }
    };

    let title_class = match variant {
        CardVariant::Wide => {
            "font-semibold tracking-[-0.02em] leading-tight text-xl sm:text-[1.375rem]"
        }
        CardVariant::Standard => "font-semibold tracking-[-0.015em] leading-tight text-lg",
    };

    let body_pad = match variant {
        CardVariant::Wide => "p-5 sm:p-6 md:p-7",
        CardVariant::Standard => "p-5 sm:p-5",
    };

    let show_blurb = matches!(variant, CardVariant::Wide);
    let wide_layout = matches!(variant, CardVariant::Wide);

    view! {
        <A href=href attr:class=card_class>
            <span class="hp-ghost-index" aria-hidden="true">{index_label}</span>

            {if let Some(url) = image {
                view! {
                    <img
                        src=url
                        alt=name.clone()
                        loading="lazy"
                        decoding="async"
                        class="hp-image absolute inset-0"
                    />
                }.into_any()
            } else {
                view! {
                    <div class="hp-monogram" aria-hidden="true">
                        <span>{initial_of(&name_for_monogram)}</span>
                    </div>
                }.into_any()
            }}

            <div class="hp-duotone" aria-hidden="true"></div>
            <div class="hp-scrim" aria-hidden="true"></div>

            <div class=format!(
                "relative z-[3] h-full flex {} {}",
                if wide_layout {
                    "flex-col justify-end sm:flex-row sm:items-end sm:justify-start"
                } else {
                    "flex-col justify-end"
                },
                body_pad
            )>
                <div class=format!(
                    "flex {} gap-4",
                    if wide_layout {
                        "flex-col sm:flex-row sm:items-end sm:justify-between w-full"
                    } else {
                        "items-end justify-between"
                    }
                )>
                    <div class=format!(
                        "space-y-2 {}",
                        if wide_layout { "sm:max-w-[55%]" } else { "" }
                    )>
                        <div class="flex items-center gap-2 flex-wrap">
                            {(!tag.is_empty()).then(|| view! {
                                <span class="hp-tag">
                                    {tag.clone()}
                                </span>
                            })}
                            {is_live.then(|| view! {
                                <span class="hp-tag">
                                    <span class="hp-live-dot"></span>
                                    {move || translate(i18n.locale.get(), "products.status.live")}
                                </span>
                            })}
                        </div>
                        <h3 class=format!("{title_class} text-canvas")>{name}</h3>
                        {(show_blurb && !blurb.is_empty()).then(|| view! {
                            <p class="text-sm font-light leading-relaxed text-canvas/60 max-w-sm sm:max-w-none">
                                {blurb.clone()}
                            </p>
                        })}
                    </div>
                    <span class="hp-arrow shrink-0">
                        <svg
                            width="15"
                            height="15"
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                            stroke-width="1.75"
                            class="text-canvas"
                            aria-hidden="true"
                        >
                            <path d="M7 17L17 7" />
                            <path d="M7 7h10v10" />
                        </svg>
                    </span>
                </div>
            </div>
        </A>
    }
}

#[component]
fn ProductGrid(products: Vec<PublicProductSummary>) -> impl IntoView {
    let items: Vec<Arc<PublicProductSummary>> = products
        .into_iter()
        .skip(2)
        .take(MAX_VISIBLE)
        .map(Arc::new)
        .collect();

    let first = items.first().cloned();
    let second = items.get(1).cloned();

    let first_rail = first.clone();
    let second_rail = second.clone();

    view! {
        <div class="hp-bento">
            // ── Mobile: horizontal snap rail ──
            <div class="hp-rail sm:hidden">
                {first_rail.map(|p| view! {
                    <div class="aspect-[3/4]">
                        <ProductCard product=p index_label="01" variant=CardVariant::Standard />
                    </div>
                })}
                {second_rail.map(|p| view! {
                    <div class="aspect-[3/4]">
                        <ProductCard product=p index_label="02" variant=CardVariant::Wide />
                    </div>
                })}
            </div>

            // ── Desktop: side-by-side asymmetric pair ──
            <div class="hidden sm:grid sm:grid-cols-1 lg:grid-cols-[0.95fr_1.25fr] gap-4 md:gap-5 lg:gap-6">
                <div class="min-h-[220px] lg:min-h-[260px]">
                    {first.map(|p| view! {
                        <ProductCard product=p index_label="01" variant=CardVariant::Standard />
                    })}
                </div>
                <div class="min-h-[220px] lg:min-h-[260px]">
                    {second.map(|p| view! {
                        <ProductCard product=p index_label="02" variant=CardVariant::Wide />
                    })}
                </div>
            </div>
        </div>
    }
}

#[component]
fn ProductGridSkeleton() -> impl IntoView {
    view! {
        <div
            class="grid grid-cols-1 lg:grid-cols-[0.95fr_1.25fr] gap-4 md:gap-5 lg:gap-6"
            aria-hidden="true"
        >
            <div class="hp-skeleton rounded-2xl min-h-[220px] lg:min-h-[260px]"></div>
            <div class="hp-skeleton rounded-2xl min-h-[220px] lg:min-h-[260px]"></div>
        </div>
    }
}

#[component]
pub fn HomeProductsSpotlight() -> impl IntoView {
    let i18n = I18n::use_ctx();
    let api = expect_context::<ApiClient>();
    let (catalog, set_catalog) = signal::<Option<PublicProductsListResponse>>(None);
    let (loading, set_loading) = signal(true);
    let (load_error, set_load_error) = signal(false);

    Effect::new({
        let api = api.clone();
        move |_| {
            let api = api.clone();
            let locale = i18n.locale.get().url_segment().to_string();
            set_loading.set(true);
            set_load_error.set(false);
            let started = loading_started();

            spawn_local(async move {
                match api.catalog_products(&locale).await {
                    Ok(response) => {
                        set_catalog.set(Some(response));
                        set_load_error.set(false);
                    }
                    Err(err) => {
                        leptos::logging::error!("failed to load product catalog: {err:?}");
                        set_catalog.set(None);
                        set_load_error.set(true);
                    }
                }
                await_min_skeleton(started).await;
                set_loading.set(false);
            });
        }
    });

    view! {
        <section class="w-full overflow-x-hidden">
            <CardStyles />

            <div class=format!("{SHELL} {HEADER_Y}")>
                <div class="flex flex-col items-start lg:flex-row lg:items-end lg:justify-between lg:gap-x-12 xl:gap-x-16">
                    <div class="space-y-3 sm:space-y-4 max-w-none sm:max-w-[36rem] md:max-w-[38rem]">
                        <h2 id="home-products-heading" class=HEADLINE>
                            {move || translate(i18n.locale.get(), "home.products.title")}
                        </h2>
                        <p class="text-sage text-base sm:text-lg leading-relaxed max-w-2xl">
                            {move || translate(i18n.locale.get(), "home.products.subtitle")}
                        </p>
                    </div>

                    <RevealButton
                        href="/products".to_string()
                        label_key="home.products.view_all"
                        class="mt-6 sm:mt-8 md:mt-10 lg:mt-0 lg:mb-1.5 lg:shrink-0"
                    />
                </div>
            </div>

            <div class=format!("{SHELL} {STAGE_Y}")>
                {move || {
                    if loading.get() {
                        view! { <ProductGridSkeleton /> }.into_any()
                    } else if load_error.get() {
                        view! {
                            <div class="text-center py-16">
                                <p class="text-sage">
                                    {translate(i18n.locale.get(), "products.error")}
                                </p>
                            </div>
                        }
                            .into_any()
                    } else if let Some(response) = catalog.get() {
                        if response.products.is_empty() {
                            view! {
                                <div class="text-center py-16">
                                    <p class="text-sage">
                                        {translate(i18n.locale.get(), "products.empty")}
                                    </p>
                                </div>
                            }
                                .into_any()
                        } else {
                            let total = response.total;
                            view! {
                                <div>
                                    <ProductGrid products=response.products />
                                    <div class="mt-8 pt-6 border-t border-line flex flex-wrap items-center justify-between gap-3">
                                        <p class="text-sm text-sage">
                                            {move || {
                                                translate(i18n.locale.get(), "home.products.showing")
                                                    .replace("{total}", &total.to_string())
                                            }}
                                        </p>
                                        <A
                                            href=move || i18n.localize("/products")
                                            attr:class="text-sm font-medium text-sage-dark underline decoration-hero/35 underline-offset-4 hover:text-brand transition-colors"
                                        >
                                            <span>
                                                {move || {
                                                    translate(i18n.locale.get(), "home.products.view_all_cta")
                                                }}
                                            </span>
                                        </A>
                                    </div>
                                </div>
                            }
                                .into_any()
                        }
                    } else {
                        view! { <span class="hidden" aria-hidden="true"></span> }.into_any()
                    }
                }}
            </div>
        </section>
    }
}