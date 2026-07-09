use leptos::ev;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_location, use_navigate, use_query_map};
use leptos_router::NavigateOptions;

use crate::api::{
    captcha_config_disabled, ApiClient, CaptchaConfigResponse, ForgotPasswordRequest,
    LoginRequest, MfaVerifyRequest, RegisterRequest, ResetPasswordRequest,
};
use crate::auth_session::AuthSession;
use crate::components::TurnstileCaptcha;
use crate::i18n::{strip_locale_prefix, I18n, translate};
use crate::pages::auth_helpers::{api_error_message, run_auth_async, schedule_navigate};

const AUTH_SHELL: &str = "w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px] py-12 sm:py-16 md:py-20";
const AUTH_ENTRY_SHELL: &str = "w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px]";
const AUTH_HEADER_Y: &str = "pt-16 sm:pt-20 md:pt-24 lg:pt-28 pb-6 sm:pb-8 md:pb-10";
const AUTH_STAGE_Y: &str = "pb-8 sm:pb-10 md:pb-12 lg:pb-14";
const AUTH_CONTENT_Y: &str = "pb-6 sm:pb-10 md:pb-12 lg:pb-14";
const AUTH_HERO_IMAGE: &str = "/hero/hero.png";
const AUTH_HEADLINE: &str = "w-full max-w-none sm:max-w-[36rem] md:max-w-[38rem] lg:max-w-[36rem] xl:max-w-[38rem] text-[2.375rem] sm:text-[2.625rem] md:text-[2.875rem] lg:text-[3.125rem] xl:text-[3.375rem] font-semibold leading-[1.14] sm:leading-[1.12] lg:leading-[1.15] tracking-[-0.02em] lg:tracking-[-0.025em] text-left text-hero";
const AUTH_PANEL: &str = "auth-hero-panel block w-full rounded-2xl border border-line bg-canvas-muted overflow-hidden";

const AUTH_PAGE_STYLES: &str = r#"
.auth-editorial {
  --auth-mono: "IBM Plex Mono", ui-monospace, monospace;
}

.auth-stats {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
  margin-top: 1.25rem;
}

@media (min-width: 640px) {
  .auth-stats {
    margin-top: 2rem;
  }
}

.auth-stat-pill {
  display: inline-flex;
  align-items: center;
  gap: 0.45rem;
  padding: 0.45rem 0.8rem;
  border-radius: 999px;
  border: 1px solid var(--color-line);
  background: var(--color-canvas);
  font-family: var(--auth-mono);
  font-size: 0.6875rem;
  font-weight: 600;
  letter-spacing: 0.04em;
  color: var(--color-sage);
}

.auth-stage-in {
  animation: auth-panel-in 480ms cubic-bezier(0.16, 1, 0.3, 1) 60ms both;
}

.auth-hero-panel {
  padding: 1rem;
  border-radius: 1rem;
  animation: auth-panel-in 420ms cubic-bezier(0.16, 1, 0.3, 1) 80ms both;
}

@media (min-width: 640px) {
  .auth-hero-panel {
    padding: 2.25rem 2rem;
    min-height: 280px;
  }
}

@media (min-width: 1024px) {
  .auth-hero-panel { padding: 2.75rem 2.5rem; }
}

.auth-shell {
  display: grid;
  grid-template-columns: 1fr;
  gap: 1.75rem;
}

.auth-shell--enter {
  animation: auth-shell-in 520ms cubic-bezier(0.16, 1, 0.3, 1) both;
}

@media (min-width: 1024px) {
  .auth-shell {
    grid-template-columns: 19rem minmax(0, 1fr);
    gap: 3rem;
    align-items: start;
  }
}

.auth-sidebar {
  display: flex;
  flex-direction: column;
  gap: 1.25rem;
  min-width: 0;
}

@media (min-width: 1024px) {
  .auth-sidebar { position: sticky; top: 4.5rem; }
}

.auth-identity-card {
  border-radius: 1rem;
  background: var(--color-canvas);
  border: 1px solid var(--color-line);
  padding: 1.25rem;
  display: flex;
  flex-direction: column;
  gap: 1rem;
  animation: auth-shell-in 520ms cubic-bezier(0.16, 1, 0.3, 1) both;
}

.auth-identity-row {
  display: flex;
  align-items: flex-start;
  gap: 0.9rem;
  animation: auth-row-in 400ms cubic-bezier(0.16, 1, 0.3, 1) both;
}

.auth-avatar {
  flex-shrink: 0;
  width: 3.25rem;
  height: 3.25rem;
  border-radius: 0.9rem;
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--color-hero);
  background: var(--color-canvas-muted);
  border: 1px solid var(--color-line);
}

.auth-identity-id { min-width: 0; flex: 1; }

.auth-identity-label {
  font-family: var(--auth-mono);
  font-size: 0.625rem;
  font-weight: 500;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--color-sage-faint);
  margin-bottom: 0.35rem;
}

.auth-identity-title {
  font-size: 0.9375rem;
  font-weight: 600;
  letter-spacing: -0.015em;
  line-height: 1.35;
  color: var(--color-hero);
}

.auth-identity-status {
  margin-top: 0.35rem;
  font-family: var(--auth-mono);
  font-size: 0.6875rem;
  font-weight: 500;
  letter-spacing: 0.03em;
  color: var(--color-sage-light);
}

.auth-identity-lead {
  font-size: 0.8125rem;
  font-weight: 300;
  line-height: 1.6;
  color: var(--color-sage);
  animation: auth-row-in 400ms cubic-bezier(0.16, 1, 0.3, 1) 90ms both;
}

.auth-metrics {
  display: flex;
  flex-direction: column;
  margin: 0;
  padding: 0;
  border-top: 1px solid var(--color-line);
  border-bottom: 1px solid var(--color-line);
}

.auth-metric {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.8rem 0;
  border-bottom: 1px solid var(--color-line);
  animation: auth-row-in 400ms cubic-bezier(0.16, 1, 0.3, 1) both;
}

.auth-metric:last-child { border-bottom: none; }

.auth-metric-label {
  font-family: var(--auth-mono);
  font-size: 0.6875rem;
  font-weight: 500;
  letter-spacing: 0.05em;
  text-transform: uppercase;
  color: var(--color-sage-faint);
}

.auth-metric-value {
  font-size: 0.8125rem;
  font-weight: 500;
  color: var(--color-sage-dark);
  text-align: right;
}

.auth-tabs {
  display: flex;
  gap: 0;
  overflow-x: auto;
  scrollbar-width: none;
  border-bottom: 1px solid var(--color-line);
  animation: auth-row-in 400ms cubic-bezier(0.16, 1, 0.3, 1) 180ms both;
}

.auth-tabs::-webkit-scrollbar { display: none; }

@media (min-width: 1024px) {
  .auth-tabs {
    flex-direction: column;
    border-bottom: none;
    border-right: 1px solid var(--color-line);
    padding-right: 0.5rem;
  }
}

.auth-tab {
  flex: 1 0 auto;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 0.5rem;
  min-height: 2.5rem;
  padding: 0.5rem 0.85rem;
  margin-bottom: -1px;
  border: none;
  border-bottom: 2px solid transparent;
  background: transparent;
  color: var(--color-sage-light);
  font-size: 0.8125rem;
  font-weight: 500;
  white-space: nowrap;
  cursor: pointer;
  transition: color 280ms ease, border-color 280ms ease, transform 200ms ease;
  -webkit-tap-highlight-color: transparent;
}

.auth-tab svg {
  width: 1rem;
  height: 1rem;
  flex-shrink: 0;
  opacity: 0.55;
}

