use leptos::ev;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::{use_params, use_query_map};
use leptos_router::params::Params;

use crate::api::{
    ApiClient, PaginatedPostsResponse, PostResponse, PostSummaryResponse, TagResponse,
};
use crate::components::RevealButton;
use crate::i18n::{set_document_title, I18n, translate};
use crate::soft_load::{await_min_skeleton, loading_started};

const NEWS_SHELL: &str = "w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px]";
const NEWS_HEADER_Y: &str = "pt-16 sm:pt-20 md:pt-24 lg:pt-28 pb-6 sm:pb-8 md:pb-10";
const NEWS_CONTENT_Y: &str = "pb-6 sm:pb-10 md:pb-12 lg:pb-14";
const NEWS_HEADLINE: &str = "w-full max-w-none sm:max-w-[36rem] md:max-w-[38rem] lg:max-w-[36rem] xl:max-w-[38rem] text-[2.375rem] sm:text-[2.625rem] md:text-[2.875rem] lg:text-[3.125rem] xl:text-[3.375rem] font-semibold leading-[1.14] sm:leading-[1.12] lg:leading-[1.15] tracking-[-0.02em] lg:tracking-[-0.025em] text-left text-hero";
const NEWS_PANEL: &str = "news-hero-panel block w-full rounded-2xl border border-line bg-canvas-muted overflow-hidden";
const NEWS_POST_BODY: &str = "max-w-5xl mx-auto w-full";

const PER_PAGE: i64 = 12;

/// -----------------------------------------------------------------------
/// Design direction, third pass: "editorial feed"
///
/// Borrowed structurally (not visually — same color tokens throughout):
///   - OpenAI /news    -> dense, flat, uniform thumbnails, a media
///                        show/hide toggle, tab-style category filter
///   - Notion /news    -> text-forward rows (not cards), one-line
///                        category eyebrow, author credit line with
///                        avatar, numbered pagination
///
/// What this drops from the previous pass: card shadows, rounded
/// "soft surface" panels, pill-heavy chrome. What replaces it: thin
/// dividers, flat rows, and typography doing most of the work.
/// -----------------------------------------------------------------------
const NEWS_STYLES: &str = r#"
.news-editorial {
  --news-mono: "IBM Plex Mono", ui-monospace, monospace;
  --news-radius-sm: 0.6rem;
  --news-radius-md: 1rem;
}

.news-stats {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
  margin-top: 1.5rem;
}

@media (min-width: 640px) {
  .news-stats {
    margin-top: 2rem;
  }
}

.news-stat-pill {
  display: inline-flex;
  align-items: center;
  gap: 0.45rem;
  padding: 0.45rem 0.8rem;
  border-radius: 999px;
  border: 1px solid var(--color-line);
  background: var(--color-canvas);
  font-family: var(--news-mono);
  font-size: 0.6875rem;
  font-weight: 600;
  letter-spacing: 0.04em;
  color: var(--color-sage);
}

.news-stat-pill strong {
  font-weight: 600;
  color: var(--color-hero);
}

.news-hero-panel {
  padding: 1rem;
  border-radius: 1rem;
  animation: news-panel-in 1.1s cubic-bezier(0.16, 1, 0.3, 1) 180ms both;
}

@media (min-width: 640px) {
  .news-hero-panel {
    padding: 2rem;
    min-height: 0;
  }
}

@media (min-width: 1024px) {
  .news-hero-panel {
    padding: 2.5rem;
  }
}

