use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::use_params;
use leptos_router::params::Params;

use crate::components::ui::skeleton::Skeleton;
use crate::i18n::{I18n, translate};
use crate::soft_load::{await_min_skeleton, loading_started};
use nexxupp_api::{ApiClient, LegalDocumentResponse};

const LEGAL_SHELL: &str = "w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px]";
const LEGAL_SHELL_Y: &str = "pt-16 sm:pt-20 md:pt-24 lg:pt-28 pb-12 sm:pb-16 md:pb-20 lg:pb-24";
const LEGAL_BODY: &str = "max-w-3xl mx-auto w-full";

fn format_date(value: &Option<String>) -> Option<String> {
    value
        .as_ref()
        .and_then(|s| s.split('T').next())
        .map(|s| s.to_string())
}

#[derive(Params, PartialEq, Clone)]
struct LegalParams {
    slug: Option<String>,
}

#[component]
pub fn LegalPage() -> impl IntoView {
    let i18n = I18n::use_ctx();
    let api = expect_context::<ApiClient>();
    let params = use_params::<LegalParams>();

    let slug = move || {
        params
            .get()
            .ok()
            .and_then(|p| p.slug.clone())
            .filter(|s| !s.is_empty())
            .unwrap_or_default()
    };

    let (document, set_document) = signal::<Option<LegalDocumentResponse>>(None);
    let (loading, set_loading) = signal(true);
    let (error, set_error) = signal(false);
    let (reload_tick, set_reload_tick) = signal(0u32);

    let retry = Callback::new(move |_: ()| set_reload_tick.update(|n| *n += 1));

    Effect::new(move |_| {
        let _ = reload_tick.get();
        let s = slug();
        let locale = i18n.locale.get().api_locale().to_string();
        let api = api.clone();
        set_loading.set(true);
        set_error.set(false);
        set_document.set(None);

        if s.is_empty() {
            set_error.set(true);
            set_loading.set(false);
            return;
        }

        let started = loading_started();
        spawn_local(async move {
            match api.legal_document(&s, &locale).await {
                Ok(doc) => set_document.set(Some(doc)),
                Err(_) => set_error.set(true),
            }
            await_min_skeleton(started).await;
            set_loading.set(false);
        });
    });

    view! {
            <section class="w-full">
    <div class=format!("{LEGAL_SHELL} {LEGAL_SHELL_Y}")>
                    {move || if loading.get() {
                        view! { <LegalLoadingSkeleton /> }.into_any()
                    } else if error.get() {
                        let slug_display = slug();
                        view! {
                            <div class="space-y-10 animate-fade-up">
                                <LegalLoadingSkeleton />
                                <div class="py-[5rem] px-0 text-center">
                                <div class="flex flex-col items-center text-center py-[3.5rem] px-6 gap-2.5">
                                    <div class="w-13 h-13 rounded-2xl flex items-center justify-center text-sage bg-canvas border border-line mb-1.5" aria-hidden="true">
                                        <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75">
                                            <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/>
                                            <path d="M14 2v6h6M9 13h6M9 17h6"/>
                                        </svg>
                                    </div>
                                    <p class="text-lg font-semibold tracking-tight text-hero">
                                        {move || translate(i18n.locale.get(), "legal.error")}
                                    </p>
                                    <p class="text-[15px] font-light leading-relaxed text-sage max-w-sm">
                                        {move || translate(i18n.locale.get(), "legal.error_hint")}
                                    </p>
                                    <p class="text-sage-faint text-sm font-mono">{slug_display}</p>
                                    <div class="mt-3.5 flex flex-col sm:flex-row items-center justify-center gap-3">
                                        <button
                                            type="button"
                                            class="inline-flex items-center justify-center min-h-10 py-2 px-5 rounded-xl text-sm font-semibold text-canvas bg-brand border border-brand cursor-pointer transition-all"
                                            on:click=move |_| retry.run(())
                                        >
                                            {move || translate(i18n.locale.get(), "legal.action.retry")}
                                        </button>
                                        <A
                                            href=move || i18n.localize("/")
                                            attr:class="inline-flex items-center gap-[0.35rem] text-sm font-medium text-sage-light no-underline transition-all"
                                        >
                                            "← "
                                            {move || translate(i18n.locale.get(), "nav.back")}
                                        </A>
                                    </div>
                                </div>
                                </div>
                            </div>
                        }.into_any()
                    } else if let Some(doc) = document.get() {
                        let current_slug = slug();
                        view! {
                            <div class="animate-fade-up">
                                <LegalDocument doc=doc current_slug=current_slug />
                            </div>
                        }.into_any()
                    } else {
                        view! { <span class="hidden" aria-hidden="true"></span> }.into_any()
                    }}
                </div>
            </section>
        }
}

#[component]
fn LegalLoadingSkeleton() -> impl IntoView {
    view! {
        <div class=format!("{LEGAL_BODY} space-y-6")>
            <div class="flex justify-center">
                <Skeleton class="h-3 w-16" />
            </div>
            <Skeleton class="h-10 w-4/5 mx-auto" />
            <div class="flex justify-center gap-2 pt-1">
                <Skeleton class="h-6 w-20 rounded-full" />
                <Skeleton class="h-6 w-28 rounded-full" />
            </div>
            <div class="space-y-3 pt-4">
                <Skeleton class="h-3 w-full" />
                <Skeleton class="h-3 w-full" />
                <Skeleton class="h-3 w-5/6 mx-auto" />
            </div>
            <hr class="h-px bg-line border-0" />
            <div class="space-y-3">
                <Skeleton class="h-3 w-full" />
                <Skeleton class="h-3 w-full" />
                <Skeleton class="h-3 w-11/12" />
                <Skeleton class="h-3 w-full" />
                <Skeleton class="h-3 w-4/5" />
            </div>
        </div>
    }
}

