use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::use_params;
use leptos_router::params::Params;

use crate::api::{ApiClient, LegalDocumentResponse};
use crate::i18n::{I18n, translate};
use crate::soft_load::{await_min_skeleton, loading_started};

const LEGAL_SHELL: &str = "w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px]";
const LEGAL_SHELL_Y: &str = "pt-16 sm:pt-20 md:pt-24 lg:pt-28 pb-12 sm:pb-16 md:pb-20 lg:pb-24";
const LEGAL_BODY: &str = "max-w-3xl mx-auto w-full";

const LEGAL_STYLES: &str = r#"
.legal-editorial {
  --legal-mono: "IBM Plex Mono", ui-monospace, monospace;
  --legal-radius-sm: 0.6rem;
}

.legal-hairline {
  height: 1px;
  background: var(--color-line);
  border: none;
}

.legal-kicker {
  font-family: var(--legal-mono);
  font-size: 0.75rem;
  font-weight: 500;
  letter-spacing: 0.1em;
  text-transform: uppercase;
  color: var(--color-sage-light);
}

.legal-body-light {
  font-weight: 300;
  line-height: 1.7;
  color: var(--color-sage);
}

.legal-skel {
  background: linear-gradient(
    100deg,
    color-mix(in srgb, var(--color-line) 45%, transparent) 20%,
    color-mix(in srgb, var(--color-line) 28%, transparent) 45%,
    color-mix(in srgb, var(--color-line) 45%, transparent) 70%
  );
  background-size: 200% 100%;
  animation: legal-shimmer 1.35s ease-in-out infinite;
  border-radius: var(--legal-radius-sm);
}

@keyframes legal-shimmer {
  0% { background-position: 100% 0; }
  100% { background-position: -100% 0; }
}

.legal-empty-state {
  padding: 5rem 0;
  text-align: center;
}

.legal-meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: center;
  gap: 0.45rem 0.65rem;
  font-size: 0.875rem;
  color: var(--color-sage-light);
}

.legal-meta-chip {
  display: inline-flex;
  align-items: center;
  gap: 0.35rem;
  padding: 0.28rem 0.65rem;
  border-radius: 999px;
  border: 1px solid color-mix(in srgb, var(--color-line) 80%, transparent);
  background: color-mix(in srgb, var(--color-canvas-muted) 55%, transparent);
  font-family: var(--legal-mono);
  font-size: 0.6875rem;
  font-weight: 500;
  letter-spacing: 0.04em;
  text-transform: uppercase;
  color: var(--color-sage);
}

.legal-meta-sep {
  opacity: 0.45;
  user-select: none;
}

.legal-lede {
  font-size: 1.25rem;
  font-weight: 300;
  line-height: 1.72;
  color: var(--color-sage-dark);
  text-align: center;
}

.legal-content {
  font-size: 1.0625rem;
  font-weight: 400;
  line-height: 1.85;
  color: var(--color-sage-dark);
}

.legal-content > h1:first-child {
  display: none;
}

.legal-content :is(p, ul, ol, blockquote, pre) {
  margin-bottom: 1.5rem;
}

.legal-content :is(h2, h3, h4) {
  margin-top: 2.75rem;
  margin-bottom: 1rem;
  font-weight: 600;
  letter-spacing: -0.03em;
  color: var(--color-hero);
  line-height: 1.2;
  scroll-margin-top: 6rem;
}

.legal-content h2 {
  font-size: 1.5rem;
  padding-bottom: 0.55rem;
  border-bottom: 1px solid color-mix(in srgb, var(--color-line) 70%, transparent);
}

.legal-content h3 {
  font-size: 1.2rem;
}

.legal-content h4 {
  font-family: var(--legal-mono);
  font-size: 0.75rem;
  font-weight: 500;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  color: var(--color-sage);
}

.legal-content > :first-child {
  margin-top: 0;
}

.legal-content a {
  color: var(--color-brand);
  text-decoration: underline;
  text-underline-offset: 3px;
  text-decoration-color: color-mix(in srgb, var(--color-brand) 35%, transparent);
  transition: text-decoration-color 150ms ease;
}

.legal-content a:hover {
  text-decoration-color: var(--color-brand);
}

.legal-content strong {
  font-weight: 600;
  color: var(--color-hero);
}

.legal-content blockquote {
  margin: 2rem 0;
  padding: 1rem 0 1rem 1.25rem;
  border-left: 2px solid var(--color-brand);
  color: var(--color-sage);
  font-style: italic;
}

.legal-content :is(ul, ol) {
  padding-inline-start: 1.35rem;
}

.legal-content li {
  margin-bottom: 0.45rem;
}

.legal-content li::marker {
  color: var(--color-sage-light);
}

.legal-content pre {
  overflow-x: auto;
  padding: 1.1rem 1.35rem;
  border-radius: var(--legal-radius-sm);
  background: color-mix(in srgb, var(--color-canvas-elevated) 80%, transparent);
  border: 1px solid color-mix(in srgb, var(--color-line) 75%, transparent);
  font-size: 0.9rem;
}

.legal-content code {
  font-family: var(--legal-mono);
  font-size: 0.84em;
}

.legal-content pre code {
  font-size: inherit;
}

.legal-content hr {
  margin: 2.75rem 0;
  border: none;
  height: 1px;
  background: var(--color-line);
}

.legal-content table {
  width: 100%;
  margin: 1.75rem 0;
  border-collapse: collapse;
  font-size: 0.9375rem;
}

.legal-content th,
.legal-content td {
  padding: 0.65rem 0.85rem;
  border: 1px solid color-mix(in srgb, var(--color-line) 80%, transparent);
  text-align: start;
}