@keyframes news-panel-in {
  from {
    opacity: 0;
    transform: translateY(8px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

.news-hairline {
  height: 1px;
  background: var(--color-line);
  border: none;
}

/* ---------- header ---------- */
.news-kicker {
  font-family: var(--news-mono);
  font-size: 0.75rem;
  font-weight: 500;
  letter-spacing: 0.1em;
  text-transform: uppercase;
  color: var(--color-sage-light);
}
.news-body-light {
  font-weight: 300;
  line-height: 1.7;
  color: var(--color-sage);
}

/* ---------- toolbar: tabs + search + media toggle ---------- */
.news-toolbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 1rem 1.5rem;
}
.news-tabs {
  display: flex;
  align-items: center;
  gap: 1.5rem;
  overflow-x: auto;
  scrollbar-width: none;
}
.news-tabs::-webkit-scrollbar {
  display: none;
}
.news-tab {
  flex-shrink: 0;
  padding-bottom: 0.15rem;
  font-size: 0.875rem;
  font-weight: 500;
  color: var(--color-sage-light);
  text-decoration: none;
  border-bottom: 2px solid transparent;
  white-space: nowrap;
  transition: color 150ms ease, border-color 150ms ease;
}
.news-tab:hover {
  color: var(--color-sage-dark);
}
.news-tab--active {
  color: var(--color-brand);
  border-bottom-color: var(--color-brand);
}

.news-toolbar-right {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  margin-left: auto;
}
.news-search-wrap {
  display: inline-flex;
  align-items: center;
  flex-direction: row-reverse;
  gap: 0.55rem;
}
.news-search-toggle {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 2.15rem;
  height: 2.15rem;
  flex-shrink: 0;
  color: var(--color-sage-light);
  background: transparent;
  border: 1px solid var(--color-line);
  border-radius: var(--news-radius-sm);
  transition: color 150ms ease, border-color 150ms ease, background 150ms ease;
}
.news-search-toggle:hover,
.news-search-toggle--active {
  color: var(--color-brand);
  border-color: color-mix(in srgb, var(--color-brand) 45%, var(--color-line));
}
.news-search-toggle--active {
  background: color-mix(in srgb, var(--color-brand) 8%, transparent);
}
.news-search-box {
  display: flex;
  align-items: center;
  width: 0;
  opacity: 0;
  overflow: hidden;
  border-bottom: 1px solid transparent;
  padding-bottom: 0.3rem;
  pointer-events: none;
  transition:
    width 280ms cubic-bezier(0.4, 0, 0.2, 1),
    opacity 200ms ease,
    border-color 150ms ease;
}
.news-search-wrap--open .news-search-box {
  width: 10.5rem;
  opacity: 1;
  border-bottom-color: var(--color-line);
  pointer-events: auto;
}
.news-search-wrap--open .news-search-box:focus-within {
  border-color: var(--color-brand);
}
@media (min-width: 640px) {
  .news-search-wrap--open .news-search-box {
    width: 13.5rem;
  }
}
.news-search-field {
  border: none;
  background: transparent;
  outline: none;
  font-size: 0.8125rem;
  color: var(--color-brand);
  width: 100%;
  min-width: 0;
}
.news-search-field::placeholder {
  color: var(--color-sage-faint);
}

.news-media-toggle {
  display: inline-flex;
  align-items: center;
  gap: 0.4rem;
  font-family: var(--news-mono);
  font-size: 0.6875rem;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  color: var(--color-sage-light);
  background: transparent;
  border: 1px solid var(--color-line);
  border-radius: var(--news-radius-sm);
  padding: 0.4rem 0.65rem;
  transition: color 150ms ease, border-color 150ms ease;
}
.news-media-toggle:hover {
  color: var(--color-brand);
  border-color: color-mix(in srgb, var(--color-brand) 45%, var(--color-line));
}
.news-media-toggle-dot {
  width: 0.4rem;
  height: 0.4rem;
  border-radius: 50%;
  background: var(--color-sage-faint);
}
.news-media-toggle--on .news-media-toggle-dot {
  background: var(--color-brand);
}

/* ---------- active filter strip ---------- */
.news-active-filter {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  font-size: 0.8125rem;
  color: var(--color-sage);
}
.news-active-filter a {
  color: var(--color-brand);
  text-decoration: underline;
  text-underline-offset: 3px;
}

/* ---------- author credit ---------- */
.news-avatar {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 1.6rem;
  height: 1.6rem;
  border-radius: 50%;
  font-family: var(--news-mono);
  font-size: 0.625rem;
  font-weight: 600;
  color: var(--color-brand);
  background: color-mix(in srgb, var(--color-brand) 14%, var(--color-canvas-elevated));
  flex-shrink: 0;
}
.news-credit {
  display: flex;
  align-items: center;
  gap: 0.55rem;
  font-size: 0.75rem;
  color: var(--color-sage-light);
}
.news-credit-sep {
  opacity: 0.5;
}

/* ---------- feed grid (3 per row after featured) ---------- */
.news-feed {
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 1.75rem;
  padding-top: 0.25rem;
}
@media (min-width: 640px) {
  .news-feed {
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 1.75rem 1.5rem;
  }
}
@media (min-width: 1024px) {
  .news-feed {
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 2rem 1.75rem;
  }
}
.news-row-story {
  display: flex;
  flex-direction: column;
  height: 100%;
  min-width: 0;
  text-decoration: none;
}
.news-row-media {
  aspect-ratio: 4 / 3;
  overflow: hidden;
  border-radius: 1rem;
  background: var(--color-canvas-elevated);
  margin-bottom: 1rem;
}
.news-row-media img {
  display: block;
  width: 100%;
  height: 100%;
  object-fit: cover;
  object-position: center;
  transition: transform 400ms ease;
}
.news-row-story:hover .news-row-media img {
  transform: scale(1.03);
}
.news-row-media-fallback {
  display: flex;
  height: 100%;
  width: 100%;
  align-items: flex-end;
  padding: 1.25rem;
}
.news-row-eyebrow {
  display: block;
  font-family: var(--news-mono);
  font-size: 0.6875rem;
  font-weight: 600;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--color-brand);
  margin-bottom: 0.55rem;
}
.news-row-story-body {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-width: 0;
}
.news-row-story-title {
  font-size: 1.0625rem;
  font-weight: 600;
  letter-spacing: -0.02em;
  line-height: 1.3;
  color: var(--color-hero);
  margin-bottom: 0.5rem;
  transition: color 150ms ease;
}
@media (min-width: 640px) {
  .news-row-story-title {
    font-size: 1.125rem;
  }
}
.news-row-story:hover .news-row-story-title {
  color: var(--color-brand);
}
.news-row-story-excerpt {
  font-size: 0.875rem;
  font-weight: 300;
  line-height: 1.55;
  color: var(--color-sage);
  margin-bottom: 0.75rem;
  display: -webkit-box;
  -webkit-line-clamp: 3;
  -webkit-box-orient: vertical;
  overflow: hidden;
}
.news-row-story .news-credit {
  margin-top: auto;
  padding-top: 0.35rem;
  flex-wrap: wrap;
  row-gap: 0.25rem;
  font-size: 0.6875rem;
}
.news-row-story .news-avatar {
  width: 1.35rem;
  height: 1.35rem;
  font-size: 0.5625rem;
}
.news-row-stat {
  font-family: var(--news-mono);
  font-size: 0.6875rem;
  color: var(--color-sage-faint);
}

/* ---------- featured story (first post) ---------- */
.news-story {
  display: block;
  text-decoration: none;
  padding-bottom: 2.5rem;
  margin-bottom: 0.5rem;
  border-bottom: 1px solid var(--color-line);
}
.news-story-media {
  aspect-ratio: 21 / 9;
  overflow: hidden;
  border-radius: 1rem;
  background: var(--color-canvas-elevated);
  margin-bottom: 1.75rem;
}
.news-story-media img {
  display: block;
  width: 100%;
  height: 100%;
  object-fit: cover;
  transition: transform 400ms ease;
}
.news-story:hover .news-story-media img {
  transform: scale(1.03);
}
.news-story-media-fallback {
  display: flex;
  height: 100%;
  width: 100%;
  align-items: flex-end;
  padding: 1.5rem;
}
.news-story-title {
  font-size: 1.85rem;
  font-weight: 600;
  letter-spacing: -0.02em;
  line-height: 1.15;
  color: var(--color-hero);
  margin-bottom: 0.85rem;
}
@media (min-width: 640px) {
  .news-story-title {
    font-size: 2.35rem;
  }
}
.news-story-excerpt {
  font-size: 1.0625rem;
  font-weight: 300;
  line-height: 1.65;
  color: var(--color-sage);
  max-width: 62ch;
  margin-bottom: 1.1rem;
  display: -webkit-box;
  -webkit-line-clamp: 3;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

/* ---------- empty / error ---------- */
.news-empty-state {
  padding: 5rem 0;
  text-align: center;
}



/* ---------- pagination ---------- */
.news-pagination {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 0.4rem;
  padding-top: 2.5rem;
}
.news-page-num {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 1.85rem;
  height: 1.85rem;
  font-family: var(--news-mono);
  font-size: 0.75rem;
  color: var(--color-sage-light);
  border-radius: 50%;
  transition: color 150ms ease, background 150ms ease;
}
.news-page-num:hover {
  color: var(--color-brand);
}
.news-page-num--active {
  color: var(--color-canvas-elevated);
  background: var(--color-brand);
}
.news-page-arrow {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 1.85rem;
  height: 1.85rem;
  color: var(--color-sage-light);
  transition: color 150ms ease;
}
.news-page-arrow:hover:not(:disabled) {
  color: var(--color-brand);
}
.news-page-arrow:disabled {
  opacity: 0.3;
  pointer-events: none;
}

/* ---------- skeletons ---------- */
.news-skel {
  background: linear-gradient(
    100deg,
    color-mix(in srgb, var(--color-line) 45%, transparent) 20%,
    color-mix(in srgb, var(--color-line) 85%, transparent) 40%,
    color-mix(in srgb, var(--color-line) 45%, transparent) 60%
  );
  background-size: 200% 100%;
  animation: news-shimmer 1.6s ease-in-out infinite;
  border-radius: var(--news-radius-sm);
}
@keyframes news-shimmer {
  0% { background-position: 150% 0; }
  100% { background-position: -50% 0; }
}

/* ---------- post detail ---------- */
.news-post-title {
  font-size: 2.375rem;
  font-weight: 600;
  line-height: 1.14;
  letter-spacing: -0.02em;
  color: var(--color-hero);
  text-align: center;
  text-wrap: balance;
}

@media (min-width: 640px) {
  .news-post-title {
    font-size: 2.875rem;
    line-height: 1.12;
  }
}

@media (min-width: 1024px) {
  .news-post-title {
    font-size: 3.125rem;
    letter-spacing: -0.025em;
  }
}

.news-post-hero {
  width: 100%;
  margin-bottom: 2rem;
}
.news-post-media {
  aspect-ratio: 16 / 7;
  overflow: hidden;
  border-radius: 1rem;
  width: 100%;
}
@media (min-width: 640px) {
  .news-post-media {
    aspect-ratio: 21 / 8;
  }
}
.news-post-media img {
  display: block;
  width: 100%;
  height: 100%;
  object-fit: cover;
}
.news-back {
  display: inline-flex;
  align-items: center;
  gap: 0.4rem;
  font-size: 0.8125rem;
  font-weight: 500;
  color: var(--color-sage-light);
  text-decoration: none;
  transition: color 150ms ease, gap 150ms ease;
}
.news-back:hover {
  color: var(--color-brand);
  gap: 0.6rem;
}
.news-post-meta {
  font-size: 0.9375rem;
}
.news-tag-line {
  display: flex;
  flex-wrap: wrap;
  gap: 0.45rem 1rem;
  font-family: var(--news-mono);
  font-size: 0.75rem;
  font-weight: 600;
  letter-spacing: 0.06em;
  text-transform: uppercase;
}
.news-tag-line a {
  color: var(--color-brand);
  text-decoration: none;
}
.news-tag-line a:hover {
  text-decoration: underline;
  text-underline-offset: 3px;
}
.news-lede {
  font-size: 1.3125rem;
  font-weight: 300;
  line-height: 1.72;
  color: var(--color-sage);
  font-style: italic;
  padding-left: 1.1rem;
  border-left: 2px solid var(--color-brand);
}
.news-prose {
  max-width: 42rem;
  margin-inline: auto;
  padding: 0.25rem 0 3rem;
}
.news-content {
  font-size: 1.125rem;
  font-weight: 300;
  line-height: 1.82;
  color: var(--color-sage-dark);
  text-wrap: pretty;
}
.news-content > p:first-of-type::first-letter {
  float: left;
  margin: 0.06em 0.18em 0 0;
  font-size: 3.75rem;
  line-height: 0.78;
  font-weight: 600;
  letter-spacing: -0.04em;
  color: var(--color-brand);
}
.news-content :is(p, ul, ol, blockquote, pre) {
  margin-bottom: 1.6rem;
}
.news-content :is(h2, h3, h4) {
  font-weight: 600;
  letter-spacing: -0.03em;
  color: var(--color-hero);
  line-height: 1.22;
}
.news-content h2 {
  margin-top: 3rem;
  margin-bottom: 0.9rem;
  font-size: 1.5rem;
  padding-top: 1.5rem;
  border-top: 1px solid var(--color-line);
}
.news-content h3 {
  margin-top: 2.25rem;
  margin-bottom: 0.75rem;
  font-size: 1.25rem;
}
.news-content h4 {
  margin-top: 2rem;
  margin-bottom: 0.65rem;
  font-family: var(--news-mono);
  font-size: 0.6875rem;
  font-weight: 500;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  color: var(--color-sage-light);
}
.news-content > :first-child {
  margin-top: 0;
}
.news-content > h2:first-child {
  padding-top: 0;
  border-top: none;
}
.news-content strong {
  font-weight: 600;
  color: var(--color-hero);
}
.news-content a {
  color: var(--color-brand);
  text-decoration: underline;
  text-underline-offset: 3px;
  text-decoration-color: color-mix(in srgb, var(--color-brand) 30%, transparent);
  transition: text-decoration-color 150ms ease;
}
.news-content a:hover {
  text-decoration-color: var(--color-brand);
}
.news-content blockquote {
  margin: 2rem 0;
  padding-left: 1.25rem;
  border-left: 2px solid var(--color-brand);
  color: var(--color-sage);
  font-style: italic;
  font-weight: 300;
}
.news-content blockquote p:last-child {
  margin-bottom: 0;
}
.news-content img {
  display: block;
  max-width: 100%;
  height: auto;
  margin: 2rem 0;
  border-radius: var(--news-radius-md);
}
.news-content :is(ul, ol) {
  padding-inline-start: 1.35rem;
}
.news-content li {
  margin-bottom: 0.45rem;
}
.news-content li::marker {
  color: var(--color-brand);
}
.news-content pre {
  overflow-x: auto;
  padding: 1.1rem 1.35rem;
  border-radius: var(--news-radius-sm);
  background: var(--color-canvas-elevated);
  font-family: var(--news-mono);
  font-size: 0.8125rem;
  line-height: 1.65;
}
.news-content code {
  font-family: var(--news-mono);
  font-size: 0.84em;
}
.news-content :not(pre) > code {
  padding: 0.1em 0.35em;
  border-radius: 0.3rem;
  background: color-mix(in srgb, var(--color-brand) 5%, var(--color-canvas-elevated));
}
.news-content pre code {
  font-size: inherit;
  padding: 0;
  background: transparent;
}
.news-content hr {
  margin: 2.75rem 0;
  border: none;
  height: 1px;
  background: var(--color-line);
}
"#;

#[component]
fn NewsStyles() -> impl IntoView {
    view! {
        <style>{NEWS_STYLES}</style>
    }
}

#[component]
fn NewsStatsRow(total_posts: Signal<Option<i64>>, tag_count: Signal<Option<usize>>) -> impl IntoView {
    let i18n = I18n::use_ctx();

    view! {
        <div class="news-stats">
            {move || total_posts.get().map(|count| view! {
                <span class="news-stat-pill">
                    <span>{translate(i18n.locale.get(), "news.stats.published")}</span>
                    <strong>{count.to_string()}</strong>
                </span>
            })}
            {move || tag_count.get().map(|count| view! {
                <span class="news-stat-pill">
                    <span>{translate(i18n.locale.get(), "news.stats.topics")}</span>
                    <strong>{count.to_string()}</strong>
                </span>
            })}
        </div>
    }
}

#[component]
fn NewsMainHeader(total_posts: Signal<Option<i64>>, tag_count: Signal<Option<usize>>) -> impl IntoView {
    let i18n = I18n::use_ctx();

    view! {
        <header class="w-full min-w-0 flex flex-col items-start lg:flex-row lg:items-end lg:justify-between lg:gap-x-12 xl:gap-x-16">
            <div class="space-y-4 sm:space-y-5 max-w-none sm:max-w-[36rem] md:max-w-[38rem]">
                <h1 class=NEWS_HEADLINE>
                    {move || translate(i18n.locale.get(), "news.title")}
                </h1>
                <p class="text-sage-light text-sm sm:text-base leading-relaxed max-w-2xl">
                    {move || translate(i18n.locale.get(), "news.subtitle_detail")}
                </p>
                <NewsStatsRow total_posts=total_posts tag_count=tag_count />
            </div>
        </header>
    }
}

fn format_date(value: &Option<String>) -> String {
    value
        .as_ref()
        .and_then(|s| s.split('T').next())
        .unwrap_or("—")
        .to_string()
}

fn pick_image(cover: &Option<String>, og: &Option<String>) -> Option<String> {
    cover
        .clone()
        .filter(|s| !s.is_empty())
        .or_else(|| og.clone().filter(|s| !s.is_empty()))
}

fn author_label(email: &str) -> String {
    email.split('@').next().unwrap_or(email).to_string()
}

fn author_initials(email: &str) -> String {
    let name = author_label(email);
    let mut chars = name.chars();
    match (chars.next(), name.len()) {
        (Some(first), len) if len > 1 => {
            let second = name.chars().nth(1).unwrap_or(first);
            format!("{}{}", first, second).to_uppercase()
        }
        (Some(first), _) => first.to_uppercase().to_string(),
        _ => "·".to_string(),
    }
}

/// Builds a small sliding window of page numbers around the current page,
/// e.g. current=6 total=20 -> [4, 5, 6, 7, 8]. Mirrors Notion's numbered
/// pagination rather than a bare prev/next control.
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
fn Avatar(email: String) -> impl IntoView {
    let initials = author_initials(&email);
    view! { <span class="news-avatar" aria-hidden="true">{initials}</span> }
}

#[component]
fn Credit(author_email: String, read_time: i32, views: i64) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let name = author_label(&author_email);

    view! {
        <div class="news-credit">
            <Avatar email=author_email />
            <span>{name}</span>
            <span class="news-credit-sep">"·"</span>
            <span class="tabular-nums">
                {read_time}
                " "
                {move || translate(i18n.locale.get(), "news.min_read")}
            </span>
            <span class="news-credit-sep">"·"</span>
            <span class="tabular-nums">
                {views}
                " "
                {move || translate(i18n.locale.get(), "news.views")}
            </span>
        </div>
    }
}

#[component]
fn PostRow(post: PostSummaryResponse, show_media: Signal<bool>) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let href = post.slug.clone();
    let author_email = post.author.email.clone();
    let cover = pick_image(&post.cover_image, &post.og_image);
    let excerpt = post.excerpt.clone().unwrap_or_default();
    let title = post.title.clone();
    let eyebrow = post.tags.first().map(|t| t.name.clone());
    let read_time = post.read_time_minutes;
    let views = post.views;
    let image_url = cover.filter(|s| !s.is_empty());
    let image_alt = title.clone();

    view! {
        <A
            href=move || i18n.localize(&format!("/news/{href}"))
            attr:class="news-row-story group"
        >
            {move || show_media.get().then(|| view! {
                <div class="news-row-media rounded-2xl">
                    {image_url.as_ref().map(|url| view! {
                        <img
                            src=url.clone()
                            alt=image_alt.clone()
                            loading="lazy"
                            decoding="async"
                            referrerpolicy="no-referrer"
                        />
                    })}
                    {image_url.is_none().then(|| view! {
                        <div class="news-row-media-fallback">
                            <span class="news-kicker">"Nexxupp"</span>
                        </div>
                    })}
                </div>
            })}
            <div class="news-row-story-body">
                {eyebrow.clone().map(|name| view! { <span class="news-row-eyebrow">{name}</span> })}
                <h3 class="news-row-story-title">{title.clone()}</h3>
                {(!excerpt.is_empty()).then(|| view! {
                    <p class="news-row-story-excerpt">{excerpt.clone()}</p>
                })}
                <Credit author_email=author_email read_time=read_time views=views />
            </div>
        </A>
    }
}

