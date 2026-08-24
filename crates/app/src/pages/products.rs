use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::components::ui::skeleton::Skeleton;
use crate::components::{ProductCard, RevealButton};
use crate::i18n::{I18n, translate};
use crate::soft_load::{await_min_skeleton, loading_started};
use nexxupp_api::{ApiClient, PublicProductsListResponse};

const PRODUCTS_SHELL: &str = "w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px]";
const PRODUCTS_HEADER_Y: &str = "pt-16 sm:pt-20 md:pt-24 lg:pt-28 pb-6 sm:pb-8 md:pb-10";
const PRODUCTS_STAGE_Y: &str = "pb-8 sm:pb-10 md:pb-12 lg:pb-14";
const PRODUCTS_CONTENT_Y: &str = "pb-6 sm:pb-10 md:pb-12 lg:pb-14";
const PRODUCTS_HEADLINE: &str = "w-full max-w-none sm:max-w-[36rem] md:max-w-[38rem] lg:max-w-[36rem] xl:max-w-[38rem] text-[2.375rem] sm:text-[2.625rem] md:text-[2.875rem] lg:text-[3.125rem] xl:text-[3.375rem] font-semibold leading-[1.14] sm:leading-[1.12] lg:leading-[1.15] tracking-[-0.02em] lg:tracking-[-0.025em] text-left text-hero";
const PRODUCTS_HERO_IMAGE: &str = "/hero/hero.png";
const PRODUCTS_PANEL: &str = "sm:p-8 sm:min-h-0 lg:p-10 p-4 rounded-2xl block w-full border border-line bg-canvas-muted overflow-hidden";

#[component]
fn ProductsStatsRow(catalog: PublicProductsListResponse) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let total = catalog.total;
    let live = catalog.live_count;

    view! {
        <div class="sm:mt-8 flex items-center gap-2 mt-6">
            <span class="inline-flex items-center gap-[0.45rem] py-[0.45rem] px-[0.8rem] rounded-full border border-line bg-canvas font-mono text-[0.6875rem] font-semibold tracking-[0.04em] text-sage">
                <span>{move || translate(i18n.locale.get(), "products.stats.catalog")}</span>
                <strong>{total.to_string()}</strong>
            </span>
            <span class="inline-flex items-center gap-[0.45rem] py-[0.45rem] px-[0.8rem] rounded-full border border-line bg-canvas font-mono text-[0.6875rem] font-semibold tracking-[0.04em] text-sage">
                <span>{move || translate(i18n.locale.get(), "products.stats.live")}</span>
                <strong>{live.to_string()}</strong>
            </span>
        </div>
    }
}

#[component]
fn ProductsMainHeader(catalog: Option<PublicProductsListResponse>) -> impl IntoView {
    let i18n = I18n::use_ctx();

    view! {
        <header class="w-full min-w-0 flex flex-col items-start lg:flex-row lg:items-end lg:justify-between lg:gap-x-12 xl:gap-x-16">
            <div class="space-y-4 sm:space-y-5 max-w-none sm:max-w-[36rem] md:max-w-[38rem]">
                <h1 class=PRODUCTS_HEADLINE>
                    {move || translate(i18n.locale.get(), "products.title")}
                </h1>
                <p class="text-sage text-base sm:text-lg leading-relaxed max-w-2xl">
                    {move || translate(i18n.locale.get(), "products.subtitle")}
                </p>
                <p class="text-sage-light text-sm sm:text-base leading-relaxed max-w-2xl">
                    {move || translate(i18n.locale.get(), "products.subtitle_detail")}
                </p>
                {catalog.map(|data| view! { <ProductsStatsRow catalog=data /> })}
            </div>

            <RevealButton
                href="/auth".to_string()
                label_key="nav.start"
                class="mt-6 sm:mt-8 md:mt-10 lg:mt-0 lg:mb-1.5 lg:shrink-0"
            />
        </header>
    }
}