@media (min-width: 1024px) {
  .auth-tab {
    justify-content: flex-start;
    margin-bottom: 0;
    margin-right: -1px;
    border-bottom: none;
    border-right: 2px solid transparent;
    padding: 0.55rem 0.75rem;
  }
}

.auth-tab:active:not(.auth-tab--active) { transform: scale(0.97); }

.auth-tab--active {
  color: var(--color-hero);
  border-bottom-color: var(--color-hero);
}

@media (min-width: 1024px) {
  .auth-tab--active {
    border-bottom-color: transparent;
    border-right-color: var(--color-hero);
  }
}

.auth-tab--active svg { opacity: 0.8; }

.auth-content {
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 1.25rem;
  animation: auth-row-in 400ms cubic-bezier(0.16, 1, 0.3, 1) 240ms both;
}

.auth-panel-card {
  padding: 0;
  border: none;
  background: transparent;
  animation: auth-panel-in 420ms cubic-bezier(0.16, 1, 0.3, 1) 80ms both;
}

.auth-panel-card--busy {
  opacity: 0.55;
  pointer-events: none;
}

.auth-chapter-head {
  display: flex;
  align-items: baseline;
  flex-wrap: wrap;
  gap: 0.5rem 0.85rem;
  margin-bottom: 0.6rem;
  padding-bottom: 1rem;
  border-bottom: 1px solid var(--color-line);
}

.auth-chapter-title {
  font-size: 1rem;
  font-weight: 600;
  letter-spacing: -0.015em;
  color: var(--color-hero);
  line-height: 1.3;
}

@media (min-width: 640px) {
  .auth-chapter-title { font-size: 1.125rem; }
}

.auth-chapter-lead {
  font-size: 0.8125rem;
  font-weight: 300;
  line-height: 1.6;
  color: var(--color-sage);
  max-width: 40rem;
  margin-bottom: 1.25rem;
}

@media (min-width: 640px) {
  .auth-chapter-lead {
    font-size: 0.875rem;
    margin-bottom: 1.5rem;
  }
}

.auth-field {
  display: flex;
  flex-direction: column;
  gap: 0.4rem;
}

.auth-field-label {
  font-family: var(--auth-mono);
  font-size: 0.6875rem;
  font-weight: 600;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--color-sage-light);
}

.auth-input {
  min-height: 2.9rem;
  padding: 0.65rem 0.9rem;
  border-radius: 0.85rem;
  border: 1px solid var(--color-line);
  background: var(--color-canvas);
  color: var(--color-hero);
  font-size: 1rem;
  transition: border-color 180ms ease, box-shadow 180ms ease;
}

.auth-input:focus {
  outline: none;
  border-color: color-mix(in srgb, var(--color-brand) 35%, var(--color-line));
  box-shadow: 0 0 0 3px color-mix(in srgb, var(--color-brand) 10%, transparent);
}

.auth-form-grid {
  display: grid;
  gap: 1rem;
}

.auth-hint {
  font-size: 0.8125rem;
  font-weight: 300;
  line-height: 1.55;
  color: var(--color-sage-faint);
}

.auth-link-btn {
  align-self: flex-start;
  font-size: 0.8125rem;
  font-weight: 500;
  color: var(--color-sage-light);
  background: none;
  border: none;
  padding: 0;
  cursor: pointer;
  transition: color 180ms ease;
}

.auth-link-btn:hover { color: var(--color-brand); }

.auth-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 0.6rem;
  margin-top: 1.25rem;
}

@media (max-width: 639px) {
  .auth-actions { flex-direction: column; }
}

.auth-btn {
  position: relative;
  min-height: 2.75rem;
  padding: 0.55rem 1.1rem;
  border-radius: 0.8rem;
  font-size: 0.875rem;
  font-weight: 600;
  cursor: pointer;
  transition: background 280ms ease, color 280ms ease, border-color 280ms ease, opacity 280ms ease, transform 200ms ease;
  -webkit-tap-highlight-color: transparent;
}

.auth-btn:active:not(:disabled):not(.auth-btn--loading) { transform: scale(0.97); }

@media (max-width: 639px) {
  .auth-btn { width: 100%; }
}

.auth-btn:disabled:not(.auth-btn--loading) {
  opacity: 0.45;
  cursor: not-allowed;
}

.auth-btn--loading { cursor: wait; }

.auth-btn-content {
  position: relative;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 5.75rem;
  min-height: 1.3rem;
}

.auth-btn-face {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.45rem;
  white-space: nowrap;
  transition: opacity 260ms ease, transform 260ms ease;
}

.auth-btn-face--idle { opacity: 1; transform: translateY(0); }

.auth-btn-face--busy {
  position: absolute;
  inset: 0;
  opacity: 0;
  transform: translateY(5px);
  pointer-events: none;
}

.auth-btn--loading .auth-btn-face--idle {
  opacity: 0;
  transform: translateY(-5px);
}

.auth-btn--loading .auth-btn-face--busy {
  opacity: 1;
  transform: translateY(0);
}

.auth-spinner {
  width: 0.95rem;
  height: 0.95rem;
  animation: auth-spin 0.85s linear infinite;
}

.auth-btn-primary {
  color: var(--color-canvas);
  background: var(--color-brand);
  border: 1px solid var(--color-brand);
  box-shadow: 0 4px 14px color-mix(in srgb, var(--color-brand) 18%, transparent);
}

.auth-btn-primary:hover:not(:disabled) {
  background: var(--color-hero);
}

.auth-btn-ghost {
  color: var(--color-sage-dark);
  background: transparent;
  border: 1px solid var(--color-line);
}

.auth-btn-ghost:hover:not(:disabled) { color: var(--color-brand); }

.auth-banner {
  border-radius: 1rem;
  padding: 0.95rem 1.1rem;
  font-size: 0.9375rem;
  line-height: 1.55;
  animation: auth-banner-in 340ms cubic-bezier(0.16, 1, 0.3, 1) both;
}

.auth-banner--error {
  color: var(--color-brand);
  background: color-mix(in srgb, var(--color-brand) 5%, var(--color-canvas-muted));
  border: 1px solid color-mix(in srgb, var(--color-brand) 14%, var(--color-line));
}

.auth-status-card { padding: 0.25rem 0; }

.auth-status-title {
  font-size: 1.125rem;
  font-weight: 600;
  color: var(--color-hero);
  margin-bottom: 0.5rem;
}

.auth-status-copy {
  font-size: 0.875rem;
  line-height: 1.6;
  color: var(--color-sage);
}

@keyframes auth-shell-in {
  from { opacity: 0; transform: translateY(12px); }
  to { opacity: 1; transform: translateY(0); }
}

@keyframes auth-row-in {
  from { opacity: 0; transform: translateY(8px); }
  to { opacity: 1; transform: translateY(0); }
}

@keyframes auth-panel-in {
  from { opacity: 0; transform: translateY(8px); }
  to { opacity: 1; transform: translateY(0); }
}

@keyframes auth-banner-in {
  from { opacity: 0; transform: translateY(-6px); }
  to { opacity: 1; transform: translateY(0); }
}

@keyframes auth-spin {
  to { transform: rotate(360deg); }
}

.auth-captcha-loading {
  min-height: 70px;
  border-radius: 0.85rem;
  border: 1px solid var(--color-line);
  background: linear-gradient(
    90deg,
    color-mix(in srgb, var(--color-line) 20%, transparent) 0%,
    color-mix(in srgb, var(--color-line) 38%, transparent) 50%,
    color-mix(in srgb, var(--color-line) 20%, transparent) 100%
  );
  background-size: 200% 100%;
  animation: auth-captcha-skeleton 1.6s ease-in-out infinite;
}

