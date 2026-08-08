use leptos::ev;
use leptos::prelude::*;
use leptos_router::NavigateOptions;
use leptos_router::components::A;
use leptos_router::hooks::{use_location, use_navigate, use_query_map};

use crate::auth_session::AuthSession;
use crate::components::TurnstileCaptcha;
use crate::i18n::{I18n, strip_locale_prefix, translate};
use crate::pages::auth_helpers::{
    api_error_message, hard_redirect, run_auth_async, schedule_navigate,
};
use nexxupp_api::{
    ApiClient, CaptchaConfigResponse, ForgotPasswordRequest, LoginRequest, MfaVerifyRequest,
    RegisterRequest, ResetPasswordRequest, captcha_config_disabled,
};

const AUTH_SHELL: &str =
    "w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px] py-12 sm:py-16 md:py-20";
const AUTH_ENTRY_SHELL: &str = "w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px]";
const AUTH_HEADER_Y: &str = "pt-16 sm:pt-20 md:pt-24 lg:pt-28 pb-6 sm:pb-8 md:pb-10";
const AUTH_STAGE_Y: &str = "pb-8 sm:pb-10 md:pb-12 lg:pb-14";
const AUTH_CONTENT_Y: &str = "pb-6 sm:pb-10 md:pb-12 lg:pb-14";
const AUTH_HERO_IMAGE: &str = "/hero/hero.png";
const AUTH_HEADLINE: &str = "w-full max-w-none sm:max-w-[36rem] md:max-w-[38rem] lg:max-w-[36rem] xl:max-w-[38rem] text-[2.375rem] sm:text-[2.625rem] md:text-[2.875rem] lg:text-[3.125rem] xl:text-[3.375rem] font-semibold leading-[1.14] sm:leading-[1.12] lg:leading-[1.15] tracking-[-0.02em] lg:tracking-[-0.025em] text-left text-hero";
const AUTH_PANEL: &str = "sm:py-[2.25rem] sm:px-8 sm:min-h-[280px] lg:py-11 lg:px-10 p-4 rounded-2xl block w-full border border-line bg-canvas-muted overflow-hidden";

const INPUT_CLASS: &str = "w-full min-h-[44px] px-4 py-3 rounded-xl border border-line bg-canvas text-brand placeholder-sage-faint focus:outline-none focus:border-brand/40 focus:ring-2 focus:ring-brand/15 transition duration-200";
const LABEL_CLASS: &str =
    "block text-xs font-semibold uppercase tracking-wider text-sage-light mb-2";
const BTN_PRIMARY: &str = "w-full min-h-[44px] py-3.5 rounded-xl font-semibold bg-accent hover:bg-accent-dark text-canvas shadow-md shadow-accent/15 active:scale-[0.98] transition duration-200 disabled:opacity-60";
const GO_LOGIN_LINK_CLASS: &str = "inline-flex mt-2 px-6 py-2.5 rounded-xl bg-canvas-elevated border border-line text-sm font-semibold text-sage-dark hover:text-brand transition";
const ERROR_BANNER_CLASS: &str =
    "text-sm text-red-700/90 bg-red-50 border border-red-200/80 rounded-xl px-4 py-3";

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
        "/verify" | "/auth/verify" => AuthScreen::VerifyEmail,
        "/reset-password" | "/auth/reset-password" => AuthScreen::ResetPassword,
        _ => AuthScreen::LoginRegister,
    }
}

fn is_auth_entry_path(path: &str) -> bool {
    let (stripped, _) = strip_locale_prefix(path);
    matches!(
        stripped.as_str(),
        "/auth" | "/auth/reset-password" | "/auth/verify" | "/reset-password" | "/verify"
    )
}

/// Safe in-app redirect target from `?return_to=` (OAuth paths may include `http://` in query values).
fn safe_return_to(query: &leptos_router::params::ParamsMap) -> Option<String> {
    let return_to = query.get("return_to")?;
    let path = return_to.split('?').next().unwrap_or(return_to.as_str());
    if path.starts_with('/')
        && !path.starts_with("//")
        && !path.starts_with("http://")
        && !path.starts_with("https://")
    {
        Some(return_to)
    } else {
        None
    }
}