#[component]
fn FeaturedStory(post: PostSummaryResponse) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let href = format!("/news/{}", post.slug);
    let author_email = post.author.email.clone();
    let cover = pick_image(&post.cover_image, &post.og_image);
    let excerpt = post.excerpt.clone().unwrap_or_default();
    let title = post.title.clone();
    let eyebrow = post
        .tags
        .first()
        .map(|t| t.name.clone())
        .unwrap_or_else(|| "Nexxupp".to_string());
    let image_url = cover.filter(|s| !s.is_empty());
    let read_time = post.read_time_minutes;
    let views = post.views;

    view! {
        <article class="news-story">
            <div class="news-story-media rounded-2xl">
                {image_url.as_ref().map(|url| view! {
                    <img
                        src=url.clone()
                        alt=title.clone()
                        loading="lazy"
                        decoding="async"
                        referrerpolicy="no-referrer"
                        class="block w-full h-full object-cover object-center"
                    />
                })}
                {image_url.is_none().then(|| view! {
                    <div class="news-story-media-fallback">
                        <span class="news-kicker">
                            {move || translate(i18n.locale.get(), "news.kicker")}
                        </span>
                    </div>
                })}
            </div>
            <span class="news-row-eyebrow">{eyebrow}</span>
            <h2 class="news-story-title">{title.clone()}</h2>
            {(!excerpt.is_empty()).then(|| view! {
                <p class="news-story-excerpt">{excerpt}</p>
            })}
            <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4 sm:gap-6">
                <Credit author_email=author_email read_time=read_time views=views />
                <RevealButton
                    href=href
                    label_key="news.read_article"
                    class="shrink-0"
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
        <nav class="news-tabs" aria-label=move || translate(i18n.locale.get(), "news.categories")>
            <A
                href=move || i18n.localize("/news")
                attr:class=move || if active_all.is_empty() { "news-tab news-tab--active" } else { "news-tab" }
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
                        attr:class=move || if is_active { "news-tab news-tab--active" } else { "news-tab" }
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
            if open.get() {
                "news-search-wrap news-search-wrap--open"
            } else {
                "news-search-wrap"
            }
        }>
            <button
                type="button"
                class=move || {
                    if open.get() {
                        "news-search-toggle news-search-toggle--active"
                    } else {
                        "news-search-toggle"
                    }
                }
                on:click=move |_| open.update(|v| *v = !*v)
                aria-label=move || translate(i18n.locale.get(), "news.search")
                aria-expanded=move || open.get()
            >
                <SearchIcon />
            </button>

            <form on:submit=move |e| on_submit.run(e) class="news-search-box">
                <input
                    id="news-search"
                    type="search"
                    prop:value=move || value.get()
                    on:input=move |e| on_input.run(e)
                    placeholder=move || translate(i18n.locale.get(), "news.search_placeholder")
                    class="news-search-field"
                    aria-label=move || translate(i18n.locale.get(), "news.search")
                />
            </form>
        </div>
    }
}