#[component]
pub fn ProductsPage() -> impl IntoView {
    let i18n = I18n::use_ctx();
    let api = expect_context::<ApiClient>();
    let (catalog, set_catalog) = signal::<Option<PublicProductsListResponse>>(None);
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
                match api.catalog_products(&locale).await {
                    Ok(response) => {
                        set_catalog.set(Some(response));
                        set_load_error.set(false);
                    }
                    Err(_) => {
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
    <div class=format!("{PRODUCTS_SHELL} {PRODUCTS_HEADER_Y} animate-fade-up")>
                    <ProductsMainHeader catalog=catalog.get() />
                </div>

                <div class=format!("{PRODUCTS_SHELL} {PRODUCTS_STAGE_Y} animate-fade-up")>
                    <img
                        src=PRODUCTS_HERO_IMAGE
                        alt="Nexxupp product environment"
                        class="block w-full min-h-[220px] sm:min-h-[280px] md:min-h-[360px] lg:min-h-[420px] rounded-lg object-cover object-center"
                    />
                </div>

                <div class=format!("{PRODUCTS_SHELL} {PRODUCTS_CONTENT_Y} animate-fade-up")>
                    <div class=PRODUCTS_PANEL>
                        {move || if loading.get() {
                            view! {
                                <div class="flex flex-col gap-5" aria-busy="true">
                                    {(0..2).map(|_| view! {
                                        <div class="md:grid-cols-[minmax(220px,_280px)_minmax(0,_1fr)] md:items-stretch grid grid-cols-1 gap-0 p-0 rounded-[1.125rem] border border-line bg-canvas overflow-hidden transition-all opacity-60">
                                            <Skeleton class="min-h-44 md:min-h-full !rounded-none" />
                                            <div class="space-y-3 p-5 md:p-7">
                                                <Skeleton class="h-4 w-16 rounded-full" />
                                                <Skeleton class="h-7 w-2/5" />
                                                <Skeleton class="h-4 w-3/5" />
                                                <Skeleton class="h-4 w-full max-w-md" />
                                            </div>
                                        </div>
                                    }).collect_view()}
                                </div>
                            }.into_any()
                        } else if load_error.get() {
                            view! {
                                <div class="space-y-8 animate-fade-up">
                                    <div class="flex flex-col gap-5" aria-busy="true">
                                        {(0..2).map(|_| view! {
                                            <div class="md:grid-cols-[minmax(220px,_280px)_minmax(0,_1fr)] md:items-stretch grid grid-cols-1 gap-0 p-0 rounded-[1.125rem] border border-line bg-canvas overflow-hidden transition-all opacity-60">
                                                <Skeleton class="min-h-44 md:min-h-full !rounded-none" />
                                                <div class="space-y-3 p-5 md:p-7">
                                                    <Skeleton class="h-4 w-16 rounded-full" />
                                                    <Skeleton class="h-7 w-2/5" />
                                                    <Skeleton class="h-4 w-3/5" />
                                                    <Skeleton class="h-4 w-full max-w-md" />
                                                </div>
                                            </div>
                                        }).collect_view()}
                                    </div>
                                    <div class="text-center py-[3.5rem] px-4 rounded-2xl bg-[color-mix(in_srgb,var(--color-canvas)70%,transparent)]">
                                        <p>{translate(i18n.locale.get(), "products.error")}</p>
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
                        } else if let Some(response) = catalog.get() {
                            if response.products.is_empty() {
                                view! {
                                    <div class="text-center py-[3.5rem] px-4 rounded-2xl bg-[color-mix(in_srgb,var(--color-canvas)70%,transparent)]">
                                        <p>{translate(i18n.locale.get(), "products.empty")}</p>
                                    </div>
                                }.into_any()
                            } else {
                                view! {
                                    <div class="flex flex-col gap-5" role="list">
                                        {response.products.into_iter().map(|product| view! {
                                            <ProductCard product=product />
                                        }).collect_view()}
                                    </div>
                                }.into_any()
                            }
                        } else {
                            view! { <span class="hidden" aria-hidden="true"></span> }.into_any()
                        }}
                    </div>
                </div>
            </section>
        }
}