.legal-content th {
  font-weight: 600;
  color: var(--color-hero);
  background: color-mix(in srgb, var(--color-canvas-muted) 60%, transparent);
}

.legal-footer {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 1rem 1.5rem;
  padding-top: 2rem;
}

.legal-related {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem 1rem;
}

.legal-related-label {
  font-family: var(--legal-mono);
  font-size: 0.6875rem;
  font-weight: 500;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--color-sage-light);
}

.legal-related-link {
  font-size: 0.9375rem;
  font-weight: 500;
  color: var(--color-brand);
  text-decoration: none;
  border-bottom: 1px solid color-mix(in srgb, var(--color-brand) 25%, transparent);
  transition: border-color 150ms ease, color 150ms ease;
}

.legal-related-link:hover {
  border-bottom-color: var(--color-brand);
}

.legal-back-link {
  display: inline-flex;
  align-items: center;
  gap: 0.35rem;
  font-size: 0.875rem;
  font-weight: 500;
  color: var(--color-sage-light);
  text-decoration: none;
  transition: color 150ms ease;
}

.legal-back-link:hover {
  color: var(--color-brand);
}
"#;

#[component]
fn LegalStyles() -> impl IntoView {
    view! { <style>{LEGAL_STYLES}</style> }
}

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
        <section class="legal-editorial w-full">
            <LegalStyles />
            <div class=format!("{LEGAL_SHELL} {LEGAL_SHELL_Y}")>
                {move || if loading.get() {
                    view! { <LegalLoadingSkeleton /> }.into_any()
                } else if error.get() {
                    let slug_display = slug();
                    view! {
                        <div class="legal-empty-state state-reveal">
                            <div class="state-card">
                                <div class="state-card-icon" aria-hidden="true">
                                    <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75">
                                        <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/>
                                        <path d="M14 2v6h6M9 13h6M9 17h6"/>
                                    </svg>
                                </div>
                                <p class="state-card-title">
                                    {move || translate(i18n.locale.get(), "legal.error")}
                                </p>
                                <p class="state-card-body">
                                    {move || translate(i18n.locale.get(), "legal.error_hint")}
                                </p>
                                <p class="text-sage-faint text-sm font-mono">{slug_display}</p>
                                <div class="state-card-action flex flex-col sm:flex-row items-center justify-center gap-3">
                                    <button
                                        type="button"
                                        class="state-retry-btn"
                                        on:click=move |_| retry.run(())
                                    >
                                        {move || translate(i18n.locale.get(), "legal.action.retry")}
                                    </button>
                                    <A
                                        href=move || i18n.localize("/")
                                        attr:class="legal-back-link"
                                    >
                                        "← "
                                        {move || translate(i18n.locale.get(), "nav.back")}
                                    </A>
                                </div>
                            </div>
                        </div>
                    }.into_any()
                } else if let Some(doc) = document.get() {
                    let current_slug = slug();
                    view! {
                        <div class="content-reveal">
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
                <div class="legal-skel h-3 w-16"></div>
            </div>
            <div class="legal-skel h-10 w-4/5 mx-auto"></div>
            <div class="flex justify-center gap-2 pt-1">
                <div class="legal-skel h-6 w-20 rounded-full"></div>
                <div class="legal-skel h-6 w-28 rounded-full"></div>
            </div>
            <div class="space-y-3 pt-4">
                <div class="legal-skel h-3 w-full"></div>
                <div class="legal-skel h-3 w-full"></div>
                <div class="legal-skel h-3 w-5/6 mx-auto"></div>
            </div>
            <hr class="legal-hairline" />
            <div class="space-y-3">
                <div class="legal-skel h-3 w-full"></div>
                <div class="legal-skel h-3 w-full"></div>
                <div class="legal-skel h-3 w-11/12"></div>
                <div class="legal-skel h-3 w-full"></div>
                <div class="legal-skel h-3 w-4/5"></div>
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
        <div class="legal-related">
            <span class="legal-related-label">
                {move || translate(i18n.locale.get(), "legal.related")}
            </span>
            {links
                .into_iter()
                .map(|(slug, label_key)| {
                    let href = move || i18n.localize(&format!("/legal/{slug}"));
                    view! {
                        <A href=href attr:class="legal-related-link">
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
                <p class="legal-kicker">
                    {move || translate(i18n.locale.get(), "legal.kicker")}
                </p>
                <h1 class="text-[2rem] sm:text-[2.5rem] md:text-[2.75rem] font-semibold leading-[1.12] tracking-[-0.02em] text-hero">
                    {title}
                </h1>

                <div class="legal-meta">
                    {version.map(|v| view! {
                        <span class="legal-meta-chip">
                            {move || translate(i18n.locale.get(), "legal.version")}
                            <span class="tabular-nums normal-case tracking-normal">{v}</span>
                        </span>
                    })}
                    {effective.map(|d| view! {
                        <span class="legal-meta-chip">
                            {move || translate(i18n.locale.get(), "legal.effective")}
                            <span class="tabular-nums normal-case tracking-normal">{d}</span>
                        </span>
                    })}
                    <span class="legal-meta-chip">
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
                <p class="legal-lede">{excerpt}</p>
            })}

            <hr class="legal-hairline" />

            <div class="legal-content" inner_html=content />

            <hr class="legal-hairline" />

            <footer class="legal-footer">
                <LegalRelatedLinks current_slug=current_slug />
                <A
                    href=move || i18n.localize("/")
                    attr:class="legal-back-link"
                >
                    "← "
                    {move || translate(i18n.locale.get(), "nav.back")}
                </A>
            </footer>
        </article>
    }
}