@keyframes auth-captcha-skeleton {
  0% { background-position: 120% 0; }
  100% { background-position: -120% 0; }
}

.auth-redirecting {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  text-align: center;
  gap: 0.85rem;
  min-height: 220px;
  padding: 2.5rem 1.5rem;
}

.auth-redirecting-title {
  font-size: 1.125rem;
  font-weight: 600;
  letter-spacing: -0.02em;
  color: var(--color-hero);
}

.auth-redirecting-hint {
  font-size: 0.9375rem;
  font-weight: 300;
  line-height: 1.6;
  color: var(--color-sage);
  max-width: 20rem;
}

.auth-spinner-lg {
  width: 2rem;
  height: 2rem;
  border: 2px solid color-mix(in srgb, var(--color-line) 70%, transparent);
  border-top-color: var(--color-brand);
  border-radius: 50%;
  animation: auth-spin 0.85s linear infinite;
}
"#;
const INPUT_CLASS: &str = "w-full min-h-[44px] px-4 py-3 rounded-xl border border-line bg-canvas text-brand placeholder-sage-faint focus:outline-none focus:border-brand/40 focus:ring-2 focus:ring-brand/15 transition duration-200";
const LABEL_CLASS: &str = "block text-xs font-semibold uppercase tracking-wider text-sage-light mb-2";
const BTN_PRIMARY: &str = "w-full min-h-[44px] py-3.5 rounded-xl font-semibold bg-accent hover:bg-accent-dark text-canvas shadow-md shadow-accent/15 active:scale-[0.98] transition duration-200 disabled:opacity-60";
const GO_LOGIN_LINK_CLASS: &str = "inline-flex mt-2 px-6 py-2.5 rounded-xl bg-canvas-elevated border border-line text-sm font-semibold text-sage-dark hover:text-brand transition";
const ERROR_BANNER_CLASS: &str = "text-sm text-red-700/90 bg-red-50 border border-red-200/80 rounded-xl px-4 py-3";

#[derive(Clone, Copy, PartialEq, Eq)]
enum AuthMode {
    Login,
    Register,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AuthScreen {
    LoginRegister,
    ForgotPassword,
    ResetPassword,
    VerifyEmail,
}

impl AuthScreen {
    /// Single source of truth for the (title, subtitle) translation keys per
    /// screen, so callers never have to keep two separate `match` blocks in
    /// sync with each other.
    fn heading_keys(self) -> (&'static str, &'static str) {
        match self {
            AuthScreen::ForgotPassword => ("auth.forgot.title", "auth.forgot.subtitle"),
            AuthScreen::ResetPassword => ("auth.reset.title", "auth.reset.subtitle"),
            AuthScreen::VerifyEmail => ("auth.verify.title", "auth.verify.subtitle"),
            AuthScreen::LoginRegister => ("auth.title", "auth.subtitle"),
        }
    }
}

fn screen_from_path(path: &str) -> AuthScreen {
    let (stripped, _) = strip_locale_prefix(path);
    match stripped.as_str() {
        "/verify" => AuthScreen::VerifyEmail,
        "/reset-password" => AuthScreen::ResetPassword,
        _ => AuthScreen::LoginRegister,
    }
}

fn is_auth_entry_path(path: &str) -> bool {
    let (stripped, _) = strip_locale_prefix(path);
    matches!(stripped.as_str(), "/auth" | "/reset-password" | "/verify")
}

fn auth_entry_target(i18n: &I18n, register: bool) -> String {
    let base = i18n.localize("/auth");
    if register {
        format!("{base}?tab=register")
    } else {
        base
    }
}

fn auth_or(is_auth_entry: bool, entry_cls: &'static str, normal_cls: &'static str) -> &'static str {
    if is_auth_entry {
        entry_cls
    } else {
        normal_cls
    }
}

fn auth_entry_copy_keys(mode: AuthMode) -> (&'static str, &'static str) {
    match mode {
        AuthMode::Login => ("auth.login.title", "auth.login.subtitle"),
        AuthMode::Register => ("auth.register.title", "auth.register.subtitle"),
    }
}

fn auth_chapter_keys(mode: AuthMode) -> (&'static str, &'static str) {
    match mode {
        AuthMode::Login => ("auth.chapter.login_title", "auth.chapter.login_lead"),
        AuthMode::Register => ("auth.chapter.register_title", "auth.chapter.register_lead"),
    }
}

#[component]
fn AuthPageStyles() -> impl IntoView {
    view! { <style>{AUTH_PAGE_STYLES}</style> }
}

#[component]
fn AuthSpinner() -> impl IntoView {
    view! {
        <svg class="auth-spinner" viewBox="0 0 24 24" fill="none" aria-hidden="true">
            <circle cx="12" cy="12" r="9" stroke="currentColor" stroke-width="2" opacity="0.2" />
            <path d="M21 12a9 9 0 0 0-9-9" stroke="currentColor" stroke-width="2" stroke-linecap="round" />
        </svg>
    }
}

#[component]
fn AuthCaptchaField(
    captcha_config: ReadSignal<Option<CaptchaConfigResponse>>,
    captcha_reset: ReadSignal<u32>,
    on_token: Callback<String>,
    on_expired: Callback<()>,
) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let site_key = Memo::new(move |_| {
        captcha_config
            .get()
            .map(|cfg| cfg.captcha_site_key)
            .unwrap_or_default()
    });

    view! {
        <div class="space-y-2">
            <p class="auth-hint text-center">
                {move || translate(i18n.locale.get(), "auth.captcha.hint")}
            </p>
            <TurnstileCaptcha
                site_key=Signal::derive(move || site_key.get())
                reset=Signal::derive(move || captcha_reset.get())
                on_token=on_token
                on_expired=on_expired
            />
        </div>
    }
}

#[component]
fn AuthRedirectingPanel() -> impl IntoView {
    let i18n = I18n::use_ctx();

    view! {
        <div class="auth-redirecting state-reveal" role="status" aria-live="polite" aria-busy="true">
            <div class="auth-spinner-lg" aria-hidden="true"></div>
            <p class="auth-redirecting-title">
                {move || translate(i18n.locale.get(), "auth.redirecting")}
            </p>
            <p class="auth-redirecting-hint">
                {move || translate(i18n.locale.get(), "auth.redirecting_hint")}
            </p>
        </div>
    }
}

#[component]
fn AuthSubmitButton(
    loading: Signal<bool>,
    idle_key: &'static str,
    busy_key: &'static str,
    #[prop(optional)]
    extra_disabled: Option<Signal<bool>>,
    /// When set, uses a direct click handler instead of form submit (more reliable in CSR).
    #[prop(optional)]
    on_activate: Option<Callback<()>>,
) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let use_click = on_activate.is_some();
    view! {
        <button
            type=if use_click { "button" } else { "submit" }
            class=move || format!(
                "auth-btn auth-btn-primary {}",
                if loading.get() { "auth-btn--loading" } else { "" }
            )
            disabled=move || {
                loading.get()
                    || extra_disabled.as_ref().map(|signal| signal.get()).unwrap_or(false)
            }
            on:click=move |_| {
                if let Some(activate) = on_activate {
                    let blocked = extra_disabled.as_ref().map(|signal| signal.get()).unwrap_or(false);
                    if !loading.get_untracked() && !blocked {
                        activate.run(());
                    }
                }
            }
        >
            <span class="auth-btn-content">
                <span class="auth-btn-face auth-btn-face--idle">
                    {move || translate(i18n.locale.get(), idle_key)}
                </span>
                <span class="auth-btn-face auth-btn-face--busy">
                    <AuthSpinner />
                    {move || translate(i18n.locale.get(), busy_key)}
                </span>
            </span>
        </button>
    }
}

