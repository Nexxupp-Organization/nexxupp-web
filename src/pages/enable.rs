use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;

use crate::api::{ApiClient, ApiError, ProductCatalogItem, ProductUserStatus, UserProductsResponse};
use crate::i18n::{I18n, translate};
use crate::soft_load::{await_min_skeleton, loading_started};

const ENABLE_SHELL: &str = "w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px]";
const ENABLE_HEADLINE: &str = "w-full max-w-none sm:max-w-[36rem] md:max-w-[38rem] lg:max-w-[36rem] xl:max-w-[38rem] text-[2.375rem] sm:text-[2.625rem] md:text-[2.875rem] lg:text-[3.125rem] xl:text-[3.375rem] font-semibold leading-[1.14] sm:leading-[1.12] lg:leading-[1.15] tracking-[-0.02em] lg:tracking-[-0.025em] text-left text-hero";
const ENABLE_HERO_IMAGE: &str = "/hero/hero.png";
const ENABLE_PANEL: &str = "enable-hero-panel block w-full rounded-2xl border border-line bg-canvas-muted";

const ENABLE_STYLES: &str = r#"
.enable-editorial {
  --enable-mono: "IBM Plex Mono", ui-monospace, monospace;
}

.enable-stats {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
  margin-top: 1.25rem;
}

@media (min-width: 640px) {
  .enable-stats {
    margin-top: 2.5rem;
  }
}

.enable-mobile-account {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
  width: 100%;
  min-height: 2.75rem;
  margin-top: 1.25rem;
  padding: 0.65rem 0.9rem;
  border-radius: 0.85rem;
  border: 1px solid var(--color-line);
  background: var(--color-canvas);
  font-size: 0.875rem;
  font-weight: 500;
  color: var(--color-sage-dark);
  text-decoration: none;
  transition: color 180ms ease, border-color 180ms ease;
  -webkit-tap-highlight-color: transparent;
}

.enable-mobile-account svg {
  flex-shrink: 0;
  opacity: 0.55;
}

.enable-desktop-account {
  display: none;
  align-items: center;
  gap: 0.5rem;
  margin-top: 2rem;
  align-self: flex-start;
  font-size: 0.875rem;
  font-weight: 500;
  color: var(--color-sage-dark);
  text-decoration: none;
  -webkit-tap-highlight-color: transparent;
}

.enable-desktop-account svg {
  flex-shrink: 0;
  opacity: 0.55;
}

@media (min-width: 1024px) {
  .enable-mobile-account {
    display: none;
  }

  .enable-desktop-account {
    display: inline-flex;
  }
}

.enable-stat-pill {
  display: inline-flex;
  align-items: center;
  gap: 0.45rem;
  padding: 0.45rem 0.8rem;
  border-radius: 999px;
  border: 1px solid var(--color-line);
  background: var(--color-canvas);
  font-family: var(--enable-mono);
  font-size: 0.6875rem;
  font-weight: 600;
  letter-spacing: 0.04em;
  color: var(--color-sage);
}

.enable-stat-pill strong {
  font-weight: 600;
  color: var(--color-hero);
}