#[component]
fn LegalRelatedLinks(current_slug: String) -> impl IntoView {
    let i18n = I18n::use_ctx();

    let links: Vec<(&str, &str)> = vec![
        ("privacy-policy", "footer.privacy"),
        ("terms-of-service", "footer.terms"),
    ]
    .into_iter()
    .filter(|(slug, _)| *slug != current_slug.as_str())
    .collect();

    if links.is_empty() {
        return view! { <span class="hidden" aria-hidden="true"></span> }.into_any();
    }

    view! {
        <div class="flex items-center gap-[0.5rem 1rem]">
            <span class="font-mono text-[0.6875rem] font-medium tracking-wider uppercase text-sage-light">
                {move || translate(i18n.locale.get(), "legal.related")}
            </span>
            {links
                .into_iter()
                .map(|(slug, label_key)| {
                    let href = move || i18n.localize(&format!("/legal/{slug}"));
                    view! {
                        <A href=href attr:class="text-[15px] font-medium text-brand no-underline border-b border-brand/5 transition-all">
                            {move || translate(i18n.locale.get(), label_key)}
                        </A>
                    }
                })
                .collect_view()}
        </div>
    }
    .into_any()
}

#[component]
fn LegalDocument(doc: LegalDocumentResponse, current_slug: String) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let title = doc.title.clone();
    let content = doc.content.clone();
    let excerpt = doc.excerpt.clone().unwrap_or_default();
    let version = doc.version.clone();
    let effective = format_date(&doc.effective_date);
    let updated_display = doc
        .updated_at
        .split('T')
        .next()
        .unwrap_or(&doc.updated_at)
        .to_string();

    view! {
        <article class=format!("{LEGAL_BODY} space-y-8")>
            <header class="space-y-5 text-center">
                <p class="font-mono text-xs font-medium tracking-wider uppercase text-sage-light">
                    {move || translate(i18n.locale.get(), "legal.kicker")}
                </p>
                <h1 class="text-[2rem] sm:text-[2.5rem] md:text-[2.75rem] font-semibold leading-[1.12] tracking-[-0.02em] text-hero">
                    {title}
                </h1>

                <div class="flex items-center justify-center gap-[0.45rem 0.65rem] text-sm text-sage-light">
                    {version.map(|v| view! {
                        <span class="inline-flex items-center gap-[0.35rem] py-[0.28rem] px-2.5 rounded-full border border-line/70 bg-[color-mix(in_srgb,var(--color-canvas-muted)55%,transparent)] font-mono text-[0.6875rem] font-medium tracking-[0.04em] uppercase text-sage">
                            {move || translate(i18n.locale.get(), "legal.version")}
                            <span class="tabular-nums normal-case tracking-normal">{v}</span>
                        </span>
                    })}
                    {effective.map(|d| view! {
                        <span class="inline-flex items-center gap-[0.35rem] py-[0.28rem] px-2.5 rounded-full border border-line/70 bg-[color-mix(in_srgb,var(--color-canvas-muted)55%,transparent)] font-mono text-[0.6875rem] font-medium tracking-[0.04em] uppercase text-sage">
                            {move || translate(i18n.locale.get(), "legal.effective")}
                            <span class="tabular-nums normal-case tracking-normal">{d}</span>
                        </span>
                    })}
                    <span class="inline-flex items-center gap-[0.35rem] py-[0.28rem] px-2.5 rounded-full border border-line/70 bg-[color-mix(in_srgb,var(--color-canvas-muted)55%,transparent)] font-mono text-[0.6875rem] font-medium tracking-[0.04em] uppercase text-sage">
                        {move || translate(i18n.locale.get(), "legal.updated")}
                        <span class="tabular-nums normal-case tracking-normal">{updated_display}</span>
                    </span>
                </div>
            </header>

            {(doc.locale_fallback).then(|| view! {
                <p class="text-sm text-sage-light text-center px-4 py-2 rounded-xl border border-line/80 bg-canvas-muted/60">
                    {move || translate(i18n.locale.get(), "legal.fallback")}
                </p>
            })}

            {(!excerpt.is_empty()).then(|| view! {
                <p class="text-xl font-light leading-relaxed text-sage-dark text-center">{excerpt}</p>
            })}

            <hr class="h-px bg-line border-0" />

            <div class="text-[1.0625rem] font-normal leading-relaxed text-sage-dark" inner_html=content />

            <hr class="h-px bg-line border-0" />

            <footer class="flex items-center justify-between gap-[1rem 1.5rem] pt-8">
                <LegalRelatedLinks current_slug=current_slug />
                <A
                    href=move || i18n.localize("/")
                    attr:class="inline-flex items-center gap-[0.35rem] text-sm font-medium text-sage-light no-underline transition-all"
                >
                    "← "
                    {move || translate(i18n.locale.get(), "nav.back")}
                </A>
            </footer>
        </article>
    }
}