#[component]
fn AuthModeTabs(
    mode: ReadSignal<AuthMode>,
    on_login: Callback<()>,
    on_register: Callback<()>,
) -> impl IntoView {
    let i18n = I18n::use_ctx();
    view! {
        <nav class="auth-tabs" aria-label="Authentication">
            <button
                type="button"
                class=move || format!(
                    "auth-tab {}",
                    if mode.get() == AuthMode::Login { "auth-tab--active" } else { "" }
                )
                aria-current=move || if mode.get() == AuthMode::Login { "true" } else { "false" }
                on:click=move |_| on_login.run(())
            >
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75">
                    <rect x="5" y="11" width="14" height="10" rx="2"/>
                    <path d="M8 11V8a4 4 0 0 1 8 0v3"/>
                </svg>
                <span>{move || translate(i18n.locale.get(), "nav.login")}</span>
            </button>
            <button
                type="button"
                class=move || format!(
                    "auth-tab {}",
                    if mode.get() == AuthMode::Register { "auth-tab--active" } else { "" }
                )
                aria-current=move || if mode.get() == AuthMode::Register { "true" } else { "false" }
                on:click=move |_| on_register.run(())
            >
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75">
                    <path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"/>
                    <circle cx="9" cy="7" r="4"/>
                    <path d="M19 8v6m3-3h-6"/>
                </svg>
                <span>{move || translate(i18n.locale.get(), "nav.signup")}</span>
            </button>
        </nav>
    }
}

#[component]
fn AuthEntryBanner(message: Signal<Option<String>>) -> impl IntoView {
    view! {
        {move || message.get().map(|msg| view! {
            <div class="auth-banner auth-banner--error" role="alert">{msg}</div>
        })}
    }
}

/// Renders the shared error banner. Every screen previously duplicated this
/// exact `Option<String>` -> `<p>` mapping with the same classes.
#[component]
fn ErrorBanner(
    message: Signal<Option<String>>,
    #[prop(default = ERROR_BANNER_CLASS)] class: &'static str,
) -> impl IntoView {
    view! {
        {move || message.get().map(|msg| view! { <p class=class>{msg}</p> })}
    }
}

/// The "back to sign in" link used after email verification, password reset,
/// and forgot-password success/error states. All three previously repeated
/// the same `<A href=.../login ...>` markup verbatim.
#[component]
fn GoToLoginLink(i18n: I18n) -> impl IntoView {
    view! {
        <A href=move || i18n.localize("/auth") attr:class=GO_LOGIN_LINK_CLASS>
            {move || translate(i18n.locale.get(), "auth.register.go_login")}
        </A>
    }
}

fn mode_from_path(tab: Option<&str>) -> AuthMode {
    if tab == Some("register") {
        AuthMode::Register
    } else {
        AuthMode::Login
    }
}

#[component]
pub fn AuthRedirectPage(#[prop(default = false)] register: bool) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let navigate = use_navigate();

    Effect::new(move |_| {
        let target = auth_entry_target(&i18n, register);
        let _ = navigate(
            &target,
            NavigateOptions {
                replace: true,
                ..Default::default()
            },
        );
    });

    view! { <div class="min-h-screen bg-canvas" /> }
}