/// OAuth `return_to` URLs carry a full query string — use a full navigation, not SPA `navigate()`.
fn complete_post_auth_redirect(
    navigate: impl Fn(&str, leptos_router::NavigateOptions) + Clone + 'static,
    query: &leptos_router::params::ParamsMap,
    i18n: &I18n,
) {
    if let Some(target) = safe_return_to(query) {
        hard_redirect(&target);
    } else {
        schedule_navigate(navigate, i18n.localize("/account"));
    }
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
    if is_auth_entry { entry_cls } else { normal_cls }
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
fn AuthSpinner() -> impl IntoView {
    view! {
        <svg class="w-[0.95rem] h-[0.95rem]" viewBox="0 0 24 24" fill="none" aria-hidden="true">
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
            <p class="text-[13px] font-light leading-relaxed text-sage-faint text-center">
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
        <div class="flex flex-col items-center justify-center text-center gap-3.5 min-h-[220px] py-10 px-6 animate-fade-up" role="status" aria-live="polite" aria-busy="true">
            <div class="w-8 h-8 border border-line/70 rounded-full" aria-hidden="true"></div>
            <p class="text-lg font-semibold tracking-tight text-hero">
                {move || translate(i18n.locale.get(), "auth.redirecting")}
            </p>
            <p class="text-[15px] font-light leading-relaxed text-sage max-w-[20rem]">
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
    #[prop(optional)] extra_disabled: Option<Signal<bool>>,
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
                "max-sm:w-full relative min-h-11 py-2 px-4 rounded-[0.8rem] text-sm font-semibold cursor-pointer transition-all text-canvas bg-brand border border-brand shadow-sm {}",
                ""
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
            <span class="relative inline-flex items-center justify-center min-w-[5.75rem] min-h-[1.3rem]">
                <span class="inline-flex items-center justify-center gap-[0.45rem] whitespace-nowrap transition-all opacity-100">
                    {move || translate(i18n.locale.get(), idle_key)}
                </span>
                <span class="inline-flex items-center justify-center gap-[0.45rem] whitespace-nowrap transition-all absolute inset-0 opacity-0 pointer-events-none">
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
        <nav class="lg:flex-col lg:pr-2 flex gap-0 border-b border-line" aria-label="Authentication">
            <button
                type="button"
                class=move || format!(
                    "lg:justify-start lg:mb-0 lg:mr-[-1px] lg:py-2 lg:px-3 flex-1 flex items-center justify-center gap-2 min-h-10 py-2 px-3.5 mb-[-1px] border-0 border-b border-transparent bg-transparent text-sage-light text-[13px] font-medium whitespace-nowrap cursor-pointer transition-all {}",
                    if mode.get() == AuthMode::Login { "text-hero" } else { "" }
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
                    "lg:justify-start lg:mb-0 lg:mr-[-1px] lg:py-2 lg:px-3 flex-1 flex items-center justify-center gap-2 min-h-10 py-2 px-3.5 mb-[-1px] border-0 border-b border-transparent bg-transparent text-sage-light text-[13px] font-medium whitespace-nowrap cursor-pointer transition-all {}",
                    if mode.get() == AuthMode::Register { "text-hero" } else { "" }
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
            <div class="rounded-2xl py-[0.95rem] px-4 text-[15px] leading-relaxed text-brand bg-[color-mix(in_srgb,var(--color-brand)5%,var(--color-canvas-muted))] border border-line/70" role="alert">{msg}</div>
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
        navigate(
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
    let (show_password, set_show_password) = signal(false);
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

    Effect::new(move |_| {
        if let Some(hint) = query.get().get("login_hint") {
            let hint = hint.trim();
            if !hint.is_empty() && email.get_untracked().is_empty() {
                set_email.set(hint.to_string());
            }
        }
    });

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
            complete_post_auth_redirect(navigate.clone(), &query.get(), &i18n);
        }
    };

    let go_login = {
        let navigate = navigate.clone();
        move || {
            let target = i18n.localize("/auth");
            navigate(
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
                complete_post_auth_redirect(navigate.clone(), &query.get(), &i18n);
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
                set_error.set(Some(translate(
                    i18n.locale.get_untracked(),
                    "auth.error.required",
                )));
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
                set_error.set(Some(translate(
                    i18n.locale.get_untracked(),
                    "auth.error.required",
                )));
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
            navigate(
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
            navigate(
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
        let switch = switch_to_login;
        move |_| switch.run(())
    });
    let on_register_tab = Callback::new({
        let switch = switch_to_register;
        move |_| switch.run(())
    });

    let auth_forms = move || {
        let entry = is_auth_entry.get();
        let field_cls = auth_or(entry, "flex flex-col gap-[0.4rem]", "");
        let label_cls = auth_or(
            entry,
            "font-mono text-[0.6875rem] font-semibold tracking-wider uppercase text-sage-light",
            LABEL_CLASS,
        );
        let input_cls = auth_or(
            entry,
            "min-h-12 py-2.5 px-3.5 rounded-[0.85rem] border border-line bg-canvas text-hero text-base transition-all",
            INPUT_CLASS,
        );
        let form_cls = auth_or(entry, "grid gap-4", "space-y-6");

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
                <div class=auth_or(entry, "py-1 px-0", "text-center py-4 space-y-3")>
                    <h2 class=auth_or(entry, "text-lg font-semibold text-hero mb-2", "text-xl font-semibold text-hero")>
                        {move || match screen.get() {
                            AuthScreen::VerifyEmail => translate(i18n.locale.get(), "auth.verify.success_title"),
                            AuthScreen::ForgotPassword => translate(i18n.locale.get(), "auth.forgot.success_title"),
                            AuthScreen::ResetPassword => translate(i18n.locale.get(), "auth.reset.success_title"),
                            _ => translate(i18n.locale.get(), "auth.register.success_title"),
                        }}
                    </h2>
                    <p class=auth_or(entry, "text-sm leading-relaxed text-sage", "text-sage text-sm leading-relaxed")>{message}</p>
                    <GoToLoginLink i18n=i18n />
                </div>
            }
            .into_any();
        }

        if let Some(message) = register_success.get() {
            return view! {
                <div class=auth_or(entry, "py-1 px-0", "text-center py-4 space-y-3")>
                    <h2 class=auth_or(entry, "text-lg font-semibold text-hero mb-2", "text-xl font-semibold text-hero")>
                        {translate(i18n.locale.get(), "auth.register.success_title")}
                    </h2>
                    <p class=auth_or(entry, "text-sm leading-relaxed text-sage", "text-sage text-sm leading-relaxed")>{message}</p>
                    {entry.then(|| view! {
                        <div class="max-sm:flex-col flex gap-[0.6rem] mt-5">
                            <button
                                type="button"
                                class="max-sm:w-full relative min-h-11 py-2 px-4 rounded-[0.8rem] text-sm font-semibold cursor-pointer transition-all text-canvas bg-brand border border-brand shadow-sm"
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
                    <p class=auth_or(entry, "sm:text-sm sm:mb-6 text-[13px] font-light leading-relaxed text-sage max-w-[40rem] mb-5", "text-sage text-sm leading-relaxed")>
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
                        <div class="max-sm:flex-col flex gap-[0.6rem] mt-5">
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
                    <div class=move || if entry { "max-sm:flex-col flex gap-[0.6rem] mt-5" } else { "" }>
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
                            class=auth_or(entry, "max-sm:w-full relative min-h-11 py-2 px-4 rounded-[0.8rem] text-sm font-semibold cursor-pointer transition-all text-sage-dark bg-transparent border border-line", "w-full text-sm text-sage-light hover:text-brand transition")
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
                                <p class=auth_or(entry, "text-[13px] font-light leading-relaxed text-sage-faint", "mt-2 text-xs text-sage-light leading-relaxed")>
                                    {translate(i18n.locale.get(), "auth.register.password_hint")}
                                </p>
                            </div>
                            {entry.then(|| view! { <AuthEntryBanner message=error.into() /> })}
                            {(!entry).then(|| view! { <ErrorBanner message=error.into() /> })}
                            {entry.then(|| view! {
                                <div class="max-sm:flex-col flex gap-[0.6rem] mt-5">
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
                    <label for="" class=label_cls>
                        {translate(i18n.locale.get(), "auth.form.email")}
                    </label>
                    <input
                        id=""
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
                        <label for="" class=label_cls>
                            {translate(i18n.locale.get(), "auth.register.username")}
                        </label>
                        <input
                            id=""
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
                    <div class="relative">
                        <input
                            id="auth-password"
                            type=move || if show_password.get() { "text" } else { "password" }
                            autocomplete=move || if mode.get() == AuthMode::Login { "current-password" } else { "new-password" }
                            required
                            prop:value=move || password.get()
                            on:input=move |ev| set_password.set(event_target_value(&ev))
                            class=format!("{input_cls} pe-12")
                            placeholder=move || translate(i18n.locale.get(), "auth.form.password_placeholder")
                        />
                        <button
                            type="button"
                            class="absolute inset-y-0 end-0 flex items-center justify-center w-11 text-sage-light hover:text-brand transition-colors focus-visible:outline-none focus-visible:text-brand"
                            aria-label=move || {
                                if show_password.get() {
                                    translate(i18n.locale.get(), "auth.form.hide_password")
                                } else {
                                    translate(i18n.locale.get(), "auth.form.show_password")
                                }
                            }
                            aria-pressed=move || show_password.get().to_string()
                            on:click=move |ev| {
                                ev.prevent_default();
                                set_show_password.update(|v| *v = !*v);
                            }
                        >
                            {move || if show_password.get() {
                                view! {
                                    <svg class="h-[18px] w-[18px]" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                        <path d="M17.94 17.94A10.07 10.07 0 0 1 12 20c-7 0-11-8-11-8a18.45 18.45 0 0 1 5.06-5.94"/>
                                        <path d="M9.9 4.24A9.12 9.12 0 0 1 12 4c7 0 11 8 11 8a18.5 18.5 0 0 1-2.16 3.19"/>
                                        <path d="M14.12 14.12a3 3 0 1 1-4.24-4.24"/>
                                        <line x1="1" y1="1" x2="23" y2="23"/>
                                    </svg>
                                }.into_any()
                            } else {
                                view! {
                                    <svg class="h-[18px] w-[18px]" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                        <path d="M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z"/>
                                        <circle cx="12" cy="12" r="3"/>
                                    </svg>
                                }.into_any()
                            }}
                        </button>
                    </div>
                    {(mode.get() == AuthMode::Register).then(|| view! {
                        <p class=auth_or(entry, "text-[13px] font-light leading-relaxed text-sage-faint", "mt-2 text-xs text-sage-light leading-relaxed")>
                            {translate(i18n.locale.get(), "auth.register.password_hint")}
                        </p>
                    })}
                    {(mode.get() == AuthMode::Login).then(|| view! {
                        <button type="button" on:click=show_forgot class=auth_or(entry, "self-start text-[13px] font-medium text-sage-light bg-[none] border-0 p-0 cursor-pointer transition-all", "mt-2 text-xs text-sage-light hover:text-brand transition")>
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
                                <p class="text-[13px] font-light leading-relaxed text-sage-faint text-center">
                                    {translate(i18n.locale.get(), "auth.captcha.loading")}
                                </p>
                                <div class="min-h-[70px] rounded-[0.85rem] border border-line" aria-hidden="true"></div>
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
                    <div class="max-sm:flex-col flex gap-[0.6rem] mt-5">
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
                <section class="w-full overflow-x-hidden">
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
                            <div class="sm:mt-8 flex items-center gap-2 mt-5">
                                <span class="inline-flex items-center gap-[0.45rem] py-[0.45rem] px-[0.8rem] rounded-full border border-line bg-canvas font-mono text-[0.6875rem] font-semibold tracking-[0.04em] text-sage">
                                    {move || translate(i18n.locale.get(), "auth.visual.pill_identity")}
                                </span>
                                <span class="inline-flex items-center gap-[0.45rem] py-[0.45rem] px-[0.8rem] rounded-full border border-line bg-canvas font-mono text-[0.6875rem] font-semibold tracking-[0.04em] text-sage">
                                    {move || translate(i18n.locale.get(), "auth.visual.pill_products")}
                                </span>
                            </div>
                        </div>
                    </div>

                    <div class=format!("{AUTH_ENTRY_SHELL} {AUTH_STAGE_Y} animate-fade-up")>
                        <img
                            src=AUTH_HERO_IMAGE
                            alt="Nexxupp research environment"
                            class="block w-full min-h-[220px] sm:min-h-[280px] md:min-h-[360px] lg:min-h-[420px] rounded-lg object-cover object-center"
                        />
                    </div>

                    <div class=format!("{AUTH_ENTRY_SHELL} {AUTH_CONTENT_Y} animate-fade-up")>
                        <div class=AUTH_PANEL>
                            <div class="lg:grid-cols-[19rem_minmax(0,_1fr)] lg:gap-12 grid grid-cols-1 gap-7">
                                <aside class="lg:sticky lg:top-[4.5rem] flex flex-col gap-5 min-w-0">
                                    <div class="rounded-2xl bg-canvas border border-line p-5 flex flex-col gap-4">
                                        <div class="flex items-start gap-3.5">
                                            <div class="shrink-0 w-[3.25rem] h-[3.25rem] rounded-[0.9rem] flex items-center justify-center text-hero bg-canvas-muted border border-line" aria-hidden="true">
                                                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75">
                                                    <rect x="5" y="11" width="14" height="10" rx="2"/>
                                                    <path d="M8 11V8a4 4 0 0 1 8 0v3"/>
                                                </svg>
                                            </div>
                                            <div class="min-w-0 flex-1">
                                                <p class="font-mono text-[0.625rem] font-medium tracking-wider uppercase text-sage-faint mb-[0.35rem]">
                                                    {move || translate(i18n.locale.get(), "auth.rail.identity")}
                                                </p>
                                                <p class="text-[15px] font-semibold tracking-tight leading-snug text-hero">Nexxupp</p>
                                                <p class="mt-[0.35rem] font-mono text-[0.6875rem] font-medium tracking-[0.03em] text-sage-light">
                                                    {move || if mode.get() == AuthMode::Register {
                                                        translate(i18n.locale.get(), "nav.signup")
                                                    } else {
                                                        translate(i18n.locale.get(), "nav.login")
                                                    }}
                                                </p>
                                            </div>
                                        </div>
                                        <p class="text-[13px] font-light leading-relaxed text-sage">
                                            {move || translate(i18n.locale.get(), "auth.sidebar.lead")}
                                        </p>
                                        <dl class="flex flex-col m-0 p-0 border-t border-b border-line">
                                            <div class="flex justify-between gap-4 py-[0.8rem] px-0 border-b border-line [animation-delay:120ms]">
                                                <dt class="font-mono text-[0.6875rem] font-medium tracking-[0.05em] uppercase text-sage-faint">
                                                    {move || translate(i18n.locale.get(), "auth.sidebar.metric_sso")}
                                                </dt>
                                                <dd class="text-[13px] font-medium text-sage-dark text-right">SSO</dd>
                                            </div>
                                            <div class="flex justify-between gap-4 py-[0.8rem] px-0 border-b border-line [animation-delay:190ms]">
                                                <dt class="font-mono text-[0.6875rem] font-medium tracking-[0.05em] uppercase text-sage-faint">
                                                    {move || translate(i18n.locale.get(), "auth.sidebar.metric_products")}
                                                </dt>
                                                <dd class="text-[13px] font-medium text-sage-dark text-right">All</dd>
                                            </div>
                                            <div class="flex justify-between gap-4 py-[0.8rem] px-0 border-b border-line [animation-delay:260ms]">
                                                <dt class="font-mono text-[0.6875rem] font-medium tracking-[0.05em] uppercase text-sage-faint">
                                                    {move || translate(i18n.locale.get(), "auth.sidebar.metric_secure")}
                                                </dt>
                                                <dd class="text-[13px] font-medium text-sage-dark text-right">MFA</dd>
                                            </div>
                                        </dl>
                                    </div>
                                    <Show when=move || screen.get() == AuthScreen::LoginRegister>
                                        <AuthModeTabs
                                            mode=mode
                                            on_login=on_login_tab
                                            on_register=on_register_tab
                                        />
                                    </Show>
                                </aside>

                                <div class="min-w-0 flex flex-col gap-5">
                                    <div class="p-0 border-0 bg-transparent">
                                        <Show when=move || screen.get() == AuthScreen::LoginRegister>
                                            <div class="flex gap-[0.5rem 0.85rem] mb-[0.6rem] pb-4 border-b border-line">
                                                <h2 class="sm:text-lg text-base font-semibold tracking-tight text-hero leading-snug">
                                                    {move || {
                                                        let (title_key, _) = auth_chapter_keys(mode.get());
                                                        translate(i18n.locale.get(), title_key)
                                                    }}
                                                </h2>
                                            </div>
                                            <p class="sm:text-sm sm:mb-6 text-[13px] font-light leading-relaxed text-sage max-w-[40rem] mb-5">
                                                {move || {
                                                    let (_, lead_key) = auth_chapter_keys(mode.get());
                                                    translate(i18n.locale.get(), lead_key)
                                                }}
                                            </p>
                                        </Show>
                                        <Show when=move || screen.get() == AuthScreen::ForgotPassword>
                                            <div class="flex gap-[0.5rem 0.85rem] mb-[0.6rem] pb-4 border-b border-line">
                                                <h2 class="sm:text-lg text-base font-semibold tracking-tight text-hero leading-snug">
                                                    {move || translate(i18n.locale.get(), "auth.forgot.title")}
                                                </h2>
                                            </div>
                                            <p class="sm:text-sm sm:mb-6 text-[13px] font-light leading-relaxed text-sage max-w-[40rem] mb-5">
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