.enable-setup-notice {
  flex: 1 1 100%;
  width: auto;
  padding: 0.75rem 0.9rem;
  border-radius: 0.85rem;
  background: color-mix(in srgb, #e8c468 10%, var(--color-canvas));
  border: 1px solid color-mix(in srgb, #e8c468 24%, var(--color-line));
  font-size: 0.875rem;
  line-height: 1.5;
  color: var(--color-sage-dark);
}

.enable-hero-panel {
  padding: 1rem;
  border-radius: 1rem;
  animation: enable-panel-in 420ms cubic-bezier(0.16, 1, 0.3, 1) 80ms both;
}

@media (min-width: 640px) {
  .enable-hero-panel {
    padding: 2.25rem 2rem;
    border-radius: 1rem;
    min-height: 280px;
  }
}

@media (min-width: 1024px) {
  .enable-hero-panel {
    padding: 2.75rem 2.5rem;
    border-radius: 1rem;
  }
}

@keyframes enable-panel-in {
  from {
    opacity: 0;
    transform: translateY(8px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

.enable-panel-head {
  padding-bottom: 1.25rem;
  margin-bottom: 1.25rem;
  border-bottom: 1px solid var(--color-line);
}

@media (min-width: 640px) {
  .enable-panel-head {
    padding-bottom: 1.5rem;
    margin-bottom: 1.5rem;
  }
}

.enable-panel-title {
  font-size: 1rem;
  font-weight: 600;
  letter-spacing: -0.015em;
  color: var(--color-hero);
  margin-bottom: 0.4rem;
}

@media (min-width: 640px) {
  .enable-panel-title {
    font-size: 1.125rem;
  }
}

.enable-panel-lead {
  font-size: 0.8125rem;
  font-weight: 300;
  line-height: 1.6;
  color: var(--color-sage);
  max-width: 40rem;
}

@media (min-width: 640px) {
  .enable-panel-lead {
    font-size: 0.875rem;
  }
}

.enable-list {
  display: flex;
  flex-direction: column;
  gap: 1.25rem;
}

.products-showcase-card {
  display: grid;
  grid-template-columns: 1fr;
  gap: 1.5rem;
  padding: 1.25rem;
  border-radius: 1.125rem;
  border: 1px solid var(--color-line);
  background: var(--color-canvas);
  animation: enable-card-in 460ms cubic-bezier(0.16, 1, 0.3, 1) both;
  transition: border-color 220ms ease, box-shadow 220ms ease;
}

.products-showcase-card:hover {
  border-color: color-mix(in srgb, var(--color-brand) 20%, var(--color-line));
  box-shadow: 0 14px 36px -12px color-mix(in srgb, var(--color-brand) 12%, transparent);
}

.products-showcase-card--busy {
  opacity: 0.55;
  pointer-events: none;
}

@media (min-width: 768px) {
  .products-showcase-card {
    grid-template-columns: 7.5rem minmax(0, 1fr);
    align-items: start;
    gap: 2rem;
    padding: 1.75rem 2rem;
  }
}

@keyframes enable-card-in {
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
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 0.85rem;
}

@media (min-width: 768px) {
  .products-showcase-visual {
    align-items: center;
    padding-top: 0.25rem;
  }
}

.products-monogram {
  flex-shrink: 0;
  width: 4.5rem;
  height: 4.5rem;
  border-radius: 1.25rem;
  display: flex;
  align-items: center;
  justify-content: center;
  background: linear-gradient(
    145deg,
    color-mix(in srgb, var(--color-brand) 12%, var(--color-canvas-elevated)),
    color-mix(in srgb, var(--color-brand) 4%, var(--color-canvas))
  );
  border: 1px solid color-mix(in srgb, var(--color-brand) 18%, var(--color-line));
  font-size: 1.5rem;
  font-weight: 600;
  letter-spacing: -0.02em;
  color: var(--color-brand);
  box-shadow: inset 0 1px 0 color-mix(in srgb, white 40%, transparent);
}

@media (min-width: 768px) {
  .products-monogram {
    width: 5.5rem;
    height: 5.5rem;
    font-size: 1.75rem;
    border-radius: 1.375rem;
  }
}

.products-showcase-slug {
  font-family: var(--enable-mono);
  font-size: 0.6875rem;
  font-weight: 600;
  letter-spacing: 0.1em;
  text-transform: uppercase;
  color: var(--color-sage-faint);
}

.products-showcase-body {
  display: flex;
  flex-direction: column;
  gap: 1rem;
  min-width: 0;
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
  font-family: var(--enable-mono);
  font-size: 0.625rem;
  font-weight: 600;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  color: var(--color-brand);
}

.products-showcase-status--muted {
  border-color: var(--color-line);
  background: color-mix(in srgb, var(--color-line) 12%, var(--color-canvas));
  color: var(--color-sage-light);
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

.products-showcase-date {
  margin-top: -0.35rem;
  font-family: var(--enable-mono);
  font-size: 0.6875rem;
  color: var(--color-sage-faint);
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

.products-btn:hover:not(:disabled) {
  transform: translateY(-1px);
}

.products-btn-primary {
  background: var(--color-brand);
  color: var(--color-canvas);
  border: 1px solid var(--color-brand);
}

.products-btn-primary:hover:not(:disabled) {
  background: color-mix(in srgb, var(--color-brand) 88%, black);
  border-color: color-mix(in srgb, var(--color-brand) 88%, black);
}

.products-btn-ghost {
  background: transparent;
  color: var(--color-sage-dark);
  border: 1px solid var(--color-line);
}

.products-btn-ghost:hover:not(:disabled) {
  color: var(--color-brand);
  border-color: color-mix(in srgb, var(--color-brand) 24%, var(--color-line));
  background: color-mix(in srgb, var(--color-brand) 4%, var(--color-canvas));
}

.enable-showcase-skel {
  border-radius: 1.125rem;
  border: 1px solid var(--color-line);
  background: var(--color-canvas);
  padding: 1.25rem;
  display: grid;
  grid-template-columns: 1fr;
  gap: 1.5rem;
}

@media (min-width: 768px) {
  .enable-showcase-skel {
    grid-template-columns: 7.5rem minmax(0, 1fr);
    padding: 1.75rem 2rem;
    gap: 2rem;
  }
}

@media (max-width: 639px) {
  .products-showcase-actions {
    width: 100%;
    flex-direction: column;
    align-items: stretch;
  }

  .products-showcase-actions .enable-btn,
  .products-showcase-actions .products-btn {
    width: 100%;
    min-width: 0;
  }

  .enable-btn-content {
    min-width: 0;
    width: 100%;
  }

  .enable-panel-head {
    margin-bottom: 1.25rem;
  }

  .enable-panel-title {
    font-size: 1rem;
  }

  .enable-panel-lead {
    font-size: 0.8125rem;
    line-height: 1.5;
  }

  .enable-stats {
    gap: 0.4rem;
  }

  .enable-stat-pill {
    font-size: 0.625rem;
    padding: 0.4rem 0.65rem;
  }

  .enable-setup-notice {
    font-size: 0.8125rem;
    padding: 0.65rem 0.75rem;
  }

  .enable-gate {
    min-height: 0;
    padding: 1.25rem 0.25rem;
  }

  .enable-gate-title {
    font-size: 1.25rem;
  }

  .enable-gate-body {
    font-size: 0.875rem;
    line-height: 1.55;
  }

  .enable-loading-panel {
    min-height: 10rem;
    border-radius: 1rem;
  }

  .enable-modal-backdrop {
    align-items: flex-end;
    padding: 0;
  }

  .enable-modal {
    max-width: none;
    border-radius: 1.25rem 1.25rem 0 0;
    padding: 1.25rem 1.25rem max(1.25rem, env(safe-area-inset-bottom, 0px));
    max-height: 92dvh;
    overflow-y: auto;
  }

  .enable-modal-actions {
    flex-direction: column-reverse;
    gap: 0.5rem;
  }

  .enable-modal-actions .enable-btn {
    width: 100%;
  }
}

.enable-btn {
  position: relative;
  min-height: 2.5rem;
  padding: 0.5rem 1rem;
  border-radius: 0.75rem;
  font-size: 0.875rem;
  font-weight: 600;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  transition:
    background 280ms cubic-bezier(0.16, 1, 0.3, 1),
    color 280ms cubic-bezier(0.16, 1, 0.3, 1),
    border-color 280ms cubic-bezier(0.16, 1, 0.3, 1),
    opacity 280ms ease,
    box-shadow 280ms cubic-bezier(0.16, 1, 0.3, 1),
    transform 200ms cubic-bezier(0.16, 1, 0.3, 1);
  -webkit-tap-highlight-color: transparent;
}

.enable-btn:active:not(:disabled):not(.enable-btn--loading) {
  transform: scale(0.97);
}

.enable-btn:disabled:not(.enable-btn--loading) {
  opacity: 0.45;
  cursor: not-allowed;
}

.enable-btn--loading {
  cursor: wait;
}

.enable-btn-content {
  position: relative;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 5.75rem;
  min-height: 1.3rem;
}

.enable-btn-face {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.45rem;
  white-space: nowrap;
  transition:
    opacity 260ms cubic-bezier(0.16, 1, 0.3, 1),
    transform 260ms cubic-bezier(0.16, 1, 0.3, 1);
}

.enable-btn-face--idle {
  opacity: 1;
  transform: translateY(0) scale(1);
}

.enable-btn-face--busy {
  position: absolute;
  inset: 0;
  opacity: 0;
  transform: translateY(5px) scale(0.96);
  pointer-events: none;
}

.enable-btn--loading .enable-btn-face--idle {
  opacity: 0;
  transform: translateY(-5px) scale(0.96);
}

.enable-btn--loading .enable-btn-face--busy {
  opacity: 1;
  transform: translateY(0) scale(1);
}

.enable-spinner {
  width: 0.95rem;
  height: 0.95rem;
  flex-shrink: 0;
  animation: enable-spin 0.85s linear infinite;
}

@keyframes enable-spin {
  to { transform: rotate(360deg); }
}

.enable-btn-primary {
  color: var(--color-canvas);
  background: var(--color-brand);
  border: 1px solid var(--color-brand);
  box-shadow: 0 4px 14px color-mix(in srgb, var(--color-brand) 18%, transparent);
}

.enable-btn-primary:hover:not(:disabled) {
  background: var(--color-hero);
}

.enable-btn-danger {
  color: var(--color-sage-dark);
  background: transparent;
  border: 1px solid var(--color-line);
}

.enable-btn-danger:hover:not(:disabled) {
  color: var(--color-brand);
  border-color: color-mix(in srgb, var(--color-brand) 35%, var(--color-line));
}

.enable-empty,
.enable-error {
  text-align: center;
  padding: 2.5rem 1.5rem;
  color: var(--color-sage);
  font-weight: 300;
  border-radius: 1rem;
  border: 1px dashed color-mix(in srgb, var(--color-line) 90%, transparent);
  background: color-mix(in srgb, var(--color-canvas) 50%, transparent);
}

.enable-loading-panel {
  border-radius: 1rem;
  background: linear-gradient(
    90deg,
    color-mix(in srgb, var(--color-line) 20%, transparent) 0%,
    color-mix(in srgb, var(--color-line) 38%, transparent) 50%,
    color-mix(in srgb, var(--color-line) 20%, transparent) 100%
  );
  background-size: 200% 100%;
  animation: enable-skeleton 1.6s ease-in-out infinite 120ms;
}

@keyframes enable-skeleton {
  0% { background-position: 120% 0; }
  100% { background-position: -120% 0; }
}

.enable-gate {
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 2rem 1rem;
}

@media (min-width: 640px) {
  .enable-gate {
    min-height: 280px;
    padding: 3rem 2rem;
  }
}

.enable-gate-card {
  text-align: center;
  width: 100%;
  max-width: 26rem;
  animation: enable-gate-in 400ms cubic-bezier(0.16, 1, 0.3, 1) both;
}

@keyframes enable-gate-in {
  from {
    opacity: 0;
    transform: translateY(14px) scale(0.98);
  }
  to {
    opacity: 1;
    transform: translateY(0) scale(1);
  }
}

.enable-skel {
  background: linear-gradient(
    100deg,
    color-mix(in srgb, var(--color-line) 45%, transparent) 20%,
    color-mix(in srgb, var(--color-line) 85%, transparent) 40%,
    color-mix(in srgb, var(--color-line) 45%, transparent) 60%
  );
  background-size: 200% 100%;
  animation: enable-skeleton 1.6s ease-in-out infinite;
  border-radius: 0.75rem;
}

.enable-gate-icon {
  width: 3.25rem;
  height: 3.25rem;
  margin: 0 auto 1.25rem;
  border-radius: 1rem;
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--color-brand);
  background: color-mix(in srgb, var(--color-brand) 8%, var(--color-canvas));
  border: 1px solid color-mix(in srgb, var(--color-brand) 12%, var(--color-line));
}

.enable-gate-title {
  font-size: 1.5rem;
  font-weight: 600;
  letter-spacing: -0.02em;
  color: var(--color-hero);
  margin-bottom: 0.75rem;
}

.enable-gate-body {
  font-size: 0.9375rem;
  font-weight: 300;
  line-height: 1.65;
  color: var(--color-sage);
  margin-bottom: 1.5rem;
}

.enable-modal-backdrop {
  position: fixed;
  inset: 0;
  z-index: 60;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 1.25rem;
  background: color-mix(in srgb, var(--color-hero) 42%, transparent);
  backdrop-filter: blur(4px);
  animation: enable-backdrop-in 280ms ease both;
}

@keyframes enable-backdrop-in {
  from { opacity: 0; }
  to { opacity: 1; }
}

.enable-modal {
  width: 100%;
  max-width: 28rem;
  border-radius: 1.25rem;
  border: 1px solid var(--color-line);
  background: var(--color-canvas);
  padding: 1.5rem;
  box-shadow: 0 24px 48px color-mix(in srgb, var(--color-hero) 18%, transparent);
  animation: enable-modal-in 360ms cubic-bezier(0.16, 1, 0.3, 1) both;
}

@keyframes enable-modal-in {
  from {
    opacity: 0;
    transform: translateY(14px) scale(0.98);
  }
  to {
    opacity: 1;
    transform: translateY(0) scale(1);
  }
}

.enable-modal-title {
  font-size: 1.25rem;
  font-weight: 600;
  letter-spacing: -0.02em;
  color: var(--color-hero);
  margin-bottom: 0.75rem;
}

.enable-modal-warning {
  font-size: 0.9375rem;
  font-weight: 300;
  line-height: 1.6;
  color: var(--color-sage);
  margin-bottom: 1.25rem;
}

.enable-modal-field {
  display: flex;
  flex-direction: column;
  gap: 0.4rem;
  margin-bottom: 1rem;
}

.enable-modal-label {
  font-family: var(--enable-mono);
  font-size: 0.6875rem;
  font-weight: 600;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--color-sage-light);
}

.enable-modal-input {
  min-height: 2.75rem;
  padding: 0.65rem 0.85rem;
  border-radius: 0.75rem;
  border: 1px solid var(--color-line);
  background: var(--color-canvas-muted);
  color: var(--color-hero);
  font-size: 0.9375rem;
}

.enable-modal-input:focus {
  outline: none;
  border-color: color-mix(in srgb, var(--color-brand) 35%, var(--color-line));
  box-shadow: 0 0 0 3px color-mix(in srgb, var(--color-brand) 12%, transparent);
}

.enable-modal-error {
  font-size: 0.875rem;
  color: var(--color-brand);
  margin-bottom: 0.75rem;
}

.enable-modal-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: flex-end;
  gap: 0.6rem;
  margin-top: 0.25rem;
}

"#;

#[derive(Clone)]
struct PendingDelete {
    slug: String,
    name: String,
}

fn initial_of(text: &str) -> String {
    text.chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "?".to_string())
}

fn format_product_date(raw: &str) -> String {
    let value = raw.split('.').next().unwrap_or(raw);
    let date = value.split('T').next().unwrap_or(value);
    if date.len() != 10 {
        return raw.to_string();
    }

    let parts: Vec<&str> = date.split('-').collect();
    if parts.len() != 3 {
        return raw.to_string();
    }

    let year = parts[0];
    let month = parts[1].parse::<usize>().ok();
    let day = parts[2].parse::<usize>().ok();

    let months = [
        "", "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];

    match (month, day) {
        (Some(m), Some(d)) if (1..=12).contains(&m) => format!("{} {d}, {year}", months[m]),
        _ => raw.to_string(),
    }
}

#[component]
fn EnableSpinner() -> impl IntoView {
    view! {
        <svg class="enable-spinner" viewBox="0 0 24 24" fill="none" aria-hidden="true">
            <circle cx="12" cy="12" r="9" stroke="currentColor" stroke-width="2.5" opacity="0.22"/>
            <path
                d="M21 12a9 9 0 0 0-9-9"
                stroke="currentColor"
                stroke-width="2.5"
                stroke-linecap="round"
            />
        </svg>
    }
}

#[component]
fn AnimatedButton(
    loading: Signal<bool>,
    disabled: Signal<bool>,
    btn_class: &'static str,
    idle_text: Signal<String>,
    busy_text: Signal<String>,
    #[prop(optional)] on_click: Option<Callback<()>>,
    #[prop(default = false)] submit: bool,
) -> impl IntoView {
    view! {
        <button
            type=if submit { "submit" } else { "button" }
            class=move || format!(
                "enable-btn products-btn {btn_class} {}",
                if loading.get() { "enable-btn--loading" } else { "" }
            )
            disabled=move || disabled.get() || loading.get()
            on:click=move |ev| {
                if submit {
                    return;
                }
                if let Some(handler) = on_click {
                    handler.run(());
                }
                let _ = ev;
            }
        >
            <span class="enable-btn-content">
                <span class="enable-btn-face enable-btn-face--idle">
                    {move || idle_text.get()}
                </span>
                <span class="enable-btn-face enable-btn-face--busy">
                    <EnableSpinner />
                    {move || busy_text.get()}
                </span>
            </span>
        </button>
    }
}

#[component]
fn EnableStyles() -> impl IntoView {
    view! { <style>{ENABLE_STYLES}</style> }
}

#[component]
fn EnableStatsRow(response: UserProductsResponse) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let total = response.products.len();
    let enabled = response.enabled_count;
    let needs_setup = response.needs_setup;

    view! {
        <div class="enable-stats">
            <span class="enable-stat-pill">
                <span>{move || translate(i18n.locale.get(), "enable.stats.enabled")}</span>
                <strong>{enabled.to_string()}</strong>
            </span>
            <span class="enable-stat-pill">
                <span>{move || translate(i18n.locale.get(), "enable.stats.catalog")}</span>
                <strong>{total.to_string()}</strong>
            </span>
            {needs_setup.then(|| view! {
                <p class="enable-setup-notice">
                    {move || translate(i18n.locale.get(), "enable.setup_required")}
                </p>
            })}
        </div>
    }
}

#[component]
fn DeleteConfirmModal(
    target: PendingDelete,
    mfa_enabled: Signal<Option<bool>>,
    confirm_text: RwSignal<String>,
    password_or_code: RwSignal<String>,
    delete_error: Signal<Option<String>>,
    busy: Signal<bool>,
    on_cancel: Callback<()>,
    on_confirm: Callback<()>,
) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let product_name = target.name.clone();
    let warning = move || {
        translate(i18n.locale.get(), "enable.delete.warning").replace("{product}", &product_name)
    };
    let password_label_key = move || {
        if mfa_enabled.get().unwrap_or(false) {
            "enable.delete.password_mfa_label"
        } else {
            "enable.delete.password_label"
        }
    };

    view! {
        <div
            class="enable-modal-backdrop"
            role="dialog"
            aria-modal="true"
            aria-labelledby="enable-delete-title"
            on:click=move |ev| {
                if ev.target() == ev.current_target() {
                    on_cancel.run(());
                }
            }
        >
            <div class="enable-modal" on:click=|ev: leptos::ev::MouseEvent| ev.stop_propagation()>
                <h2 id="enable-delete-title" class="enable-modal-title">
                    {move || translate(i18n.locale.get(), "enable.delete.title")}
                </h2>
                <p class="enable-modal-warning">{warning}</p>

                <form
                    class="space-y-0"
                    on:submit=move |ev| {
                        ev.prevent_default();
                        if !busy.get_untracked() {
                            on_confirm.run(());
                        }
                    }
                >
                    <div class="enable-modal-field">
                        <label class="enable-modal-label" for="enable-delete-confirm">
                            {move || translate(i18n.locale.get(), "enable.delete.confirm_label")}
                        </label>
                        <input
                            id="enable-delete-confirm"
                            class="enable-modal-input"
                            type="text"
                            autocomplete="off"
                            placeholder=move || translate(i18n.locale.get(), "enable.delete.confirm_placeholder")
                            bind:value=confirm_text
                        />
                    </div>

                    <div class="enable-modal-field">
                        <label class="enable-modal-label" for="enable-delete-password">
                            {move || translate(i18n.locale.get(), password_label_key())}
                        </label>
                        <input
                            id="enable-delete-password"
                            class="enable-modal-input"
                            type="password"
                            autocomplete="current-password"
                            placeholder=move || translate(i18n.locale.get(), "enable.delete.password_placeholder")
                            bind:value=password_or_code
                        />
                    </div>

                    {move || delete_error.get().map(|message| view! {
                        <p class="enable-modal-error" role="alert">{message}</p>
                    })}

                    <div class="enable-modal-actions">
                        <button
                            type="button"
                            class="enable-btn enable-btn-danger"
                            disabled=move || busy.get()
                            on:click=move |_| on_cancel.run(())
                        >
                            {move || translate(i18n.locale.get(), "enable.delete.cancel")}
                        </button>
                        <AnimatedButton
                            submit=true
                            loading=Signal::derive(move || busy.get())
                            disabled=Signal::derive(|| false)
                            btn_class="enable-btn-primary"
                            idle_text=Signal::derive(move || translate(i18n.locale.get(), "enable.delete.submit"))
                            busy_text=Signal::derive(move || translate(i18n.locale.get(), "enable.delete.deleting"))
                        />
                    </div>
                </form>
            </div>
        </div>
    }
}

#[component]
fn EnableLoadingSkeleton() -> impl IntoView {
    view! {
        <div class=ENABLE_PANEL aria-busy="true" aria-live="polite">
            <div class="enable-panel-head space-y-3">
                <div class="enable-skel h-7 w-48"></div>
                <div class="enable-skel h-4 w-full max-w-xl"></div>
                <div class="enable-skel h-4 w-5/6 max-w-lg"></div>
            </div>
            <div class="enable-list pt-2">
                {(0..3).map(|_| view! {
                    <div class="enable-showcase-skel">
                        <div class="flex flex-col items-start gap-3 md:items-center">
                            <div class="enable-skel h-[4.5rem] w-[4.5rem] md:h-[5.5rem] md:w-[5.5rem] rounded-[1.25rem]"></div>
                            <div class="enable-skel h-3 w-16"></div>
                        </div>
                        <div class="space-y-3 min-w-0">
                            <div class="flex gap-2">
                                <div class="enable-skel h-3 w-20"></div>
                                <div class="enable-skel h-5 w-24 rounded-full"></div>
                            </div>
                            <div class="enable-skel h-7 w-2/5"></div>
                            <div class="enable-skel h-3 w-full max-w-md"></div>
                            <div class="flex flex-wrap gap-2 pt-1">
                                <div class="enable-skel h-10 w-28 rounded-[0.65rem]"></div>
                                <div class="enable-skel h-10 w-24 rounded-[0.65rem]"></div>
                            </div>
                        </div>
                    </div>
                }).collect_view()}
            </div>
        </div>
    }
}

#[component]
fn ProductEnableRow(
    item: ProductCatalogItem,
    index: usize,
    busy_slug: Signal<Option<String>>,
    on_enable: Callback<String>,
    on_request_delete: Callback<PendingDelete>,
) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let slug = item.slug.clone();
    let name = item.name.clone();
    let description = item.description.clone().unwrap_or_default();
    let status = item.status;
    let enabled_at = item.enabled_at.clone();
    let deleted_at = item.deleted_at.clone();
    let slug_for_enable = slug.clone();
    let slug_busy_row = slug.clone();
    let slug_busy_label = slug.clone();
    let slug_busy_delete_class = slug.clone();
    let slug_busy_delete_disabled = slug.clone();
    let pending_delete = PendingDelete {
        slug: slug.clone(),
        name: name.clone(),
    };

    let tag_from_api = item.tag.clone();
    let name_monogram = name.clone();

    let status_label = move || match status {
        ProductUserStatus::Available => translate(i18n.locale.get(), "enable.status.available"),
        ProductUserStatus::Enabled => translate(i18n.locale.get(), "enable.status.enabled"),
        ProductUserStatus::Deleted => translate(i18n.locale.get(), "enable.status.deleted"),
    };

    let meta_label = move || match status {
        ProductUserStatus::Enabled => enabled_at.as_ref().map(|value| {
            translate(i18n.locale.get(), "enable.meta.enabled_at")
                .replace("{date}", &format_product_date(value))
        }),
        ProductUserStatus::Deleted => deleted_at.as_ref().map(|value| {
            translate(i18n.locale.get(), "enable.meta.deleted_at")
                .replace("{date}", &format_product_date(value))
        }),
        ProductUserStatus::Available => None,
    };

    let can_enable = status == ProductUserStatus::Available || status == ProductUserStatus::Deleted;
    let can_delete = status == ProductUserStatus::Enabled;
    let row_delay = format!("{}ms", 120 + index.saturating_mul(70));

    view! {
        <article
            class=move || format!(
                "products-showcase-card{}",
                if busy_slug.get().as_deref() == Some(slug_busy_row.as_str()) {
                    " products-showcase-card--busy"
                } else {
                    ""
                }
            )
            style=format!("animation-delay: {row_delay};")
        >
            <div class="products-showcase-visual">
                <div class="products-monogram" aria-hidden="true">
                    {initial_of(&name_monogram)}
                </div>
                <span class="products-showcase-slug">{slug.clone()}</span>
            </div>

            <div class="products-showcase-body">
                <div class="products-showcase-meta">
                    {tag_from_api.clone().map(|tag| view! {
                        <span class="products-showcase-tag">{tag}</span>
                    })}
                    {match status {
                        ProductUserStatus::Enabled => view! {
                            <span class="products-showcase-status">
                                <span class="products-showcase-status-dot" aria-hidden="true"></span>
                                {status_label}
                            </span>
                        }.into_any(),
                        _ => view! {
                            <span class="products-showcase-status products-showcase-status--muted">
                                {status_label}
                            </span>
                        }.into_any(),
                    }}
                </div>

                <h2 class="products-showcase-name">{name}</h2>
                {(!description.is_empty()).then(|| view! {
                    <p class="products-showcase-desc">{description}</p>
                })}
                {meta_label().map(|label| view! {
                    <p class="products-showcase-date">{label}</p>
                })}

                <div class="products-showcase-actions">
                    {(status == ProductUserStatus::Enabled).then(|| {
                        let slug_href = slug.clone();
                        view! {
                            <A
                                href=move || i18n.localize(&format!("/products/{slug_href}"))
                                attr:class="enable-btn products-btn products-btn-ghost"
                            >
                                <span>{move || translate(i18n.locale.get(), "enable.action.open_product")}</span>
                            </A>
                        }
                    })}

                    <AnimatedButton
                        loading=Signal::derive(move || busy_slug.get().as_deref() == Some(slug_busy_label.as_str()))
                        disabled=Signal::derive(move || !can_enable)
                        btn_class="products-btn-primary"
                        idle_text=Signal::derive(move || translate(i18n.locale.get(), "enable.action.enable"))
                        busy_text=Signal::derive(move || translate(i18n.locale.get(), "enable.action.enabling"))
                        on_click=Callback::new(move |_: ()| on_enable.run(slug_for_enable.clone()))
                    />

                    {can_delete.then(|| view! {
                        <button
                            type="button"
                            class=move || format!(
                                "enable-btn products-btn products-btn-ghost {}",
                                if busy_slug.get().as_deref() == Some(slug_busy_delete_class.as_str()) {
                                    "opacity-60"
                                } else {
                                    ""
                                }
                            )
                            disabled=move || {
                                busy_slug.get().as_deref() == Some(slug_busy_delete_disabled.as_str())
                            }
                            on:click=move |_| on_request_delete.run(pending_delete.clone())
                        >
                            {move || translate(i18n.locale.get(), "enable.action.delete")}
                        </button>
                    })}
                </div>
            </div>
        </article>
    }
}

#[component]
pub fn EnablePage() -> impl IntoView {
    let i18n = I18n::use_ctx();
    let api = expect_context::<ApiClient>();

    let (data, set_data) = signal::<Option<UserProductsResponse>>(None);
    let (loading, set_loading) = signal(true);
    let (auth_required, set_auth_required) = signal(false);
    let (load_error, set_load_error) = signal(false);
    let (busy_slug, set_busy_slug) = signal::<Option<String>>(None);
    let (pending_delete, set_pending_delete) = signal::<Option<PendingDelete>>(None);
    let (mfa_enabled, set_mfa_enabled) = signal::<Option<bool>>(None);
    let confirm_text = RwSignal::new(String::new());
    let password_or_code = RwSignal::new(String::new());
    let (delete_error, set_delete_error) = signal::<Option<String>>(None);
    let (delete_in_progress, set_delete_in_progress) = signal(false);

    let apply_products = move |response: UserProductsResponse| {
        set_data.set(Some(response));
        set_load_error.set(false);
        set_auth_required.set(false);
    };

    let reload = Callback::new({
        let api = api.clone();
        move |_: ()| {
            let api = api.clone();
            set_loading.set(true);
            set_auth_required.set(false);
            set_load_error.set(false);
            let started = loading_started();
            spawn_local(async move {
                match api.my_products().await {
                    Ok(response) => {
                        set_data.set(Some(response));
                        set_load_error.set(false);
                        if let Ok(status) = api.auth_mfa_status().await {
                            set_mfa_enabled.set(Some(status.mfa_enabled));
                        }
                    }
                    Err(err) => {
                        set_data.set(None);
                        set_auth_required.set(matches!(&err, ApiError::Api { status: 401, .. }));
                        set_load_error.set(true);
                    }
                }
                await_min_skeleton(started).await;
                set_loading.set(false);
            });
        }
    });

    Effect::new({
        let reload = reload.clone();
        move |_| reload.run(())
    });

    let on_enable = Callback::new({
        let api = api.clone();
        move |slug: String| {
            let api = api.clone();
            set_busy_slug.set(Some(slug.clone()));
            spawn_local(async move {
                match api.enable_product(&slug).await {
                    Ok(response) => apply_products(response),
                    Err(_) => set_load_error.set(true),
                }
                set_busy_slug.set(None);
            });
        }
    });

    let close_delete_modal = Callback::new(move |_: ()| {
        set_pending_delete.set(None);
        confirm_text.set(String::new());
        password_or_code.set(String::new());
        set_delete_error.set(None);
    });

    let on_request_delete = Callback::new(move |target: PendingDelete| {
        confirm_text.set(String::new());
        password_or_code.set(String::new());
        set_delete_error.set(None);
        set_pending_delete.set(Some(target));
    });

    let on_confirm_delete = Callback::new({
        let api = api.clone();
        let close_delete_modal = close_delete_modal.clone();
        move |_: ()| {
            if delete_in_progress.get_untracked() {
                return;
            }

            let locale = i18n.locale.get_untracked();

            if confirm_text.get().trim() != "DELETE" {
                set_delete_error.set(Some(translate(
                    locale,
                    "enable.delete.error_confirm",
                )));
                return;
            }

            let password = password_or_code.get();
            if password.trim().is_empty() {
                set_delete_error.set(Some(translate(
                    locale,
                    "enable.delete.error_auth",
                )));
                return;
            }

            let Some(target) = pending_delete.get_untracked() else {
                return;
            };

            let api = api.clone();
            let close_delete_modal = close_delete_modal.clone();
            let slug = target.slug.clone();
            set_delete_in_progress.set(true);
            set_delete_error.set(None);

            spawn_local(async move {
                match api.delete_product(&slug, password.trim()).await {
                    Ok(response) => {
                        apply_products(response);
                        close_delete_modal.run(());
                    }
                    Err(err) => {
                        let message = match &err {
                            ApiError::Api { status: 401, .. } => {
                                translate(locale, "enable.delete.error_auth")
                            }
                            ApiError::Api { status: 429, .. } => {
                                translate(locale, "enable.delete.error_rate")
                            }
                            ApiError::Parse(detail) => {
                                format!(
                                    "{} ({detail})",
                                    translate(locale, "enable.delete.error_generic")
                                )
                            }
                            _ => translate(locale, "enable.delete.error_generic"),
                        };
                        set_delete_error.set(Some(message));
                    }
                }
                set_delete_in_progress.set(false);
            });
        }
    });

    view! {
        <section class="enable-editorial w-full overflow-x-hidden">
            <EnableStyles />
            {move || pending_delete.get().map(|target| view! {
                <DeleteConfirmModal
                    target=target
                    mfa_enabled=Signal::derive(move || mfa_enabled.get())
                    confirm_text=confirm_text
                    password_or_code=password_or_code
                    delete_error=Signal::derive(move || delete_error.get())
                    busy=Signal::derive(move || delete_in_progress.get())
                    on_cancel=close_delete_modal
                    on_confirm=on_confirm_delete
                />
            })}

            <div class=format!(
                "{ENABLE_SHELL} pt-16 sm:pt-20 md:pt-24 lg:pt-28 pb-6 sm:pb-8 md:pb-10 animate-fade-up"
            )>
                <div class="w-full min-w-0 flex flex-col items-start">
                    <h1 class=ENABLE_HEADLINE>
                        {move || translate(i18n.locale.get(), "enable.title")}
                    </h1>

                    <p class="mt-3 sm:mt-5 md:mt-6 text-xs sm:text-sm md:text-base font-light leading-[1.6] sm:leading-[1.65] text-sage max-w-2xl">
                        {move || translate(i18n.locale.get(), "enable.subtitle")}
                    </p>

                    {move || data.get().map(|response| view! {
                        <EnableStatsRow response=response />
                    })}

                    <A href=move || i18n.localize("/account") attr:class="enable-desktop-account">
                        <span>{move || translate(i18n.locale.get(), "enable.sidebar.account")}</span>
                        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                            <path d="m9 18 6-6-6-6"/>
                        </svg>
                    </A>
                </div>

                <A href=move || i18n.localize("/account") attr:class="enable-mobile-account">
                    <span>{move || translate(i18n.locale.get(), "enable.sidebar.account")}</span>
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                        <path d="m9 18 6-6-6-6"/>
                    </svg>
                </A>
            </div>

            <div class=format!("{ENABLE_SHELL} pb-8 sm:pb-10 md:pb-12 lg:pb-14")>
                <img
                    src=ENABLE_HERO_IMAGE
                    alt="Nexxupp research environment"
                    class="block w-full min-h-[220px] sm:min-h-[280px] md:min-h-[360px] lg:min-h-[420px] rounded-2xl object-cover object-center"
                />
            </div>

            <div class=format!(
                "{ENABLE_SHELL} pb-6 sm:pb-10 md:pb-12 lg:pb-14 animate-fade-up"
            )>
                {move || if loading.get() {
                    view! { <EnableLoadingSkeleton /> }.into_any()
                } else if load_error.get() {
                    view! {
                        <div class=ENABLE_PANEL>
                            <div class="enable-gate">
                                <div class="enable-gate-card">
                                    <div class="enable-gate-icon" aria-hidden="true">
                                        <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75">
                                            <rect x="3" y="3" width="7" height="7" rx="1.5"/>
                                            <rect x="14" y="3" width="7" height="7" rx="1.5"/>
                                            <rect x="3" y="14" width="7" height="7" rx="1.5"/>
                                            <rect x="14" y="14" width="7" height="7" rx="1.5"/>
                                        </svg>
                                    </div>
                                    <h2 class="enable-gate-title">
                                        {translate(i18n.locale.get(), "enable.title")}
                                    </h2>
                                    <p class="enable-gate-body">
                                        {move || if auth_required.get() {
                                            translate(i18n.locale.get(), "enable.error_auth")
                                        } else {
                                            translate(i18n.locale.get(), "enable.error")
                                        }}
                                    </p>
                                    {(!auth_required.get()).then(|| view! {
                                        <p class="text-sage-faint text-sm max-w-sm mx-auto">
                                            {translate(i18n.locale.get(), "enable.error_hint")}
                                        </p>
                                    })}
                                    {move || if auth_required.get() {
                                        view! {
                                            <A
                                                href=move || i18n.localize("/auth")
                                                attr:class="enable-btn enable-btn-primary inline-flex items-center justify-center w-full"
                                            >
                                                {translate(i18n.locale.get(), "nav.login")}
                                            </A>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <button
                                                type="button"
                                                class="state-retry-btn w-full"
                                                on:click=move |_| reload.run(())
                                            >
                                                {translate(i18n.locale.get(), "enable.action.retry")}
                                            </button>
                                        }.into_any()
                                    }}
                                </div>
                            </div>
                        </div>
                    }.into_any()
                } else if let Some(response) = data.get() {
                    view! {
                        <div class=format!("{ENABLE_PANEL} content-reveal")>
                            <div class="enable-panel-head">
                                <h2 class="enable-panel-title">
                                    {translate(i18n.locale.get(), "enable.panel.title")}
                                </h2>
                                <p class="enable-panel-lead">
                                    {translate(i18n.locale.get(), "enable.panel.lead")}
                                </p>
                            </div>

                            {if response.products.is_empty() {
                                view! {
                                    <div class="enable-empty">
                                        {translate(i18n.locale.get(), "enable.empty")}
                                    </div>
                                }.into_any()
                            } else {
                                view! {
                                    <div class="enable-list" role="list">
                                        {response.products.into_iter().enumerate().map(|(index, item)| view! {
                                            <ProductEnableRow
                                                item=item
                                                index=index
                                                busy_slug=Signal::derive(move || busy_slug.get())
                                                on_enable=on_enable
                                                on_request_delete=on_request_delete
                                            />
                                        }).collect_view()}
                                    </div>
                                }.into_any()
                            }}
                        </div>
                    }.into_any()
                } else {
                    view! { <span class="hidden" aria-hidden="true"></span> }.into_any()
                }}
            </div>
        </section>
    }
}