#[component]
pub fn AuthPage() -> impl IntoView {
    let i18n = I18n::use_ctx();
    let api = expect_context::<ApiClient>();
    let session = AuthSession::use_ctx();
    let location = use_location();
    let query = use_query_map();
    let navigate = use_navigate();

    let (screen, set_screen) = signal(AuthScreen::LoginRegister);
    let (mode, set_mode) = signal(AuthMode::Login);
    let (email, set_email) = signal(String::new());
    let (username, set_username) = signal(String::new());
    let (password, set_password) = signal(String::new());
    let (new_password, set_new_password) = signal(String::new());
    let (mfa_code, set_mfa_code) = signal(String::new());
    let (challenge_token, set_challenge_token) = signal::<Option<String>>(None);
    let (reset_token, set_reset_token) = signal::<Option<String>>(None);
    let (reset_token_valid, set_reset_token_valid) = signal(false);
    let (busy, set_busy) = signal(false);
    let (error, set_error) = signal::<Option<String>>(None);
    let (success, set_success) = signal::<Option<String>>(None);
    let (register_success, set_register_success) = signal::<Option<String>>(None);
    let (captcha_config, set_captcha_config) = signal::<Option<CaptchaConfigResponse>>(None);
    let (captcha_loading, set_captcha_loading) = signal(true);
    let (captcha_token, set_captcha_token) = signal::<Option<String>>(None);
    let (captcha_reset, set_captcha_reset) = signal(0u32);
    let (login_failed_attempts, set_login_failed_attempts) = signal(0u32);
    let (auth_init_started, set_auth_init_started) = signal(false);
    let (redirecting, set_redirecting) = signal(false);

    let is_auth_entry = Memo::new(move |_| is_auth_entry_path(&location.pathname.get()));
    let show_redirect = Signal::derive(move || {
        redirecting.get() || (session.logged_in.get() && !session.checking.get())
    });

    // Every "leave this sub-screen" action reset the same five signals in
    // four different places. Centralizing it means new transient state only
    // needs to be added/removed in one spot.
    let reset_transient_state = move || {
        set_error.set(None);
        set_success.set(None);
        set_register_success.set(None);
        set_challenge_token.set(None);
    };

    Effect::new({
        let api = api.clone();
        move |_| {
            if auth_init_started.get_untracked() {
                return;
            }
            set_auth_init_started.set(true);
            let api = api.clone();
            run_auth_async(async move {
                let config = match api.auth_captcha_config().await {
                    Ok(config) => config,
                    Err(_) => {
                        set_error.set(Some(translate(
                            i18n.locale.get_untracked(),
                            "auth.error.captcha_config",
                        )));
                        captcha_config_disabled()
                    }
                };
                set_captcha_config.set(Some(config));
                set_captcha_loading.set(false);
            });
        }
    });

    // Match backend: captcha only after trigger_after_failed_attempts (see auth service).
    let show_login_captcha = Signal::derive(move || {
        captcha_config.get().is_some_and(|cfg| {
            cfg.enable_captcha
                && cfg.captcha_provider == "turnstile"
                && !cfg.captcha_site_key.is_empty()
                && mode.get() == AuthMode::Login
                && screen.get() == AuthScreen::LoginRegister
                && challenge_token.get().is_none()
                && login_failed_attempts.get() >= cfg.trigger_after_failed_attempts as u32
        })
    });

    let login_submit_blocked = Signal::derive(move || {
        if captcha_loading.get() {
            return true;
        }
        show_login_captcha.get() && captcha_token.get().is_none()
    });

    let on_captcha_token = Callback::new(move |token: String| {
        if !token.is_empty() {
            set_captcha_token.set(Some(token));
        }
    });

    let on_captcha_expired = Callback::new(move |_: ()| {
        set_captcha_token.set(None);
    });

    let bump_captcha_reset = move || {
        set_captcha_token.set(None);
        set_captcha_reset.update(|count| *count += 1);
    };

    let go_after_login = {
        let navigate = navigate.clone();
        move || {
            schedule_navigate(navigate.clone(), i18n.localize("/account"));
        }
    };

    let go_login = {
        let navigate = navigate.clone();
        move || {
            let target = i18n.localize("/auth");
            let _ = navigate(
                &target,
                NavigateOptions {
                    replace: true,
                    ..Default::default()
                },
            );
        }
    };

    Effect::new({
        let navigate = navigate.clone();
        move |_| {
            if session.checking.get() || !session.logged_in.get() {
                return;
            }
            let path = location.pathname.get();
            let (stripped, _) = strip_locale_prefix(&path);
            if matches!(stripped.as_str(), "/auth" | "/login" | "/signup") {
                schedule_navigate(navigate.clone(), i18n.localize("/account"));
            }
        }
    });

    Effect::new({
        let api = api.clone();
        move |_| {
            let path = location.pathname.get();
            let tab = query.get().get("tab").map(|s| s.to_string());
            let tab_ref = tab.as_deref();
            let token = query.get().get("token").map(|s| s.to_string());

            let next_screen = screen_from_path(&path);
            let next_mode = mode_from_path(tab_ref);
            let prev_screen = screen.get_untracked();
            let prev_mode = mode.get_untracked();

            if next_screen != prev_screen || next_mode != prev_mode {
                reset_transient_state();
                set_busy.set(false);
                set_reset_token.set(None);
                set_reset_token_valid.set(false);
            }

            set_screen.set(next_screen);
            set_mode.set(next_mode);

            if next_screen == AuthScreen::VerifyEmail {
                let Some(token) = token.clone().filter(|t| !t.is_empty()) else {
                    set_error.set(Some(translate(
                        i18n.locale.get_untracked(),
                        "auth.verify.missing_token",
                    )));
                    return;
                };
                let api = api.clone();
                set_busy.set(true);
                run_auth_async(async move {
                    match api.auth_verify_email(&token).await {
                        Ok(response) => set_success.set(Some(response.message)),
                        Err(err) => set_error.set(Some(api_error_message(&err))),
                    }
                    set_busy.set(false);
                });
            }

            if next_screen == AuthScreen::ResetPassword {
                let Some(token) = token.clone().filter(|t| !t.is_empty()) else {
                    set_error.set(Some(translate(
                        i18n.locale.get_untracked(),
                        "auth.reset.missing_token",
                    )));
                    return;
                };
                set_reset_token.set(Some(token.clone()));
                let api = api.clone();
                set_busy.set(true);
                run_auth_async(async move {
                    match api.auth_validate_reset_token(&token).await {
                        Ok(_) => set_reset_token_valid.set(true),
                        Err(err) => set_error.set(Some(api_error_message(&err))),
                    }
                    set_busy.set(false);
                });
            }
        }
    });

    let try_login = {
        let api = api.clone();
        let go_after_login = go_after_login.clone();
        move || {
            if busy.get_untracked() {
                return;
            }

            let email_val = email.get_untracked().trim().to_string();
            let password_val = password.get_untracked();

            if email_val.is_empty() || password_val.is_empty() {
                set_error.set(Some(translate(i18n.locale.get_untracked(), "auth.error.required")));
                return;
            }

            if captcha_loading.get_untracked() {
                return;
            }

            if show_login_captcha.get_untracked() && captcha_token.get_untracked().is_none() {
                set_error.set(Some(translate(
                    i18n.locale.get_untracked(),
                    "auth.captcha.required",
                )));
                return;
            }

            set_error.set(None);
            set_register_success.set(None);

            let api = api.clone();
            let go_after_login = go_after_login.clone();
            let captcha_val = captcha_token.get_untracked();
            let locale = i18n.locale.get_untracked();
            let session = session;

            run_auth_async(async move {
                set_busy.set(true);
                let body = LoginRequest {
                    login: email_val,
                    password: password_val,
                    captcha_token: captcha_val,
                };
                match api.auth_login(&body).await {
                    Ok(response) => {
                        if response.mfa_required.unwrap_or(false) {
                            set_busy.set(false);
                            if let Some(token) = response.challenge_token {
                                set_challenge_token.set(Some(token));
                            } else {
                                set_error.set(Some(translate(locale, "auth.error.mfa")));
                            }
                        } else {
                            set_login_failed_attempts.set(0);
                            session.sync_from_api(&api).await;
                            set_busy.set(false);
                            if session.logged_in.get_untracked() {
                                set_password.set(String::new());
                                set_redirecting.set(true);
                                go_after_login();
                            } else {
                                set_error.set(Some(translate(locale, "auth.error.session")));
                            }
                        }
                    }
                    Err(err) => {
                        set_busy.set(false);
                        set_login_failed_attempts.update(|n| *n += 1);
                        set_captcha_token.set(None);
                        set_captcha_reset.update(|count| *count += 1);
                        set_error.set(Some(api_error_message(&err)));
                    }
                }
            });
        }
    };

    let submit_register = Callback::new({
        let api = api.clone();
        move |_| {
            if busy.get_untracked() || redirecting.get_untracked() {
                return;
            }

            let email_val = email.get_untracked().trim().to_string();
            let password_val = password.get_untracked();
            let username_val = username.get_untracked().trim().to_string();

            if email_val.is_empty() || password_val.is_empty() {
                set_error.set(Some(translate(
                    i18n.locale.get_untracked(),
                    "auth.error.required",
                )));
                return;
            }

            set_error.set(None);
            set_register_success.set(None);

            let api = api.clone();
            run_auth_async(async move {
                set_busy.set(true);
                gloo_timers::future::TimeoutFuture::new(0).await;

                let body = RegisterRequest {
                    email: email_val,
                    password: password_val,
                    username: if username_val.is_empty() {
                        None
                    } else {
                        Some(username_val)
                    },
                };
                match api.auth_register(&body).await {
                    Ok(response) => {
                        set_register_success.set(Some(response.message));
                        set_password.set(String::new());
                    }
                    Err(err) => set_error.set(Some(api_error_message(&err))),
                }
                set_busy.set(false);
            });
        }
    });

    let on_login_activate = Callback::new({
        let try_login = try_login.clone();
        move |_| try_login()
    });

    let on_submit = Callback::new({
        let api = api.clone();
        let go_after_login = go_after_login.clone();
        let try_login = try_login.clone();
        let submit_register = submit_register.clone();
        move |ev: ev::SubmitEvent| {
            ev.prevent_default();
            if busy.get_untracked() {
                return;
            }

            let current_screen = screen.get_untracked();
            if current_screen == AuthScreen::ForgotPassword {
                let email_val = email.get_untracked().trim().to_string();
                if email_val.is_empty() {
                    set_error.set(Some(translate(
                        i18n.locale.get_untracked(),
                        "auth.forgot.email_required",
                    )));
                    return;
                }
                set_busy.set(true);
                set_error.set(None);
                set_success.set(None);
                let api = api.clone();
                run_auth_async(async move {
                    match api
                        .auth_forgot_password(&ForgotPasswordRequest { email: email_val })
                        .await
                    {
                        Ok(response) => set_success.set(Some(response.message)),
                        Err(err) => set_error.set(Some(api_error_message(&err))),
                    }
                    set_busy.set(false);
                });
                return;
            }

            if current_screen == AuthScreen::ResetPassword {
                let token = reset_token.get_untracked();
                let new_pw = new_password.get_untracked();
                if token.is_none() || new_pw.is_empty() {
                    set_error.set(Some(translate(
                        i18n.locale.get_untracked(),
                        "auth.reset.password_required",
                    )));
                    return;
                }
                set_busy.set(true);
                set_error.set(None);
                set_success.set(None);
                let api = api.clone();
                let go_login = go_login.clone();
                run_auth_async(async move {
                    match api
                        .auth_reset_password(&ResetPasswordRequest {
                            token: token.unwrap(),
                            new_password: new_pw,
                        })
                        .await
                    {
                        Ok(response) => {
                            set_success.set(Some(response.message));
                            go_login();
                        }
                        Err(err) => set_error.set(Some(api_error_message(&err))),
                    }
                    set_busy.set(false);
                });
                return;
            }

            let current_mode = mode.get_untracked();

            if current_mode == AuthMode::Login && challenge_token.get_untracked().is_none() {
                try_login();
                return;
            }

            if current_mode == AuthMode::Register {
                submit_register.run(());
                return;
            }

            let email_val = email.get_untracked().trim().to_string();
            let password_val = password.get_untracked();

            if email_val.is_empty() || password_val.is_empty() {
                set_error.set(Some(translate(i18n.locale.get_untracked(), "auth.error.required")));
                return;
            }

            set_error.set(None);
            set_register_success.set(None);

            if let Some(token) = challenge_token.get_untracked() {
                set_busy.set(true);
                let api = api.clone();
                let go_after_login = go_after_login.clone();
                let code = mfa_code.get_untracked().trim().to_string();
                let locale = i18n.locale.get_untracked();
                let session = session;
                run_auth_async(async move {
                    match api
                        .auth_mfa_verify(&MfaVerifyRequest {
                            challenge_token: token,
                            code,
                        })
                        .await
                    {
                        Ok(_) => {
                            session.sync_from_api(&api).await;
                            set_busy.set(false);
                            if session.logged_in.get_untracked() {
                                set_password.set(String::new());
                                set_redirecting.set(true);
                                go_after_login();
                            } else {
                                set_error.set(Some(translate(locale, "auth.error.session")));
                            }
                        }
                        Err(err) => {
                            set_busy.set(false);
                            set_error.set(Some(api_error_message(&err)));
                        }
                    }
                });
                return;
            }
        }
    });

    let switch_to_login = Callback::new({
        let navigate = navigate.clone();
        move |_| {
            set_screen.set(AuthScreen::LoginRegister);
            set_mode.set(AuthMode::Login);
            reset_transient_state();
            bump_captcha_reset();
            let target = auth_entry_target(&i18n, false);
            let _ = navigate(
                &target,
                NavigateOptions {
                    replace: true,
                    ..Default::default()
                },
            );
        }
    });

    let switch_to_register = Callback::new({
        let navigate = navigate.clone();
        move |_| {
            set_screen.set(AuthScreen::LoginRegister);
            set_mode.set(AuthMode::Register);
            reset_transient_state();
            bump_captcha_reset();
            let target = auth_entry_target(&i18n, true);
            let _ = navigate(
                &target,
                NavigateOptions {
                    replace: true,
                    ..Default::default()
                },
            );
        }
    });

    let show_forgot = move |_| {
        set_screen.set(AuthScreen::ForgotPassword);
        reset_transient_state();
    };

    let on_login_tab = Callback::new({
        let switch = switch_to_login.clone();
        move |_| switch.run(())
    });
    let on_register_tab = Callback::new({
        let switch = switch_to_register.clone();
        move |_| switch.run(())
    });

    let auth_forms = move || {
        let entry = is_auth_entry.get();
        let field_cls = auth_or(entry, "auth-field", "");
        let label_cls = auth_or(entry, "auth-field-label", LABEL_CLASS);
        let input_cls = auth_or(entry, "auth-input", INPUT_CLASS);
        let form_cls = auth_or(entry, "auth-form-grid", "space-y-6");

        if matches!(screen.get(), AuthScreen::VerifyEmail) && busy.get() {
            return view! {
                <div class="text-center py-6 text-sage">
                    {translate(i18n.locale.get(), "auth.submitting")}
                </div>
            }
            .into_any();
        }

        if let Some(message) = success.get() {
            return view! {
                <div class=auth_or(entry, "auth-status-card", "text-center py-4 space-y-3")>
                    <h2 class=auth_or(entry, "auth-status-title", "text-xl font-semibold text-hero")>
                        {move || match screen.get() {
                            AuthScreen::VerifyEmail => translate(i18n.locale.get(), "auth.verify.success_title"),
                            AuthScreen::ForgotPassword => translate(i18n.locale.get(), "auth.forgot.success_title"),
                            AuthScreen::ResetPassword => translate(i18n.locale.get(), "auth.reset.success_title"),
                            _ => translate(i18n.locale.get(), "auth.register.success_title"),
                        }}
                    </h2>
                    <p class=auth_or(entry, "auth-status-copy", "text-sage text-sm leading-relaxed")>{message}</p>
                    <GoToLoginLink i18n=i18n />
                </div>
            }
            .into_any();
        }

        if let Some(message) = register_success.get() {
            return view! {
                <div class=auth_or(entry, "auth-status-card", "text-center py-4 space-y-3")>
                    <h2 class=auth_or(entry, "auth-status-title", "text-xl font-semibold text-hero")>
                        {translate(i18n.locale.get(), "auth.register.success_title")}
                    </h2>
                    <p class=auth_or(entry, "auth-status-copy", "text-sage text-sm leading-relaxed")>{message}</p>
                    {entry.then(|| view! {
                        <div class="auth-actions">
                            <button
                                type="button"
                                class="auth-btn auth-btn-primary"
                                on:click=move |_| switch_to_login.run(())
                            >
                                {translate(i18n.locale.get(), "auth.register.go_login")}
                            </button>
                        </div>
                    })}
                    {(!entry).then(|| view! {
                        <button
                            type="button"
                            on:click=move |_| switch_to_login.run(())
                            class="mt-2 px-6 py-2.5 rounded-xl bg-canvas-elevated border border-line text-sm font-semibold text-sage-dark hover:text-brand transition"
                        >
                            {translate(i18n.locale.get(), "auth.register.go_login")}
                        </button>
                    })}
                </div>
            }
            .into_any();
        }

        if challenge_token.get().is_some() {
            return view! {
                <form on:submit=move |ev| on_submit.run(ev) class=form_cls>
                    <p class=auth_or(entry, "auth-chapter-lead", "text-sage text-sm leading-relaxed")>
                        {translate(i18n.locale.get(), "auth.mfa.hint")}
                    </p>
                    <div class=field_cls>
                        <label for="mfa-code" class=label_cls>
                            {translate(i18n.locale.get(), "auth.mfa.code")}
                        </label>
                        <input
                            id="mfa-code"
                            type="text"
                            inputmode="numeric"
                            autocomplete="one-time-code"
                            required
                            prop:value=move || mfa_code.get()
                            on:input=move |ev| set_mfa_code.set(event_target_value(&ev))
                            class=input_cls
                        />
                    </div>
                    {entry.then(|| view! { <AuthEntryBanner message=error.into() /> })}
                    {(!entry).then(|| view! { <ErrorBanner message=error.into() /> })}
                    {entry.then(|| view! {
                        <div class="auth-actions">
                            <AuthSubmitButton
                                loading=Signal::derive(move || busy.get())
                                idle_key="auth.mfa.submit"
                                busy_key="auth.submitting"
                            />
                        </div>
                    })}
                    {(!entry).then(|| view! {
                        <button type="submit" disabled=move || busy.get() class=BTN_PRIMARY>
                            {move || if busy.get() {
                                translate(i18n.locale.get(), "auth.submitting")
                            } else {
                                translate(i18n.locale.get(), "auth.mfa.submit")
                            }}
                        </button>
                    })}
                </form>
            }
            .into_any();
        }

        if screen.get() == AuthScreen::ForgotPassword {
            return view! {
                <form on:submit=move |ev| on_submit.run(ev) class=form_cls>
                    <div class=field_cls>
                        <label for="forgot-email" class=label_cls>
                            {translate(i18n.locale.get(), "auth.form.email")}
                        </label>
                        <input
                            id="forgot-email"
                            type="email"
                            autocomplete="email"
                            required
                            prop:value=move || email.get()
                            on:input=move |ev| set_email.set(event_target_value(&ev))
                            class=input_cls
                            placeholder=move || translate(i18n.locale.get(), "auth.form.email_placeholder")
                        />
                    </div>
                    {entry.then(|| view! { <AuthEntryBanner message=error.into() /> })}
                    {(!entry).then(|| view! { <ErrorBanner message=error.into() /> })}
                    <div class=move || if entry { "auth-actions" } else { "" }>
                        {entry.then(|| view! {
                            <AuthSubmitButton
                                loading=Signal::derive(move || busy.get())
                                idle_key="auth.forgot.submit"
                                busy_key="auth.submitting"
                            />
                        })}
                        {(!entry).then(|| view! {
                            <button type="submit" disabled=move || busy.get() class=BTN_PRIMARY>
                                {move || if busy.get() {
                                    translate(i18n.locale.get(), "auth.submitting")
                                } else {
                                    translate(i18n.locale.get(), "auth.forgot.submit")
                                }}
                            </button>
                        })}
                        <button
                            type="button"
                            on:click=move |_| switch_to_login.run(())
                            class=auth_or(entry, "auth-btn auth-btn-ghost", "w-full text-sm text-sage-light hover:text-brand transition")
                        >
                            {translate(i18n.locale.get(), "auth.forgot.back_login")}
                        </button>
                    </div>
                </form>
            }
            .into_any();
        }

        if screen.get() == AuthScreen::ResetPassword {
            return view! {
                {if reset_token_valid.get() {
                    view! {
                        <form on:submit=move |ev| on_submit.run(ev) class=form_cls>
                            <div class=field_cls>
                                <label for="reset-password" class=label_cls>
                                    {translate(i18n.locale.get(), "auth.reset.new_password")}
                                </label>
                                <input
                                    id="reset-password"
                                    type="password"
                                    autocomplete="new-password"
                                    required
                                    prop:value=move || new_password.get()
                                    on:input=move |ev| set_new_password.set(event_target_value(&ev))
                                    class=input_cls
                                />
                                <p class=auth_or(entry, "auth-hint", "mt-2 text-xs text-sage-light leading-relaxed")>
                                    {translate(i18n.locale.get(), "auth.register.password_hint")}
                                </p>
                            </div>
                            {entry.then(|| view! { <AuthEntryBanner message=error.into() /> })}
                            {(!entry).then(|| view! { <ErrorBanner message=error.into() /> })}
                            {entry.then(|| view! {
                                <div class="auth-actions">
                                    <AuthSubmitButton
                                        loading=Signal::derive(move || busy.get())
                                        idle_key="auth.reset.submit"
                                        busy_key="auth.submitting"
                                    />
                                </div>
                            })}
                            {(!entry).then(|| view! {
                                <button type="submit" disabled=move || busy.get() class=BTN_PRIMARY>
                                    {move || if busy.get() {
                                        translate(i18n.locale.get(), "auth.submitting")
                                    } else {
                                        translate(i18n.locale.get(), "auth.reset.submit")
                                    }}
                                </button>
                            })}
                        </form>
                    }.into_any()
                } else if busy.get() {
                    view! {
                        <div class="text-center py-6 text-sage">
                            {translate(i18n.locale.get(), "auth.submitting")}
                        </div>
                    }.into_any()
                } else {
                    view! {
                        <div class="text-center py-4 space-y-3">
                            {entry.then(|| view! { <AuthEntryBanner message=error.into() /> })}
                            {(!entry).then(|| view! { <ErrorBanner message=error.into() /> })}
                            <GoToLoginLink i18n=i18n />
                        </div>
                    }.into_any()
                }}
            }
            .into_any();
        }

        if screen.get() == AuthScreen::VerifyEmail {
            return view! {
                <div class="text-center py-4 space-y-3">
                    {entry.then(|| view! { <AuthEntryBanner message=error.into() /> })}
                    {(!entry).then(|| view! { <ErrorBanner message=error.into() /> })}
                    <GoToLoginLink i18n=i18n />
                </div>
            }
            .into_any();
        }

        view! {
            <form on:submit=move |ev| on_submit.run(ev) class=form_cls>
                <div class=field_cls>
                    <label for="auth-email" class=label_cls>
                        {translate(i18n.locale.get(), "auth.form.email")}
                    </label>
                    <input
                        id="auth-email"
                        type="text"
                        autocomplete="username email"
                        required
                        prop:value=move || email.get()
                        on:input=move |ev| set_email.set(event_target_value(&ev))
                        class=input_cls
                        placeholder=move || translate(i18n.locale.get(), "auth.form.email_placeholder")
                    />
                </div>

                {(mode.get() == AuthMode::Register).then(|| view! {
                    <div class=field_cls>
                        <label for="auth-username" class=label_cls>
                            {translate(i18n.locale.get(), "auth.register.username")}
                        </label>
                        <input
                            id="auth-username"
                            type="text"
                            autocomplete="username"
                            prop:value=move || username.get()
                            on:input=move |ev| set_username.set(event_target_value(&ev))
                            class=input_cls
                            placeholder=translate(i18n.locale.get(), "auth.register.username_placeholder")
                        />
                    </div>
                })}

                <div class=field_cls>
                    <label for="auth-password" class=label_cls>
                        {translate(i18n.locale.get(), "auth.form.password")}
                    </label>
                    <input
                        id="auth-password"
                        type="password"
                        autocomplete=move || if mode.get() == AuthMode::Login { "current-password" } else { "new-password" }
                        required
                        prop:value=move || password.get()
                        on:input=move |ev| set_password.set(event_target_value(&ev))
                        class=input_cls
                        placeholder=move || translate(i18n.locale.get(), "auth.form.password_placeholder")
                    />
                    {(mode.get() == AuthMode::Register).then(|| view! {
                        <p class=auth_or(entry, "auth-hint", "mt-2 text-xs text-sage-light leading-relaxed")>
                            {translate(i18n.locale.get(), "auth.register.password_hint")}
                        </p>
                    })}
                    {(mode.get() == AuthMode::Login).then(|| view! {
                        <button type="button" on:click=show_forgot class=auth_or(entry, "auth-link-btn", "mt-2 text-xs text-sage-light hover:text-brand transition")>
                            {translate(i18n.locale.get(), "auth.forgot.link")}
                        </button>
                    })}
                </div>

                {move || {
                    if captcha_loading.get()
                        && mode.get() == AuthMode::Login
                        && screen.get() == AuthScreen::LoginRegister
                    {
                        return view! {
                            <div class="space-y-2">
                                <p class="auth-hint text-center">
                                    {translate(i18n.locale.get(), "auth.captcha.loading")}
                                </p>
                                <div class="auth-captcha-loading" aria-hidden="true"></div>
                            </div>
                        }.into_any();
                    }
                    if show_login_captcha.get() {
                        return view! {
                            <AuthCaptchaField
                                captcha_config=captcha_config
                                captcha_reset=captcha_reset
                                on_token=on_captcha_token
                                on_expired=on_captcha_expired
                            />
                        }.into_any();
                    }
                    view! { <span class="hidden" aria-hidden="true"></span> }.into_any()
                }}

                {entry.then(|| view! { <AuthEntryBanner message=error.into() /> })}
                {(!entry).then(|| view! { <ErrorBanner message=error.into() /> })}

                {entry.then(|| view! {
                    <div class="auth-actions">
                        <Show
                            when=move || mode.get() == AuthMode::Login
                            fallback=move || view! {
                                <AuthSubmitButton
                                    loading=Signal::derive(move || busy.get())
                                    idle_key="auth.register.submit"
                                    busy_key="auth.submitting"
                                    on_activate=submit_register
                                />
                            }
                        >
                            <AuthSubmitButton
                                loading=Signal::derive(move || busy.get())
                                extra_disabled=login_submit_blocked
                                idle_key="auth.login.submit"
                                busy_key="auth.submitting"
                                on_activate=on_login_activate
                            />
                        </Show>
                    </div>
                })}
                {(!entry).then(|| view! {
                    <button type="submit" disabled=move || busy.get() class=BTN_PRIMARY>
                        {move || if busy.get() {
                            translate(i18n.locale.get(), "auth.submitting")
                        } else if mode.get() == AuthMode::Login {
                            translate(i18n.locale.get(), "auth.login.submit")
                        } else {
                            translate(i18n.locale.get(), "auth.register.submit")
                        }}
                    </button>
                })}
            </form>
        }
        .into_any()
    };

    view! {
        <Show
            when=move || is_auth_entry.get()
            fallback=move || view! {
                <section class=format!("{AUTH_SHELL} max-w-xl mx-auto")>
                    <p class="text-center text-xs font-medium uppercase tracking-[0.14em] text-sage-light mb-3">
                        {move || translate(i18n.locale.get(), "auth.kicker")}
                    </p>
                    <h1 class="text-4xl md:text-5xl font-semibold text-hero tracking-tight mb-4 text-center">
                        {move || translate(i18n.locale.get(), screen.get().heading_keys().0)}
                    </h1>
                    <p class="text-sage text-center mb-8 max-w-md mx-auto leading-relaxed">
                        {move || translate(i18n.locale.get(), screen.get().heading_keys().1)}
                    </p>
                    <div class="rounded-3xl border border-line bg-canvas-muted p-8 shadow-lg shadow-brand/5">
                        {move || if show_redirect.get() {
                            view! { <AuthRedirectingPanel /> }.into_any()
                        } else {
                            auth_forms().into_any()
                        }}
                    </div>
                </section>
            }
        >
            <section class="auth-editorial w-full overflow-x-hidden">
                <AuthPageStyles />

                <div class=format!("{AUTH_ENTRY_SHELL} {AUTH_HEADER_Y} animate-fade-up")>
                    <div class="w-full min-w-0 flex flex-col items-start">
                        <h1 class=AUTH_HEADLINE>
                            {move || {
                                let (title_key, _) = auth_entry_copy_keys(mode.get());
                                translate(i18n.locale.get(), title_key)
                            }}
                        </h1>
                        <p class="mt-3 sm:mt-5 md:mt-6 text-xs sm:text-sm md:text-base font-light leading-[1.6] sm:leading-[1.65] text-sage max-w-2xl">
                            {move || {
                                let (_, subtitle_key) = auth_entry_copy_keys(mode.get());
                                translate(i18n.locale.get(), subtitle_key)
                            }}
                        </p>
                        <p class="mt-2 sm:mt-3 text-xs sm:text-sm font-light leading-[1.6] sm:leading-[1.65] text-sage-light max-w-2xl">
                            {move || translate(i18n.locale.get(), "auth.subtitle_detail")}
                        </p>
                        <div class="auth-stats">
                            <span class="auth-stat-pill">
                                {move || translate(i18n.locale.get(), "auth.visual.pill_identity")}
                            </span>
                            <span class="auth-stat-pill">
                                {move || translate(i18n.locale.get(), "auth.visual.pill_products")}
                            </span>
                        </div>
                    </div>
                </div>

                <div class=format!("{AUTH_ENTRY_SHELL} {AUTH_STAGE_Y} animate-fade-up")>
                    <img
                        src=AUTH_HERO_IMAGE
                        alt="Nexxupp research environment"
                        class="auth-stage-in block w-full min-h-[220px] sm:min-h-[280px] md:min-h-[360px] lg:min-h-[420px] rounded-2xl object-cover object-center"
                    />
                </div>

                <div class=format!("{AUTH_ENTRY_SHELL} {AUTH_CONTENT_Y} animate-fade-up")>
                    <div class=AUTH_PANEL>
                        <div class="auth-shell auth-shell--enter">
                            <aside class="auth-sidebar">
                                <div class="auth-identity-card">
                                    <div class="auth-identity-row">
                                        <div class="auth-avatar" aria-hidden="true">
                                            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75">
                                                <rect x="5" y="11" width="14" height="10" rx="2"/>
                                                <path d="M8 11V8a4 4 0 0 1 8 0v3"/>
                                            </svg>
                                        </div>
                                        <div class="auth-identity-id">
                                            <p class="auth-identity-label">
                                                {move || translate(i18n.locale.get(), "auth.rail.identity")}
                                            </p>
                                            <p class="auth-identity-title">Nexxupp</p>
                                            <p class="auth-identity-status">
                                                {move || if mode.get() == AuthMode::Register {
                                                    translate(i18n.locale.get(), "nav.signup")
                                                } else {
                                                    translate(i18n.locale.get(), "nav.login")
                                                }}
                                            </p>
                                        </div>
                                    </div>
                                    <p class="auth-identity-lead">
                                        {move || translate(i18n.locale.get(), "auth.sidebar.lead")}
                                    </p>
                                    <dl class="auth-metrics">
                                        <div class="auth-metric" style="animation-delay: 120ms;">
                                            <dt class="auth-metric-label">
                                                {move || translate(i18n.locale.get(), "auth.sidebar.metric_sso")}
                                            </dt>
                                            <dd class="auth-metric-value">SSO</dd>
                                        </div>
                                        <div class="auth-metric" style="animation-delay: 190ms;">
                                            <dt class="auth-metric-label">
                                                {move || translate(i18n.locale.get(), "auth.sidebar.metric_products")}
                                            </dt>
                                            <dd class="auth-metric-value">All</dd>
                                        </div>
                                        <div class="auth-metric" style="animation-delay: 260ms;">
                                            <dt class="auth-metric-label">
                                                {move || translate(i18n.locale.get(), "auth.sidebar.metric_secure")}
                                            </dt>
                                            <dd class="auth-metric-value">MFA</dd>
                                        </div>
                                    </dl>
                                </div>
                                <Show when=move || screen.get() == AuthScreen::LoginRegister>
                                    <AuthModeTabs
                                        mode=mode.into()
                                        on_login=on_login_tab
                                        on_register=on_register_tab
                                    />
                                </Show>
                            </aside>

                            <div class="auth-content">
                                <div class="auth-panel-card">
                                    <Show when=move || screen.get() == AuthScreen::LoginRegister>
                                        <div class="auth-chapter-head">
                                            <h2 class="auth-chapter-title">
                                                {move || {
                                                    let (title_key, _) = auth_chapter_keys(mode.get());
                                                    translate(i18n.locale.get(), title_key)
                                                }}
                                            </h2>
                                        </div>
                                        <p class="auth-chapter-lead">
                                            {move || {
                                                let (_, lead_key) = auth_chapter_keys(mode.get());
                                                translate(i18n.locale.get(), lead_key)
                                            }}
                                        </p>
                                    </Show>
                                    <Show when=move || screen.get() == AuthScreen::ForgotPassword>
                                        <div class="auth-chapter-head">
                                            <h2 class="auth-chapter-title">
                                                {move || translate(i18n.locale.get(), "auth.forgot.title")}
                                            </h2>
                                        </div>
                                        <p class="auth-chapter-lead">
                                            {move || translate(i18n.locale.get(), "auth.forgot.subtitle")}
                                        </p>
                                    </Show>
                                    {move || if show_redirect.get() {
                                        view! { <AuthRedirectingPanel /> }.into_any()
                                    } else {
                                        auth_forms().into_any()
                                    }}
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            </section>
        </Show>
    }
}