#[component]
fn MediaToggle(show_media: RwSignal<bool>) -> impl IntoView {
    let i18n = I18n::use_ctx();

    view! {
        <button
            type="button"
            on:click=move |_| show_media.update(|v| *v = !*v)
            class=move || if show_media.get() { "news-media-toggle news-media-toggle--on" } else { "news-media-toggle" }
            aria-pressed=move || show_media.get()
        >
            <span class="news-media-toggle-dot"></span>
            {move || if show_media.get() {
                translate(i18n.locale.get(), "news.media_on")
            } else {
                translate(i18n.locale.get(), "news.media_off")
            }}
        </button>
    }
}

#[component]
fn NewsPagination(page: i64, total_pages: i64, on_page: Callback<i64>) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let window = pagination_window(page, total_pages);

    view! {
        {(total_pages > 1).then(|| view! {
            <nav class="news-pagination" aria-label=move || translate(i18n.locale.get(), "news.pagination")>
                <button
                    type="button"
                    disabled=move || page <= 1
                    on:click=move |_| { if page > 1 { on_page.run(page - 1); } }
                    class="news-page-arrow"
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
                            class=if is_active { "news-page-num news-page-num--active" } else { "news-page-num" }
                        >
                            {p}
                        </button>
                    }
                }).collect_view()}
                <button
                    type="button"
                    disabled=move || page >= total_pages
                    on:click=move |_| { if page < total_pages { on_page.run(page + 1); } }
                    class="news-page-arrow"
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
        <div class="news-feed" aria-busy="true" aria-live="polite">
            {(0..6).map(|_| view! {
                <div class="news-row-story">
                    <div class="news-skel rounded-2xl mb-4" style="aspect-ratio: 4/3;"></div>
                    <div class="space-y-2.5">
                        <div class="news-skel h-2 w-14"></div>
                        <div class="news-skel h-4 w-full"></div>
                        <div class="news-skel h-3 w-full"></div>
                        <div class="news-skel h-3 w-4/5"></div>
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
        <div class="news-empty-state state-reveal">
            <div class="state-card">
                <div class="state-card-icon" aria-hidden="true">
                    <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75">
                        <circle cx="12" cy="12" r="10"/>
                        <path d="M12 8v4m0 4h.01"/>
                    </svg>
                </div>
                <p class="state-card-title">{move || translate(i18n.locale.get(), title_key)}</p>
                <p class="state-card-body">{move || translate(i18n.locale.get(), body_key)}</p>
                {on_retry.map(|retry| view! {
                    <div class="state-card-action">
                        <button type="button" class="state-retry-btn" on:click=move |_| retry.run(())>
                            {move || translate(i18n.locale.get(), "news.action.retry")}
                        </button>
                    </div>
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
    let show_media = RwSignal::new(true);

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

    let total_posts = Signal::derive(move || posts.get().map(|p| p.total));
    let tag_count = Signal::derive(move || tags.get().map(|t| t.len()));

    Effect::new(move |_| {
        let page_title = translate(i18n.locale.get(), "news.title");
        set_document_title(&format!("{page_title} | Nexxupp"));
    });

    view! {
        <section class="news-editorial w-full overflow-x-hidden">
            <NewsStyles />

            <div class=format!("{NEWS_SHELL} {NEWS_HEADER_Y} animate-fade-up")>
                <NewsMainHeader total_posts=total_posts tag_count=tag_count />
            </div>

            <div class=format!("{NEWS_SHELL} {NEWS_CONTENT_Y} space-y-6 sm:space-y-8")>
                <div class="space-y-5">
                    <div class="news-toolbar">
                        {move || if tags_loading.get() {
                            view! {
                                <div class="flex gap-4">
                                    {(0..4).map(|_| view! { <div class="news-skel h-4 w-14"></div> }).collect_view()}
                                </div>
                            }.into_any()
                        } else if let Some(tag_list) = tags.get() {
                            let active = selected_tag();
                            let active_opt = if active.is_empty() { None } else { Some(active) };
                            view! { <TabsNav tags=tag_list active_tag=active_opt /> }.into_any()
                        } else {
                            view! { <span class="hidden" aria-hidden="true"></span> }.into_any()
                        }}

                        <div class="news-toolbar-right">
                            <NewsSearch
                                value=search_input
                                active_query=search_query
                                on_input=on_search_input
                                on_submit=on_search_submit
                            />
                            <MediaToggle show_media=show_media />
                        </div>
                    </div>

                    {move || {
                        let tag_name = active_tag_name();
                        let q = search_query.get();
                        if !q.is_empty() || tag_name.is_some() {
                            Some(view! {
                                <div class="news-active-filter">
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
                            <NewsStatePanel
                                title_key="news.error"
                                body_key="news.error_hint"
                                on_retry=retry_posts
                            />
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
                            let show_media_signal = Signal::derive(move || show_media.get());

                            view! {
                                <div class="content-reveal">
                                    {featured.map(|post| view! { <FeaturedStory post=post /> })}
                                    <div class="news-feed">
                                        {list_posts.into_iter().map(|post| view! {
                                            <PostRow post=post show_media=show_media_signal />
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
        <section class="news-editorial w-full overflow-x-hidden">
            <NewsStyles />
            {move || if post_loading.get() {
                view! {
                    <>
                        <div class=format!("{NEWS_SHELL} {NEWS_HEADER_Y} animate-fade-up")>
                            <div class="space-y-4 max-w-3xl">
                                <div class="news-skel h-4 w-24"></div>
                                <div class="news-skel h-10 w-3/4"></div>
                            </div>
                        </div>
                        <div class=format!("{NEWS_SHELL} {NEWS_CONTENT_Y} animate-fade-up")>
                            <div class=NEWS_PANEL>
                                <div class=format!("{NEWS_POST_BODY} space-y-3")>
                                    <div class="news-skel h-3 w-full"></div>
                                    <div class="news-skel h-3 w-full"></div>
                                    <div class="news-skel h-3 w-5/6"></div>
                                </div>
                            </div>
                        </div>
                    </>
                }.into_any()
            } else if post_error.get() {
                view! {
                    <>
                        <div class=format!("{NEWS_SHELL} {NEWS_HEADER_Y} animate-fade-up")>
                            <A href=move || i18n.localize("/news") attr:class="news-back">
                                "← "
                                {move || translate(i18n.locale.get(), "news.back")}
                            </A>
                        </div>
                        <div class=format!("{NEWS_SHELL} {NEWS_CONTENT_Y} animate-fade-up")>
                            <div class=NEWS_PANEL>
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
                let published = format_date(&p.published_at);
                let title = p.title.clone();
                view! {
                    <div class=format!("{NEWS_SHELL} {NEWS_HEADER_Y} {NEWS_CONTENT_Y} content-reveal")>
                        <header class="max-w-4xl mx-auto mb-8 sm:mb-10 md:mb-12 text-center">
                            <h1 class="news-post-title">{title}</h1>
                        </header>
                        <NewsPostDetail post=p published=published />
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
                <div class="news-post-hero">
                    <div class="news-post-media">
                        <img
                            src=url
                            alt=title.clone()
                            loading="eager"
                            decoding="async"
                            referrerpolicy="no-referrer"
                        />
                    </div>
                </div>
            }.into_any(),
            None => view! {
                <div class="news-post-hero">
                    <div class="news-post-media news-story-media-fallback"></div>
                </div>
            }.into_any(),
        }}
    }
}

#[component]
fn NewsPostDetail(post: PostResponse, published: String) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let content = post.content.clone();
    let tags = post.tags.clone();
    let excerpt = post.excerpt.clone().unwrap_or_default();
    let author_email = post.author.email.clone();
    let title = post.title.clone();
    let cover = post.cover_image.clone();
    let og = post.og_image.clone();

    view! {
        <article class=format!("{NEWS_POST_BODY} space-y-6")>
            <NewsPostHero title=title cover=cover og=og />

            {(!tags.is_empty()).then(|| view! {
                <div class="news-tag-line">
                    {tags.into_iter().map(|t| {
                        let slug = t.slug.clone();
                        let name = t.name.clone();
                        view! { <A href=move || i18n.localize(&format!("/news?tag={slug}"))>{name}</A> }
                    }).collect_view()}
                </div>
            })}

            <div class="news-post-meta flex flex-wrap items-center gap-3">
                <Credit author_email=author_email read_time=post.read_time_minutes views=post.views />
                <span class="news-credit-sep">"·"</span>
                <span class="news-row-stat tabular-nums">{published}</span>
            </div>

            {(post.locale_fallback).then(|| view! {
                <p class="text-sm text-sage-light px-4 py-2 rounded-xl border border-line/80 bg-canvas/60">
                    {move || translate(i18n.locale.get(), "news.fallback")}
                </p>
            })}

            {(!excerpt.is_empty()).then(|| view! {
                <p class="news-lede">{excerpt}</p>
            })}

            <hr class="news-hairline" />

            <div class="news-prose">
                <div class="news-content" inner_html=content />
            </div>
        </article>
    }
}
