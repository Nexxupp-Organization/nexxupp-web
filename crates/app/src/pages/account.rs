use leptos::ev;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::NavigateOptions;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;

use crate::auth_session::AuthSession;
use crate::i18n::{I18n, translate};
use crate::pages::auth_helpers::{api_error_message, mfa_qr_png_data_url, mfa_qr_svg};
use crate::soft_load::{await_min_skeleton, loading_started};
use nexxupp_api::{
    ApiClient, ApiError, ChangePasswordRequest, MfaEnableRequest, MfaSetupResponse,
    ProductCatalogItem, ProductUserStatus, SessionResponse, UpdateProfileRequest,
    UpdateUserSettingsRequest, UserResponse, UserSearchResult,
};
use wasm_bindgen::JsCast;

const ACCOUNT_SHELL: &str = "w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px]";
const ACCOUNT_HEADER_Y: &str = "pt-16 sm:pt-20 md:pt-24 lg:pt-28 pb-6 sm:pb-8 md:pb-10";
const ACCOUNT_CONTENT_Y: &str = "pb-6 sm:pb-10 md:pb-12 lg:pb-14";
const ACCOUNT_HEADLINE: &str = "w-full max-w-none sm:max-w-[36rem] md:max-w-[38rem] lg:max-w-[36rem] xl:max-w-[38rem] text-[2.375rem] sm:text-[2.625rem] md:text-[2.875rem] lg:text-[3.125rem] xl:text-[3.375rem] font-semibold leading-[1.14] sm:leading-[1.12] lg:leading-[1.15] tracking-[-0.02em] lg:tracking-[-0.025em] text-left text-hero";
const ACCOUNT_PANEL: &str = "sm:py-[2.25rem] sm:px-8 sm:rounded-2xl sm:min-h-[280px] lg:py-11 lg:px-10 lg:rounded-2xl p-4 rounded-2xl block w-full border border-line bg-canvas-muted overflow-hidden";

fn email_initial(email: &str) -> String {
    email.chars().next().unwrap_or('?').to_uppercase().collect()
}

fn looks_like_device_id(value: &str) -> bool {
    let value = value.trim();
    if value.is_empty() {
        return false;
    }
    if value.contains(' ') {
        return false;
    }
    if value.contains("Mozilla") || value.contains('/') {
        return false;
    }
    value.len() >= 20
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ':'))
}

fn parse_user_agent_label(ua: &str) -> String {
    let browser = if ua.contains("Edg/") {
        "Edge"
    } else if ua.contains("Firefox/") {
        "Firefox"
    } else if ua.contains("Chrome/") || ua.contains("CriOS/") {
        "Chrome"
    } else if ua.contains("Safari/") && !ua.contains("Chrome") {
        "Safari"
    } else {
        "Browser"
    };

    let os = if ua.contains("iPad") {
        "iPad"
    } else if ua.contains("iPhone") {
        "iPhone"
    } else if ua.contains("Android") {
        "Android"
    } else if ua.contains("Mac OS X") || ua.contains("Macintosh") {
        "macOS"
    } else if ua.contains("Windows") {
        "Windows"
    } else if ua.contains("Linux") {
        "Linux"
    } else {
        "Unknown OS"
    };

    format!("{browser} · {os}")
}

fn session_device_name(device: Option<&str>, is_current: bool) -> Option<String> {
    let raw = device?.trim();
    if raw.is_empty() {
        return None;
    }

    if looks_like_device_id(raw) {
        return None;
    }

    if raw.contains("Mozilla/") || raw.len() > 64 {
        return Some(parse_user_agent_label(raw));
    }

    if raw.len() <= 48 {
        return Some(raw.to_string());
    }

    if is_current {
        None
    } else {
        Some(parse_user_agent_label(raw))
    }
}

fn format_session_time(raw: &str) -> String {
    let date = raw.split('T').next().unwrap_or(raw);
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum AccountTab {
    Profile,
    Preferences,
    Security,
    Sessions,
}

fn protection_level(verified: bool, mfa: bool) -> (&'static str, u8) {
    match (verified, mfa) {
        (true, true) => ("account.shield.strong", 100),
        (true, false) => ("account.shield.good", 62),
        (false, true) => ("account.shield.good", 55),
        (false, false) => ("account.shield.basic", 28),
    }
}

fn event_target_checked(ev: &ev::Event) -> bool {
    ev.target()
        .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
        .map(|el| el.checked())
        .unwrap_or(false)
}

/// Common IANA zones for the preferences picker (backend validates any IANA id).
const COMMON_TIMEZONES: &[&str] = &[
    "UTC",
    "America/New_York",
    "America/Chicago",
    "America/Denver",
    "America/Los_Angeles",
    "America/Sao_Paulo",
    "Europe/London",
    "Europe/Paris",
    "Europe/Berlin",
    "Europe/Moscow",
    "Africa/Cairo",
    "Asia/Dubai",
    "Asia/Kolkata",
    "Asia/Singapore",
    "Asia/Shanghai",
    "Asia/Tokyo",
    "Asia/Seoul",
    "Australia/Sydney",
    "Pacific/Auckland",
];

#[component]
fn AccountSpinner() -> impl IntoView {
    view! {
        <svg class="w-[0.95rem] h-[0.95rem] shrink-0" viewBox="0 0 24 24" fill="none" aria-hidden="true">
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
                "relative inline-flex items-center justify-center min-h-11 px-[1.1rem] py-[0.55rem] rounded-[0.8rem] text-sm font-semibold cursor-pointer transition-all select-none {btn_class} {}",
                ""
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
            <span class="relative inline-flex items-center justify-center min-w-[5.75rem] min-h-[1.3rem]">
                <span class="inline-flex items-center justify-center gap-[0.45rem] whitespace-nowrap transition-all opacity-100">
                    {move || idle_text.get()}
                </span>
                <span class="inline-flex items-center justify-center gap-[0.45rem] whitespace-nowrap transition-all absolute inset-0 opacity-0 pointer-events-none">
                    <AccountSpinner />
                    {move || busy_text.get()}
                </span>
            </span>
        </button>
    }
}

#[component]
fn AccountTabsNav(
    active: ReadSignal<AccountTab>,
    on_select: Callback<AccountTab>,
) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let tabs = [
        (AccountTab::Profile, "account.nav.general", "profile"),
        (AccountTab::Preferences, "account.nav.preferences", "prefs"),
        (AccountTab::Security, "account.nav.security", "security"),
        (AccountTab::Sessions, "account.nav.sessions", "devices"),
    ];

    view! {
        <nav class="flex flex-row lg:flex-col gap-1 p-1 rounded-2xl border border-line bg-canvas-muted/50 overflow-x-auto" aria-label="Account sections">
            {tabs
                .into_iter()
                .map(|(tab, label_key, icon)| {
                    let is_active = move || active.get() == tab;
                    view! {
                        <button
                            type="button"
                            class=move || format!(
                                "flex items-center gap-2 px-3 py-2.5 rounded-xl text-sm font-medium text-sage-dark hover:bg-canvas whitespace-nowrap transition-colors {}",
                                if is_active() { "bg-canvas text-brand shadow-sm" } else { "" }
                            )
                            aria-current=move || if is_active() { "true" } else { "false" }
                            on:click=move |_| on_select.run(tab)
                        >
                            {match icon {
                                "profile" => view! {
                                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75">
                                        <circle cx="12" cy="8" r="4"/>
                                        <path d="M4 20c0-4 3.6-7 8-7s8 3 8 7"/>
                                    </svg>
                                }.into_any(),
                                "prefs" => view! {
                                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75">
                                        <circle cx="12" cy="12" r="3"/>
                                        <path d="M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9c.3.6.9 1 1.6 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z"/>
                                    </svg>
                                }.into_any(),
                                "security" => view! {
                                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75">
                                        <path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/>
                                    </svg>
                                }.into_any(),
                                _ => view! {
                                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75">
                                        <rect x="3" y="4" width="18" height="12" rx="2"/>
                                        <path d="M8 20h8m-4-4v4"/>
                                    </svg>
                                }.into_any(),
                            }}
                            <span>{move || translate(i18n.locale.get(), label_key)}</span>
                        </button>
                    }
                })
                .collect_view()}
        </nav>
    }
}

#[component]
fn SessionRow(
    device: Option<String>,
    ip: Option<String>,
    created_at: String,
    is_current: bool,
    session_id: String,
    index: usize,
    busy: Signal<bool>,
    on_revoke: Callback<String>,
) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let device_label = move || {
        session_device_name(device.as_deref(), is_current).unwrap_or_else(|| {
            if is_current {
                translate(i18n.locale.get(), "account.sessions.this_device")
            } else {
                translate(i18n.locale.get(), "account.sessions.unknown_device")
            }
        })
    };
    let title_label = device_label();
    let time_label = format_session_time(&created_at);
    let ip_value = ip.filter(|value| !value.is_empty());
    let _row_delay = format!("{}ms", 120 + index.saturating_mul(70));

    view! {
        <div
            class=format!(" {}", if is_current { "bg-transparent" } else { "" }
            )
        >
            <div class="min-w-0">
                <p class="text-[13px] font-medium text-hero leading-snug overflow-hidden whitespace-nowrap" title=title_label.clone()>
                    {device_label}
                </p>
                <div class="flex items-center gap-[0.35rem 0.5rem] mt-[0.15rem] text-[0.6875rem] text-sage-faint leading-snug">
                    {ip_value.as_ref().map(|value| view! {
                        <span>{value.clone()}</span>
                    })}
                    {ip_value.is_some().then(|| view! {
                        <span class="text-line select-none" aria-hidden="true">"·"</span>
                    })}
                    <span>{time_label.clone()}</span>
                </div>
            </div>
            {if is_current {
                view! {
                    <span class="shrink-0 font-mono text-[0.625rem] font-medium tracking-[0.04em] text-sage-light">
                        {move || translate(i18n.locale.get(), "account.sessions.current_short")}
                    </span>
                }.into_any()
            } else {
                let id = session_id.clone();
                view! {
                    <button
                        type="button"
                        class="shrink-0 py-[0.2rem] px-0 border-0 bg-[none] text-xs font-medium text-sage-faint cursor-pointer transition-all"
                        disabled=move || busy.get()
                        on:click=move |_| on_revoke.run(id.clone())
                    >
                        {move || translate(i18n.locale.get(), "account.sessions.revoke")}
                    </button>
                }.into_any()
            }}
        </div>
    }
}

#[component]
fn AccountLoadingSkeleton() -> impl IntoView {
    view! {
        <div class="lg:grid-cols-[19rem_minmax(0,_1fr)] lg:gap-12 grid grid-cols-1 gap-7" aria-busy="true" aria-live="polite">
            <div class="space-y-4">
                <div class="rounded-xl h-28 w-full rounded-2xl"></div>
                <div class="space-y-2">
                    <div class="rounded-xl h-3 w-24"></div>
                    <div class="rounded-xl h-3 w-32"></div>
                    <div class="rounded-xl h-3 w-28"></div>
                </div>
                <div class="flex gap-2 pt-2">
                    <div class="rounded-xl h-9 w-full"></div>
                    <div class="rounded-xl h-9 w-full"></div>
                    <div class="rounded-xl h-9 w-full"></div>
                </div>
            </div>
            <div class="space-y-5">
                <div class="rounded-xl h-8 w-40"></div>
                <div class="rounded-xl h-4 w-full"></div>
                <div class="rounded-xl h-4 w-11/12"></div>
                <div class="rounded-xl h-32 w-full rounded-2xl"></div>
                <div class="rounded-xl h-10 w-36"></div>
            </div>
        </div>
    }
}

#[component]
fn AccountBanner(message: Signal<Option<String>>, kind: &'static str) -> impl IntoView {
    view! {
        {move || message.get().map(|msg| view! {
            <div
                class=format!("rounded-xl px-4 py-3 text-sm mb-4")
                role=if kind == "error" { "alert" } else { "status" }
            >
                {msg}
            </div>
        })}
    }
}

#[component]
pub fn AccountPage() -> impl IntoView {
    let i18n = I18n::use_ctx();
    let api = expect_context::<ApiClient>();
    let session = AuthSession::use_ctx();
    let navigate = use_navigate();

    let (loading, set_loading) = signal(true);
    let (load_error, set_load_error) = signal(false);
    let (auth_required, set_auth_required) = signal(false);
    let (user, set_user) = signal::<Option<UserResponse>>(None);
    let (sessions, set_sessions) = signal::<Vec<SessionResponse>>(Vec::new());
    let (mfa_enabled, set_mfa_enabled) = signal(false);
    let (backup_remaining, set_backup_remaining) = signal(0i64);

    let (mfa_setup, set_mfa_setup) = signal::<Option<MfaSetupResponse>>(None);
    let (mfa_code, set_mfa_code) = signal(String::new());
    let (backup_codes, set_backup_codes) = signal::<Option<Vec<String>>>(None);
    let (password_or_code, set_password_or_code) = signal(String::new());
    let (session_password, set_session_password) = signal(String::new());

    let (current_password, set_current_password) = signal(String::new());
    let (new_password, set_new_password) = signal(String::new());
    let (username_edit, set_username_edit) = signal(String::new());
    let (search_query, set_search_query) = signal(String::new());
    let (search_results, set_search_results) = signal::<Vec<UserSearchResult>>(Vec::new());

    // Preferences (backend /me/settings)
    let (pref_locale, set_pref_locale) = signal("en".to_string());
    let (pref_theme, set_pref_theme) = signal("system".to_string());
    let (pref_timezone, set_pref_timezone) = signal("UTC".to_string());
    let (pref_week_starts, set_pref_week_starts) = signal(1i8);
    let (pref_date_format, set_pref_date_format) = signal("YYYY-MM-DD".to_string());
    let (pref_time_format, set_pref_time_format) = signal("24h".to_string());
    let (pref_email_notifications, set_pref_email_notifications) = signal(true);
    let (pref_default_product, set_pref_default_product) = signal(String::new());
    let (enabled_products, set_enabled_products) = signal::<Vec<ProductCatalogItem>>(Vec::new());
    let (delete_password, set_delete_password) = signal(String::new());
    let (confirm_delete, set_confirm_delete) = signal(false);

    let (busy, set_busy) = signal(false);
    let (error, set_error) = signal::<Option<String>>(None);
    let (success, set_success) = signal::<Option<String>>(None);
    let (active_tab, set_active_tab) = signal(AccountTab::Profile);

    let on_tab_select = Callback::new(move |tab: AccountTab| {
        set_active_tab.set(tab);
    });

    let go_login = Callback::new({
        let navigate = navigate.clone();
        move |_: ()| {
            let target = i18n.localize("/auth");
            navigate(
                &target,
                NavigateOptions {
                    replace: true,
                    ..Default::default()
                },
            );
        }
    });

    let fetch_profile = {
        let api = api.clone();
        move |show_loading: bool| {
            let api = api.clone();
            let started = if show_loading {
                set_loading.set(true);
                set_auth_required.set(false);
                set_load_error.set(false);
                Some(loading_started())
            } else {
                None
            };
            set_error.set(None);
            wasm_bindgen_futures::spawn_local(async move {
                let mut result = api.me().await;

                if let Err(ApiError::Api { status: 401, .. }) = &result
                    && session.logged_in.get_untracked()
                {
                    gloo_timers::future::TimeoutFuture::new(200).await;
                    result = api.me().await;
                }

                match result {
                    Ok(profile) => {
                        session.mark_logged_in();
                        set_username_edit.set(profile.username.clone().unwrap_or_default());
                        let s = profile.settings.clone();
                        set_pref_locale.set(s.locale.clone());
                        set_pref_theme.set(s.theme.clone());
                        set_pref_timezone.set(s.timezone.clone());
                        set_pref_week_starts.set(s.week_starts_on);
                        set_pref_date_format.set(s.date_format.clone());
                        set_pref_time_format.set(s.time_format.clone());
                        set_pref_email_notifications.set(s.email_notifications);
                        set_pref_default_product
                            .set(s.default_product_slug.clone().unwrap_or_default());
                        set_user.set(Some(profile));
                        set_load_error.set(false);
                        set_auth_required.set(false);
                        if let Ok(status) = api.auth_mfa_status().await {
                            set_mfa_enabled.set(status.mfa_enabled);
                            set_backup_remaining.set(status.backup_codes_remaining);
                        }
                        if let Ok(list) = api.auth_sessions().await {
                            set_sessions.set(list);
                        }
                        if let Ok(products) = api.my_products().await {
                            set_enabled_products.set(
                                products
                                    .products
                                    .into_iter()
                                    .filter(|p| p.status == ProductUserStatus::Enabled)
                                    .collect(),
                            );
                        }
                    }
                    Err(err) => {
                        if matches!(&err, ApiError::Api { status: 401, .. }) {
                            set_user.set(None);
                            set_sessions.set(Vec::new());
                            session.mark_logged_out();
                            set_auth_required.set(true);
                            set_load_error.set(false);
                        } else {
                            set_load_error.set(true);
                            if !show_loading {
                                set_error.set(Some(api_error_message(&err)));
                            }
                        }
                    }
                }
                if let Some(started) = started {
                    await_min_skeleton(started).await;
                    set_loading.set(false);
                }
            });
        }
    };

    let reload = Callback::new({
        let fetch_profile = fetch_profile.clone();
        move |_: ()| fetch_profile(true)
    });

    let refresh = Callback::new({
        let fetch_profile = fetch_profile.clone();
        move |_: ()| fetch_profile(false)
    });

    Effect::new(move |_| reload.run(()));

    let on_save_username = Callback::new({
        let api = api.clone();
        move |_| {
            if busy.get_untracked() {
                return;
            }
            let value = username_edit.get_untracked().trim().to_string();
            set_busy.set(true);
            set_error.set(None);
            set_success.set(None);
            let api = api.clone();
            spawn_local(async move {
                let body = UpdateProfileRequest {
                    username: if value.is_empty() { None } else { Some(value) },
                    remove_avatar: false,
                };
                match api.update_profile(&body).await {
                    Ok(profile) => {
                        set_user.set(Some(profile.clone()));
                        set_username_edit.set(profile.username.unwrap_or_default());
                        set_success.set(Some("Profile updated.".to_string()));
                        refresh.run(());
                    }
                    Err(err) => set_error.set(Some(api_error_message(&err))),
                }
                set_busy.set(false);
            });
        }
    });

    let on_remove_avatar = Callback::new({
        let api = api.clone();
        move |_| {
            if busy.get_untracked() {
                return;
            }
            set_busy.set(true);
            set_error.set(None);
            let api = api.clone();
            spawn_local(async move {
                let body = UpdateProfileRequest {
                    username: None,
                    remove_avatar: true,
                };
                match api.update_profile(&body).await {
                    Ok(profile) => {
                        set_user.set(Some(profile));
                        set_success.set(Some("Avatar removed.".to_string()));
                        refresh.run(());
                    }
                    Err(err) => set_error.set(Some(api_error_message(&err))),
                }
                set_busy.set(false);
            });
        }
    });

    let on_avatar_file = Callback::new({
        let api = api.clone();
        move |ev: ev::Event| {
            if busy.get_untracked() {
                return;
            }
            let Some(target) = ev.target() else { return };
            let Ok(input) = target.dyn_into::<web_sys::HtmlInputElement>() else {
                return;
            };
            let Some(files) = input.files() else { return };
            let Some(file) = files.get(0) else { return };
            set_busy.set(true);
            set_error.set(None);
            let api = api.clone();
            spawn_local(async move {
                match api.upload_avatar(file).await {
                    Ok(profile) => {
                        set_user.set(Some(profile));
                        set_success.set(Some("Avatar uploaded.".to_string()));
                        refresh.run(());
                    }
                    Err(err) => set_error.set(Some(api_error_message(&err))),
                }
                set_busy.set(false);
            });
        }
    });

    let on_search_users = Callback::new({
        let api = api.clone();
        move |_| {
            let q = search_query.get_untracked().trim().to_string();
            if q.is_empty() {
                set_search_results.set(Vec::new());
                return;
            }
            let api = api.clone();
            spawn_local(async move {
                match api.search_users(&q, 10).await {
                    Ok(results) => set_search_results.set(results),
                    Err(err) => set_error.set(Some(api_error_message(&err))),
                }
            });
        }
    });

    let on_change_password = Callback::new({
        let api = api.clone();
        move |ev: ev::SubmitEvent| {
            ev.prevent_default();
            if busy.get_untracked() {
                return;
            }
            let current = current_password.get_untracked();
            let new_pw = new_password.get_untracked();
            if current.is_empty() || new_pw.is_empty() {
                set_error.set(Some(translate(
                    i18n.locale.get_untracked(),
                    "account.error.password_required",
                )));
                return;
            }
            set_busy.set(true);
            set_error.set(None);
            set_success.set(None);
            let api = api.clone();
            spawn_local(async move {
                match api
                    .auth_change_password(&ChangePasswordRequest {
                        current_password: current,
                        new_password: new_pw,
                    })
                    .await
                {
                    Ok(response) => {
                        set_success.set(Some(response.message));
                        set_current_password.set(String::new());
                        set_new_password.set(String::new());
                        go_login.run(());
                    }
                    Err(err) => set_error.set(Some(api_error_message(&err))),
                }
                set_busy.set(false);
            });
        }
    });

    let on_mfa_setup = Callback::new({
        let api = api.clone();
        move |_| {
            if busy.get_untracked() {
                return;
            }
            set_busy.set(true);
            set_error.set(None);
            set_success.set(None);
            set_backup_codes.set(None);
            set_mfa_code.set(String::new());
            let api = api.clone();
            spawn_local(async move {
                match api.auth_mfa_setup().await {
                    Ok(setup) => set_mfa_setup.set(Some(setup)),
                    Err(err) => set_error.set(Some(api_error_message(&err))),
                }
                set_busy.set(false);
            });
        }
    });

    let on_mfa_enable = Callback::new({
        let api = api.clone();
        move |ev: ev::SubmitEvent| {
            ev.prevent_default();
            if busy.get_untracked() {
                return;
            }
            let code = mfa_code.get_untracked().trim().to_string();
            if code.is_empty() {
                set_error.set(Some(translate(
                    i18n.locale.get_untracked(),
                    "account.error.mfa_code_required",
                )));
                return;
            }
            set_busy.set(true);
            set_error.set(None);
            set_success.set(None);
            let api = api.clone();
            spawn_local(async move {
                match api.auth_mfa_enable(&MfaEnableRequest { code }).await {
                    Ok(response) => {
                        set_success.set(Some(response.message));
                        set_backup_codes.set(Some(response.backup_codes));
                        set_mfa_setup.set(None);
                        set_mfa_code.set(String::new());
                        refresh.run(());
                    }
                    Err(err) => set_error.set(Some(api_error_message(&err))),
                }
                set_busy.set(false);
            });
        }
    });

    let on_mfa_disable = Callback::new({
        let api = api.clone();
        move |_| {
            if busy.get_untracked() {
                return;
            }
            let value = password_or_code.get_untracked().trim().to_string();
            if value.is_empty() {
                set_error.set(Some(translate(
                    i18n.locale.get_untracked(),
                    "account.error.auth_required",
                )));
                return;
            }
            set_busy.set(true);
            set_error.set(None);
            set_success.set(None);
            let api = api.clone();
            spawn_local(async move {
                match api.auth_mfa_disable(&value).await {
                    Ok(response) => {
                        session.mark_logged_out();
                        set_success.set(Some(response.message));
                        set_password_or_code.set(String::new());
                        set_mfa_setup.set(None);
                        set_backup_codes.set(None);
                        go_login.run(());
                    }
                    Err(err) => set_error.set(Some(api_error_message(&err))),
                }
                set_busy.set(false);
            });
        }
    });

    let on_regenerate_backup = Callback::new({
        let api = api.clone();
        move |_| {
            if busy.get_untracked() {
                return;
            }
            let value = password_or_code.get_untracked().trim().to_string();
            if value.is_empty() {
                set_error.set(Some(translate(
                    i18n.locale.get_untracked(),
                    "account.error.auth_required",
                )));
                return;
            }
            set_busy.set(true);
            set_error.set(None);
            set_success.set(None);
            let api = api.clone();
            spawn_local(async move {
                match api.auth_mfa_regenerate_backup_codes(&value).await {
                    Ok(response) => {
                        set_success.set(Some(response.message));
                        set_backup_codes.set(Some(response.backup_codes));
                        set_password_or_code.set(String::new());
                        refresh.run(());
                    }
                    Err(err) => set_error.set(Some(api_error_message(&err))),
                }
                set_busy.set(false);
            });
        }
    });

    let on_logout = Callback::new({
        let api = api.clone();
        let navigate = navigate.clone();
        move |_| {
            if busy.get_untracked() {
                return;
            }
            set_busy.set(true);
            let api = api.clone();
            let navigate = navigate.clone();
            spawn_local(async move {
                let _ = api.auth_logout().await;
                session.mark_logged_out();
                let target = i18n.localize("/");
                navigate(
                    &target,
                    NavigateOptions {
                        replace: true,
                        ..Default::default()
                    },
                );
                set_busy.set(false);
            });
        }
    });

    let on_logout_all = Callback::new({
        let api = api.clone();
        move |_| {
            if busy.get_untracked() {
                return;
            }
            let password = session_password.get_untracked();
            if password.is_empty() {
                set_error.set(Some(translate(
                    i18n.locale.get_untracked(),
                    "account.error.password_required",
                )));
                return;
            }
            set_busy.set(true);
            set_error.set(None);
            let api = api.clone();
            spawn_local(async move {
                match api.auth_logout_all(&password).await {
                    Ok(_) => {
                        session.mark_logged_out();
                        go_login.run(());
                    }
                    Err(err) => set_error.set(Some(api_error_message(&err))),
                }
                set_busy.set(false);
            });
        }
    });

    let on_revoke_session = Callback::new({
        let api = api.clone();
        move |session_id: String| {
            if busy.get_untracked() {
                return;
            }
            let password = session_password.get_untracked();
            if password.is_empty() {
                set_error.set(Some(translate(
                    i18n.locale.get_untracked(),
                    "account.error.password_required",
                )));
                return;
            }
            set_busy.set(true);
            set_error.set(None);
            let api = api.clone();
            spawn_local(async move {
                match api.auth_logout_session(&session_id, &password).await {
                    Ok(response) => {
                        set_success.set(Some(response.message));
                        refresh.run(());
                    }
                    Err(err) => set_error.set(Some(api_error_message(&err))),
                }
                set_busy.set(false);
            });
        }
    });

    let on_save_settings = Callback::new({
        let api = api.clone();
        move |ev: ev::SubmitEvent| {
            ev.prevent_default();
            if busy.get_untracked() {
                return;
            }
            set_busy.set(true);
            set_error.set(None);
            set_success.set(None);
            let body = UpdateUserSettingsRequest {
                locale: Some(pref_locale.get_untracked()),
                theme: Some(pref_theme.get_untracked()),
                timezone: Some(pref_timezone.get_untracked()),
                week_starts_on: Some(pref_week_starts.get_untracked()),
                date_format: Some(pref_date_format.get_untracked()),
                time_format: Some(pref_time_format.get_untracked()),
                email_notifications: Some(pref_email_notifications.get_untracked()),
                default_product_slug: Some(pref_default_product.get_untracked()),
            };
            let api = api.clone();
            spawn_local(async move {
                match api.update_settings(&body).await {
                    Ok(updated) => {
                        set_pref_locale.set(updated.locale.clone());
                        set_pref_theme.set(updated.theme.clone());
                        set_pref_timezone.set(updated.timezone.clone());
                        set_pref_week_starts.set(updated.week_starts_on);
                        set_pref_date_format.set(updated.date_format.clone());
                        set_pref_time_format.set(updated.time_format.clone());
                        set_pref_email_notifications.set(updated.email_notifications);
                        set_pref_default_product
                            .set(updated.default_product_slug.clone().unwrap_or_default());
                        if let Some(mut profile) = user.get_untracked() {
                            profile.settings = updated;
                            set_user.set(Some(profile));
                        }
                        set_success.set(Some(translate(
                            i18n.locale.get_untracked(),
                            "account.settings.saved",
                        )));
                    }
                    Err(err) => set_error.set(Some(api_error_message(&err))),
                }
                set_busy.set(false);
            });
        }
    });

    let on_export = Callback::new({
        let api = api.clone();
        move |_| {
            if busy.get_untracked() {
                return;
            }
            set_busy.set(true);
            set_error.set(None);
            let api = api.clone();
            spawn_local(async move {
                match api.export_account().await {
                    Ok(export) => {
                        if let Ok(json) = serde_json::to_string_pretty(&export) {
                            let encoded = js_sys::encode_uri_component(&json);
                            let href = format!(
                                "data:application/json;charset=utf-8,{}",
                                String::from(encoded)
                            );
                            if let Some(window) = web_sys::window()
                                && let Some(doc) = window.document()
                                && let Ok(a) = doc.create_element("a")
                            {
                                let _ = a.set_attribute("href", &href);
                                let _ = a.set_attribute("download", "nexxupp-.json");
                                if let Ok(html_a) = a.dyn_into::<web_sys::HtmlElement>() {
                                    html_a.click();
                                }
                            }
                        }
                        set_success.set(Some(translate(
                            i18n.locale.get_untracked(),
                            "account.export.success",
                        )));
                    }
                    Err(err) => set_error.set(Some(api_error_message(&err))),
                }
                set_busy.set(false);
            });
        }
    });

    let on_delete_account = Callback::new({
        let api = api.clone();
        move |_| {
            if busy.get_untracked() {
                return;
            }
            let password = delete_password.get_untracked();
            if password.is_empty() {
                set_error.set(Some(translate(
                    i18n.locale.get_untracked(),
                    "account.error.password_required",
                )));
                return;
            }
            if !confirm_delete.get_untracked() {
                set_error.set(Some(translate(
                    i18n.locale.get_untracked(),
                    "account.delete.confirm_required",
                )));
                return;
            }
            set_busy.set(true);
            set_error.set(None);
            let api = api.clone();
            spawn_local(async move {
                match api.delete_account(&password).await {
                    Ok(_) => {
                        session.mark_logged_out();
                        go_login.run(());
                    }
                    Err(err) => set_error.set(Some(api_error_message(&err))),
                }
                set_busy.set(false);
            });
        }
    });

    view! {
            <section class="w-full overflow-x-hidden">
    <div class=format!("{ACCOUNT_SHELL} {ACCOUNT_HEADER_Y} animate-fade-up")>
                    <div class="w-full min-w-0 flex flex-col items-start">
                        <h1 class=ACCOUNT_HEADLINE>
                            {move || translate(i18n.locale.get(), "account.title")}
                        </h1>

                        <p class="mt-3 sm:mt-5 md:mt-6 text-xs sm:text-sm md:text-base font-light leading-[1.6] sm:leading-[1.65] text-sage max-w-2xl">
                            {move || translate(i18n.locale.get(), "account.subtitle")}
                        </p>

                        <p class="mt-2 sm:mt-3 text-xs sm:text-sm font-light leading-[1.6] sm:leading-[1.65] text-sage-light max-w-2xl">
                            {move || translate(i18n.locale.get(), "account.subtitle_detail")}
                        </p>

                        <A href=move || i18n.localize("/enable") attr:class="lg:inline-flex max-md:hidden items-center gap-2 mt-8 self-start text-sm font-medium text-sage-dark no-underline">
                            <span>{move || translate(i18n.locale.get(), "account.profile.manage_products")}</span>
                            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                                <path d="m9 18 6-6-6-6"/>
                            </svg>
                        </A>
                    </div>

                    <A href=move || i18n.localize("/enable") attr:class="lg:hidden flex items-center justify-between gap-3 w-full min-h-11 mt-5 py-2.5 px-3.5 rounded-[0.85rem] border border-line bg-canvas text-sm font-medium text-sage-dark no-underline">
                        <span>{move || translate(i18n.locale.get(), "account.profile.manage_products")}</span>
                        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                            <path d="m9 18 6-6-6-6"/>
                        </svg>
                    </A>
                </div>

                <div class=format!("{ACCOUNT_SHELL} {ACCOUNT_CONTENT_Y} animate-fade-up")>
                {move || if loading.get() {
                    view! {
                        <div class=ACCOUNT_PANEL>
                            <AccountLoadingSkeleton />
                        </div>
                    }.into_any()
                } else if load_error.get() && user.get().is_none() {
                    view! {
                        <div class=ACCOUNT_PANEL>
                            <div class="flex justify-center items-center min-h-[280px] py-8 px-4">
                                <div class="text-center w-full max-w-[26rem] animate-fade-up">
                                    <div class="w-13 h-13 rounded-2xl flex items-center justify-center text-sage bg-canvas border border-line mb-1.5 mx-auto mb-4" aria-hidden="true">
                                        <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75">
                                            <path d="M12 2v4m0 12v4M4.93 4.93l2.83 2.83m8.48 8.48 2.83 2.83M2 12h4m12 0h4M4.93 19.07l2.83-2.83m8.48-8.48 2.83-2.83"/>
                                        </svg>
                                    </div>
                                    <h2 class="text-2xl font-semibold tracking-tight text-hero mb-3">
                                        {translate(i18n.locale.get(), "account.title")}
                                    </h2>
                                    <p class="text-[15px] font-light leading-relaxed text-sage mb-6">
                                        {translate(i18n.locale.get(), "account.error.load")}
                                    </p>
                                    <button
                                        type="button"
                                        class="relative inline-flex items-center justify-center min-h-11 px-[1.1rem] py-[0.55rem] rounded-[0.8rem] text-sm font-semibold cursor-pointer transition-all select-none bg-brand text-canvas border border-brand hover:bg-hero w-full"
                                        on:click=move |_| reload.run(())
                                    >
                                        {translate(i18n.locale.get(), "account.action.retry")}
                                    </button>
                                </div>
                            </div>
                        </div>
                    }.into_any()
                } else if auth_required.get() {
                    view! {
                        <div class=ACCOUNT_PANEL>
                            <div class="flex justify-center items-center min-h-[280px] py-8 px-4">
                                <div class="text-center w-full max-w-[26rem]">
                                    <div class="w-[3.25rem] h-[3.25rem] rounded-2xl flex items-center justify-center text-sage bg-canvas border border-line" aria-hidden="true">
                                        <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75">
                                            <rect x="5" y="11" width="14" height="10" rx="2"/>
                                            <path d="M8 11V8a4 4 0 0 1 8 0v3"/>
                                        </svg>
                                    </div>
                                    <h2 class="text-2xl font-semibold tracking-tight text-hero mb-3">
                                        {translate(i18n.locale.get(), "account.title")}
                                    </h2>
                                    <p class="text-[15px] font-light leading-relaxed text-sage mb-6">
                                        {translate(i18n.locale.get(), "account.error_auth")}
                                    </p>
                                    <A
                                        href=move || i18n.localize("/auth")
                                        attr:class="relative inline-flex items-center justify-center min-h-11 px-[1.1rem] py-[0.55rem] rounded-[0.8rem] text-sm font-semibold cursor-pointer transition-all select-none bg-brand text-canvas border border-brand hover:bg-hero w-full"
                                    >
                                        {translate(i18n.locale.get(), "nav.login")}
                                    </A>
                                </div>
                            </div>
                        </div>
                    }.into_any()
                } else if let Some(profile) = user.get() {
                    let initial = email_initial(&profile.email);
                    let verified = profile.is_verified;
                    let avatar_url = profile.avatar_url.clone();
                    let display_username = profile.username.clone();

                    view! {
                        <div class=ACCOUNT_PANEL>
                        <div class="grid grid-cols-1 gap-7 lg:grid-cols-[19rem_minmax(0,1fr)] lg:gap-12 lg:items-start">
                            <aside class="flex flex-col gap-5 min-w-0 lg:sticky lg:top-[4.5rem]">
                                <div class="rounded-2xl bg-canvas border border-line p-5 flex flex-col gap-4">
                                    <div class="flex items-start gap-3.5 min-w-0">
                                        {if let Some(url) = avatar_url.clone() {
                                            view! {
                                                <div class="shrink-0 w-[3.25rem] h-[3.25rem] rounded-[0.9rem] flex items-center justify-center text-[1.1875rem] font-semibold tracking-tight text-hero bg-canvas-muted border border-line overflow-hidden">
                                                    <img src=url alt="Profile avatar" />
                                                </div>
                                            }.into_any()
                                        } else {
                                            view! {
                                                <div class="shrink-0 w-[3.25rem] h-[3.25rem] rounded-[0.9rem] flex items-center justify-center text-[1.1875rem] font-semibold tracking-tight text-hero bg-canvas-muted border border-line overflow-hidden">{initial.clone()}</div>
                                            }.into_any()
                                        }}
                                        <div class="min-w-0 flex-1">
                                            <p class="font-mono text-[0.625rem] font-medium tracking-wider uppercase text-sage-faint mb-[0.35rem]">
                                                {move || translate(i18n.locale.get(), "account.rail.member")}
                                            </p>
                                            {display_username.clone().map(|name| view! {
                                                <p class="text-[15px] font-semibold tracking-tight leading-snug text-hero">{"@"}{name}</p>
                                            })}
                                            <p class="text-[15px] font-semibold tracking-tight leading-snug text-hero">{profile.email.clone()}</p>
                                            <p class="mt-[0.35rem] font-mono text-[0.6875rem] font-medium tracking-[0.03em] text-sage-light">
                                                {move || if verified {
                                                    translate(i18n.locale.get(), "account.profile.verified")
                                                } else {
                                                    translate(i18n.locale.get(), "account.mobile.unverified_short")
                                                }}
                                            </p>
                                        </div>
                                    </div>

                                    <p class="text-[13px] font-light leading-relaxed text-sage">
                                        {move || translate(i18n.locale.get(), "account.profile.card_lead")}
                                    </p>

                                    <dl class="flex flex-col m-0 p-0 border-t border-b border-line">
                                        <div class="flex justify-between gap-4 py-[0.8rem] px-0 border-b border-line [animation-delay:120ms]">
                                            <dt class="font-mono text-[0.6875rem] font-medium tracking-[0.05em] uppercase text-sage-faint">
                                                {move || translate(i18n.locale.get(), "account.mobile.stat_devices")}
                                            </dt>
                                            <dd class="text-[13px] font-medium tracking-tight text-sage-dark text-right">
                                                {move || sessions.get().len().to_string()}
                                            </dd>
                                        </div>
                                        <div class="flex justify-between gap-4 py-[0.8rem] px-0 border-b border-line [animation-delay:190ms]">
                                            <dt class="font-mono text-[0.6875rem] font-medium tracking-[0.05em] uppercase text-sage-faint">
                                                {move || translate(i18n.locale.get(), "account.profile.mfa_label")}
                                            </dt>
                                            <dd class="text-[13px] font-medium tracking-tight text-sage-dark text-right">
                                                {move || if mfa_enabled.get() {
                                                    translate(i18n.locale.get(), "account.mfa.status_on")
                                                } else {
                                                    translate(i18n.locale.get(), "account.mfa.status_off")
                                                }}
                                            </dd>
                                        </div>
                                        <div class="flex justify-between gap-4 py-[0.8rem] px-0 border-b border-line [animation-delay:260ms]">
                                            <dt class="font-mono text-[0.6875rem] font-medium tracking-[0.05em] uppercase text-sage-faint">
                                                {move || translate(i18n.locale.get(), "account.shield.label")}
                                            </dt>
                                            <dd class="text-[13px] font-medium tracking-tight text-sage-dark text-right">
                                                {move || {
                                                    let (key, _) = protection_level(verified, mfa_enabled.get());
                                                    translate(i18n.locale.get(), key)
                                                }}
                                            </dd>
                                        </div>
                                    </dl>

                                    <div class="flex gap-2">
                                        <button
                                            type="button"
                                            class="flex-1 min-h-10 py-2 px-3.5 rounded-xl text-[13px] font-medium text-sage-dark bg-transparent border border-line cursor-pointer transition-all"
                                            disabled=move || busy.get()
                                            on:click=move |_| on_logout.run(())
                                        >
                                            {move || translate(i18n.locale.get(), "account.logout")}
                                        </button>
                                    </div>
                                </div>

                                <AccountTabsNav active=active_tab on_select=on_tab_select />
                            </aside>

                            <div class="min-w-0 flex flex-col gap-5">
                                <AccountBanner message=Signal::derive(move || error.get()) kind="error" />
                                <AccountBanner message=Signal::derive(move || success.get()) kind="success" />

                                {(!verified).then(|| view! {
                                    <div class="flex items-start gap-3 py-3.5 px-0 text-[13px] leading-relaxed text-sage border-t border-b border-line" role="status">
                                        <div class="hidden" aria-hidden="true">
                                            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                                <circle cx="12" cy="12" r="10"/>
                                                <path d="M12 8v4m0 4h.01"/>
                                            </svg>
                                        </div>
                                        <div class="min-w-0 flex-1">
                                            <p class="font-semibold tracking-tight text-hero mb-[0.2rem]">
                                                {translate(i18n.locale.get(), "account.profile.unverified")}
                                            </p>
                                        </div>
                                    </div>
                                })}

                                {move || match active_tab.get() {
                                    AccountTab::Profile => view! {
                                        <div class=move || format!(
                                            "rounded-2xl border border-line bg-canvas p-5 sm:p-6 md:p-8 {}",
                                            if busy.get() { "opacity-55 pointer-events-none transition-all" } else { "" }
                                        )>
                                            <div class="flex items-center justify-between gap-3 flex-wrap">
                                                <h2 class="text-xl font-semibold tracking-tight text-hero">
                                                    {translate(i18n.locale.get(), "account.profile.title")}
                                                </h2>
                                            </div>
                                            <p class="text-sm text-sage leading-relaxed mt-2 mb-6">
                                                {translate(i18n.locale.get(), "account.profile.subtitle")}
                                            </p>

                                            <div class="grid gap-4 sm:grid-cols-2 mb-8">
                                                <div class="flex flex-col gap-1.5 min-w-0">
                                                    <label for="profile-username" class="text-xs font-semibold tracking-wide text-sage uppercase">
                                                        {translate(i18n.locale.get(), "account.profile.username_label")}
                                                    </label>
                                                    <input
                                                        id="profile-username"
                                                        type="text"
                                                        autocomplete="username"
                                                        class="w-full min-h-[2.9rem] py-2.5 px-3.5 rounded-[0.85rem] border border-line bg-canvas text-hero text-base outline-none focus:border-brand/40 focus:ring-2 focus:ring-brand/10 transition-all"
                                                        prop:value=move || username_edit.get()
                                                        on:input=move |ev| set_username_edit.set(event_target_value(&ev))
                                                    />
                                                    <p class="text-xs text-sage leading-relaxed mt-2">
                                                        {translate(i18n.locale.get(), "account.profile.username_hint")}
                                                    </p>
                                                </div>
                                                <div class="flex flex-col gap-1.5 min-w-0">
                                                    <label class="text-xs font-semibold tracking-wide text-sage uppercase">
                                                        {translate(i18n.locale.get(), "account.profile.avatar_label")}
                                                    </label>
                                                    <input
                                                        type="file"
                                                        accept="image/*"
                                                        class="w-full min-h-[2.9rem] py-2.5 px-3.5 rounded-[0.85rem] border border-line bg-canvas text-hero text-base outline-none focus:border-brand/40 focus:ring-2 focus:ring-brand/10 transition-all"
                                                        on:change=move |ev| on_avatar_file.run(ev)
                                                    />
                                                    {profile.avatar_url.is_some().then(|| view! {
                                                        <button
                                                            type="button"
                                                            class="relative inline-flex items-center justify-center min-h-11 px-[1.1rem] py-[0.55rem] rounded-[0.8rem] text-sm font-semibold cursor-pointer transition-all select-none bg-transparent text-sage-dark border border-line hover:bg-canvas-muted mt-2"
                                                            disabled=move || busy.get()
                                                            on:click=move |_| on_remove_avatar.run(())
                                                        >
                                                            {translate(i18n.locale.get(), "account.profile.avatar_remove")}
                                                        </button>
                                                    })}
                                                </div>
                                            </div>
                                            <div class="flex flex-wrap items-center gap-3 mt-5 mb-8">
                                                <AnimatedButton
                                                    loading=Signal::derive(move || busy.get())
                                                    disabled=Signal::derive(|| false)
                                                    btn_class="bg-brand text-canvas border border-brand hover:bg-hero"
                                                    idle_text=Signal::derive(move || translate(i18n.locale.get(), "account.profile.username_save"))
                                                    busy_text=Signal::derive(move || translate(i18n.locale.get(), "account.action.updating"))
                                                    on_click=Callback::new(move |_: ()| on_save_username.run(()))
                                                />
                                            </div>

                                            <div class="flex flex-col gap-1.5 min-w-0 max-w-md mb-8">
                                                <label for="user-search" class="text-xs font-semibold tracking-wide text-sage uppercase">
                                                    {translate(i18n.locale.get(), "account.profile.search_users")}
                                                </label>
                                                <div class="flex gap-2">
                                                    <input
                                                        id="user-search"
                                                        type="search"
                                                        class="w-full min-h-[2.9rem] py-2.5 px-3.5 rounded-[0.85rem] border border-line bg-canvas text-hero text-base outline-none focus:border-brand/40 focus:ring-2 focus:ring-brand/10 transition-all flex-1"
                                                        prop:value=move || search_query.get()
                                                        on:input=move |ev| set_search_query.set(event_target_value(&ev))
                                                        placeholder=translate(i18n.locale.get(), "account.profile.search_placeholder")
                                                    />
                                                    <button
                                                        type="button"
                                                        class="relative inline-flex items-center justify-center min-h-11 px-[1.1rem] py-[0.55rem] rounded-[0.8rem] text-sm font-semibold cursor-pointer transition-all select-none bg-transparent text-sage-dark border border-line hover:bg-canvas-muted"
                                                        on:click=move |_| on_search_users.run(())
                                                    >
                                                        {translate(i18n.locale.get(), "account.profile.search_users")}
                                                    </button>
                                                </div>
                                                {move || {
                                                    let results = search_results.get();
                                                    if results.is_empty() {
                                                        return view! { <span></span> }.into_any();
                                                    }
                                                    view! {
                                                        <ul class="mt-3 space-y-2">
                                                            {results.into_iter().map(|u| view! {
                                                                <li class="text-sm text-sage flex items-center gap-2">
                                                                    {u.avatar_url.clone().map(|url| view! {
                                                                        <img src=url class="w-6 h-6 rounded-full object-cover" alt="" />
                                                                    })}
                                                                    <span>{"@"}{u.username}</span>
                                                                </li>
                                                            }).collect_view()}
                                                        </ul>
                                                    }.into_any()
                                                }}
                                            </div>

                                            <hr class="h-px w-full bg-line border-0 m-0 mb-8" />

                                            <div class="flex items-center justify-between gap-3 flex-wrap">
                                                <h2 class="text-xl font-semibold tracking-tight text-hero">
                                                    {translate(i18n.locale.get(), "account.password.title")}
                                                </h2>
                                            </div>
                                            <p class="text-sm text-sage leading-relaxed mt-2 mb-6">
                                                {translate(i18n.locale.get(), "account.password.lead")}
                                            </p>
                                            <form on:submit=move |ev| on_change_password.run(ev)>
                                                <div class="grid gap-4 sm:grid-cols-2">
                                                    <div class="flex flex-col gap-1.5 min-w-0">
                                                        <label for="current-password" class="text-xs font-semibold tracking-wide text-sage uppercase">
                                                            {translate(i18n.locale.get(), "account.password.current")}
                                                        </label>
                                                        <input
                                                            id="current-password"
                                                            type="password"
                                                            autocomplete="current-password"
                                                            required
                                                            class="w-full min-h-[2.9rem] py-2.5 px-3.5 rounded-[0.85rem] border border-line bg-canvas text-hero text-base outline-none focus:border-brand/40 focus:ring-2 focus:ring-brand/10 transition-all"
                                                            prop:value=move || current_password.get()
                                                            on:input=move |ev| set_current_password.set(event_target_value(&ev))
                                                        />
                                                    </div>
                                                    <div class="flex flex-col gap-1.5 min-w-0">
                                                        <label for="new-password" class="text-xs font-semibold tracking-wide text-sage uppercase">
                                                            {translate(i18n.locale.get(), "account.password.new")}
                                                        </label>
                                                        <input
                                                            id="new-password"
                                                            type="password"
                                                            autocomplete="new-password"
                                                            required
                                                            class="w-full min-h-[2.9rem] py-2.5 px-3.5 rounded-[0.85rem] border border-line bg-canvas text-hero text-base outline-none focus:border-brand/40 focus:ring-2 focus:ring-brand/10 transition-all"
                                                            prop:value=move || new_password.get()
                                                            on:input=move |ev| set_new_password.set(event_target_value(&ev))
                                                        />
                                                    </div>
                                                </div>
                                                <p class="text-xs text-sage leading-relaxed mt-3">
                                                    {translate(i18n.locale.get(), "auth.register.password_hint")}
                                                </p>
                                                <div class="flex flex-wrap items-center gap-3 mt-5">
                                                    <AnimatedButton
                                                        submit=true
                                                        loading=Signal::derive(move || busy.get())
                                                        disabled=Signal::derive(|| false)
                                                        btn_class="bg-brand text-canvas border border-brand hover:bg-hero"
                                                        idle_text=Signal::derive(move || translate(i18n.locale.get(), "account.password.submit"))
                                                        busy_text=Signal::derive(move || translate(i18n.locale.get(), "account.action.updating"))
                                                    />
                                                </div>
                                            </form>

                                            <div class="mt-8 p-5 rounded-2xl border border-line/70 bg-[color-mix(in_srgb,#b4534a5%,var(--color-canvas))]">
                                                <p class="text-[15px] font-semibold text-red-800">
                                                    {translate(i18n.locale.get(), "account.danger.title")}
                                                </p>
                                                <p class="text-sm text-sage-dark leading-normal">
                                                    {translate(i18n.locale.get(), "account.danger.lead")}
                                                </p>
                                                <div class="flex flex-wrap items-center gap-3 mt-5 !mt-0">
                                                    <AnimatedButton
                                                        loading=Signal::derive(move || busy.get())
                                                        disabled=Signal::derive(|| false)
                                                        btn_class="bg-transparent text-sage-dark border border-line hover:bg-canvas-muted"
                                                        idle_text=Signal::derive(move || translate(i18n.locale.get(), "account.export.button"))
                                                        busy_text=Signal::derive(move || translate(i18n.locale.get(), "account.action.updating"))
                                                        on_click=Callback::new(move |_: ()| on_export.run(()))
                                                    />
                                                </div>
                                                <div class="flex flex-col gap-1.5 min-w-0 max-w-sm mt-4">
                                                    <label for="delete-password" class="text-xs font-semibold tracking-wide text-sage uppercase">
                                                        {translate(i18n.locale.get(), "account.delete.password")}
                                                    </label>
                                                    <input
                                                        id="delete-password"
                                                        type="password"
                                                        autocomplete="current-password"
                                                        class="w-full min-h-[2.9rem] py-2.5 px-3.5 rounded-[0.85rem] border border-line bg-canvas text-hero text-base outline-none focus:border-brand/40 focus:ring-2 focus:ring-brand/10 transition-all"
                                                        prop:value=move || delete_password.get()
                                                        on:input=move |ev| set_delete_password.set(event_target_value(&ev))
                                                    />
                                                </div>
                                                <label class="flex items-center justify-between gap-4 py-[0.95rem] px-4 rounded-[0.9rem] border border-line bg-canvas mt-3 bg-transparent">
                                                    <div class="min-w-0">
                                                        <p class="text-[15px] font-medium text-hero">
                                                            {translate(i18n.locale.get(), "account.delete.confirm_label")}
                                                        </p>
                                                        <p class="text-[13px] text-sage m-0 leading-normal">
                                                            {translate(i18n.locale.get(), "account.delete.confirm_hint")}
                                                        </p>
                                                    </div>
                                                    <div class="relative w-11 h-[1.55rem] shrink-0">
                                                        <input
                                                            type="checkbox"
                                                            prop:checked=move || confirm_delete.get()
                                                            on:change=move |ev| {
                                                                let t = event_target_checked(&ev);
                                                                set_confirm_delete.set(t);
                                                            }
                                                        />
                                                        <span class="absolute inset-0 rounded-full bg-canvas-overlay border border-line transition-all cursor-pointer"></span>
                                                    </div>
                                                </label>
                                                <div class="flex flex-wrap items-center gap-3 mt-5">
                                                    <AnimatedButton
                                                        loading=Signal::derive(move || busy.get())
                                                        disabled=Signal::derive(move || !confirm_delete.get())
                                                        btn_class="bg-transparent text-red-800 border border-red-700/40 hover:bg-red-700/5"
                                                        idle_text=Signal::derive(move || translate(i18n.locale.get(), "account.delete.button"))
                                                        busy_text=Signal::derive(move || translate(i18n.locale.get(), "account.action.signing_out"))
                                                        on_click=Callback::new(move |_: ()| on_delete_account.run(()))
                                                    />
                                                </div>
                                            </div>
                                        </div>
                                    }.into_any(),

                                    AccountTab::Preferences => view! {
                                        <div class=move || format!(
                                            "rounded-2xl border border-line bg-canvas p-5 sm:p-6 md:p-8 {}",
                                            if busy.get() { "opacity-55 pointer-events-none transition-all" } else { "" }
                                        )>
                                            <div class="flex items-center justify-between gap-3 flex-wrap">
                                                <h2 class="text-xl font-semibold tracking-tight text-hero">
                                                    {translate(i18n.locale.get(), "account.settings.title")}
                                                </h2>
                                            </div>
                                            <p class="text-sm text-sage leading-relaxed mt-2 mb-6">
                                                {translate(i18n.locale.get(), "account.settings.subtitle")}
                                            </p>

                                            <form on:submit=move |ev| on_save_settings.run(ev)>
                                                <div class="grid-cols-2 grid grid-cols-1 gap-4 mb-4">
                                                    <div class="flex flex-col gap-1.5 min-w-0">
                                                        <label for="pref-locale" class="text-xs font-semibold tracking-wide text-sage uppercase">
                                                            {translate(i18n.locale.get(), "account.settings.locale")}
                                                        </label>
                                                        <select
                                                            id="pref-locale"
                                                            class="w-full min-h-11 py-2.5 px-3.5 rounded-xl border border-line bg-canvas text-hero text-sm appearance-none outline-none focus:border-brand/40 focus:ring-2 focus:ring-brand/10"
                                                            prop:value=move || pref_locale.get()
                                                            on:change=move |ev| set_pref_locale.set(event_target_value(&ev))
                                                        >
                                                            <option value="en">"English"</option>
                                                            <option value="es">"Español"</option>
                                                            <option value="fr">"Français"</option>
                                                            <option value="de">"Deutsch"</option>
                                                            <option value="pt-BR">"Português (BR)"</option>
                                                            <option value="hi">"हिन्दी"</option>
                                                            <option value="ja">"日本語"</option>
                                                            <option value="ar">"العربية"</option>
                                                            <option value="zh-CN">"简体中文"</option>
                                                            <option value="ko">"한국어"</option>
                                                        </select>
                                                    </div>
                                                    <div class="flex flex-col gap-1.5 min-w-0">
                                                        <label for="pref-theme" class="text-xs font-semibold tracking-wide text-sage uppercase">
                                                            {translate(i18n.locale.get(), "account.settings.theme")}
                                                        </label>
                                                        <select
                                                            id="pref-theme"
                                                            class="w-full min-h-11 py-2.5 px-3.5 rounded-xl border border-line bg-canvas text-hero text-sm appearance-none outline-none focus:border-brand/40 focus:ring-2 focus:ring-brand/10"
                                                            prop:value=move || pref_theme.get()
                                                            on:change=move |ev| set_pref_theme.set(event_target_value(&ev))
                                                        >
                                                            <option value="system">{translate(i18n.locale.get(), "account.settings.theme_system")}</option>
                                                            <option value="light">{translate(i18n.locale.get(), "account.settings.theme_light")}</option>
                                                            <option value="dark">{translate(i18n.locale.get(), "account.settings.theme_dark")}</option>
                                                        </select>
                                                    </div>
                                                    <div class="flex flex-col gap-1.5 min-w-0">
                                                        <label for="pref-timezone" class="text-xs font-semibold tracking-wide text-sage uppercase">
                                                            {translate(i18n.locale.get(), "account.settings.timezone")}
                                                        </label>
                                                        <select
                                                            id="pref-timezone"
                                                            class="w-full min-h-11 py-2.5 px-3.5 rounded-xl border border-line bg-canvas text-hero text-sm appearance-none outline-none focus:border-brand/40 focus:ring-2 focus:ring-brand/10"
                                                            prop:value=move || pref_timezone.get()
                                                            on:change=move |ev| set_pref_timezone.set(event_target_value(&ev))
                                                        >
                                                            {COMMON_TIMEZONES.iter().map(|tz| {
                                                                let label = (*tz).to_string();
                                                                let value = label.clone();
                                                                let selected = pref_timezone.get() == value;
                                                                view! {
                                                                    <option value=value selected=selected>
                                                                        {label}
                                                                    </option>
                                                                }
                                                            }).collect_view()}
                                                        </select>
                                                    </div>
                                                    <div class="flex flex-col gap-1.5 min-w-0">
                                                        <label for="pref-week" class="text-xs font-semibold tracking-wide text-sage uppercase">
                                                            {translate(i18n.locale.get(), "account.settings.week_starts")}
                                                        </label>
                                                        <select
                                                            id="pref-week"
                                                            class="w-full min-h-11 py-2.5 px-3.5 rounded-xl border border-line bg-canvas text-hero text-sm appearance-none outline-none focus:border-brand/40 focus:ring-2 focus:ring-brand/10"
                                                            prop:value=move || pref_week_starts.get().to_string()
                                                            on:change=move |ev| {
                                                                let v = event_target_value(&ev);
                                                                set_pref_week_starts.set(v.parse().unwrap_or(1));
                                                            }
                                                        >
                                                            <option value="1">{translate(i18n.locale.get(), "account.settings.week_monday")}</option>
                                                            <option value="0">{translate(i18n.locale.get(), "account.settings.week_sunday")}</option>
                                                        </select>
                                                    </div>
                                                    <div class="flex flex-col gap-1.5 min-w-0">
                                                        <label for="pref-date" class="text-xs font-semibold tracking-wide text-sage uppercase">
                                                            {translate(i18n.locale.get(), "account.settings.date_format")}
                                                        </label>
                                                        <select
                                                            id="pref-date"
                                                            class="w-full min-h-11 py-2.5 px-3.5 rounded-xl border border-line bg-canvas text-hero text-sm appearance-none outline-none focus:border-brand/40 focus:ring-2 focus:ring-brand/10"
                                                            prop:value=move || pref_date_format.get()
                                                            on:change=move |ev| set_pref_date_format.set(event_target_value(&ev))
                                                        >
                                                            <option value="YYYY-MM-DD">"YYYY-MM-DD"</option>
                                                            <option value="DD/MM/YYYY">"DD/MM/YYYY"</option>
                                                            <option value="MM/DD/YYYY">"MM/DD/YYYY"</option>
                                                        </select>
                                                    </div>
                                                    <div class="flex flex-col gap-1.5 min-w-0">
                                                        <label for="pref-time" class="text-xs font-semibold tracking-wide text-sage uppercase">
                                                            {translate(i18n.locale.get(), "account.settings.time_format")}
                                                        </label>
                                                        <select
                                                            id="pref-time"
                                                            class="w-full min-h-11 py-2.5 px-3.5 rounded-xl border border-line bg-canvas text-hero text-sm appearance-none outline-none focus:border-brand/40 focus:ring-2 focus:ring-brand/10"
                                                            prop:value=move || pref_time_format.get()
                                                            on:change=move |ev| set_pref_time_format.set(event_target_value(&ev))
                                                        >
                                                            <option value="24h">"24h"</option>
                                                            <option value="12h">"12h"</option>
                                                        </select>
                                                    </div>
                                                    <div class="flex flex-col gap-1.5 min-w-0">
                                                        <label for="pref-product" class="text-xs font-semibold tracking-wide text-sage uppercase">
                                                            {translate(i18n.locale.get(), "account.settings.default_product")}
                                                        </label>
                                                        <select
                                                            id="pref-product"
                                                            class="w-full min-h-11 py-2.5 px-3.5 rounded-xl border border-line bg-canvas text-hero text-sm appearance-none outline-none focus:border-brand/40 focus:ring-2 focus:ring-brand/10"
                                                            prop:value=move || pref_default_product.get()
                                                            on:change=move |ev| set_pref_default_product.set(event_target_value(&ev))
                                                        >
                                                            <option value="">
                                                                {translate(i18n.locale.get(), "account.settings.default_product_none")}
                                                            </option>
                                                            {enabled_products.get().into_iter().map(|p| {
                                                                let slug = p.slug.clone();
                                                                let name = p.name.clone();
                                                                let selected = pref_default_product.get() == slug;
                                                                view! {
                                                                    <option value=slug.clone() selected=selected>
                                                                        {name}
                                                                    </option>
                                                                }
                                                            }).collect_view()}
                                                        </select>
                                                        <p class="text-xs text-sage leading-relaxed mt-2">
                                                            {translate(i18n.locale.get(), "account.settings.default_product_hint")}
                                                        </p>
                                                    </div>
                                                </div>

                                                <label class="flex items-center justify-between gap-4 py-[0.95rem] px-4 rounded-[0.9rem] border border-line bg-canvas mb-6">
                                                    <div class="min-w-0">
                                                        <p class="text-[15px] font-medium text-hero">
                                                            {translate(i18n.locale.get(), "account.settings.email_notifications")}
                                                        </p>
                                                        <p class="text-[13px] text-sage m-0 leading-normal">
                                                            {translate(i18n.locale.get(), "account.settings.email_notifications_hint")}
                                                        </p>
                                                    </div>
                                                    <div class="relative w-11 h-[1.55rem] shrink-0">
                                                        <input
                                                            type="checkbox"
                                                            prop:checked=move || pref_email_notifications.get()
                                                            on:change=move |ev| {
                                                                set_pref_email_notifications.set(event_target_checked(&ev));
                                                            }
                                                        />
                                                        <span class="absolute inset-0 rounded-full bg-canvas-overlay border border-line transition-all cursor-pointer"></span>
                                                    </div>
                                                </label>

                                                <div class="flex flex-wrap items-center gap-3 mt-5">
                                                    <AnimatedButton
                                                        submit=true
                                                        loading=Signal::derive(move || busy.get())
                                                        disabled=Signal::derive(|| false)
                                                        btn_class="bg-brand text-canvas border border-brand hover:bg-hero"
                                                        idle_text=Signal::derive(move || translate(i18n.locale.get(), "account.settings.save"))
                                                        busy_text=Signal::derive(move || translate(i18n.locale.get(), "account.action.updating"))
                                                    />
                                                </div>
                                            </form>
                                        </div>
                                    }.into_any(),

                                    AccountTab::Security => view! {
                                        <div class=move || format!(
                                            "rounded-2xl border border-line bg-canvas p-5 sm:p-6 md:p-8 {}",
                                            if busy.get() { "opacity-55 pointer-events-none transition-all" } else { "" }
                                        )>
                                            <div class="flex items-center justify-between gap-3 flex-wrap">
                                                <h2 class="text-xl font-semibold tracking-tight text-hero">
                                                    {translate(i18n.locale.get(), "account.mfa.title")}
                                                </h2>
                                                <span class=move || format!(
                                                    "inline-flex items-center gap-[0.4rem] py-[0.35rem] px-2.5 rounded-full font-mono text-[0.6875rem] font-semibold tracking-[0.06em] uppercase text-sage-faint bg-canvas border border-line {}",
                                                    if mfa_enabled.get() { "text-sage-dark" } else { "" }
                                                )>
                                                    <span class="w-[6px] h-[6px] rounded-full bg-current"></span>
                                                    {move || if mfa_enabled.get() {
                                                        translate(i18n.locale.get(), "account.mfa.status_on")
                                                    } else {
                                                        translate(i18n.locale.get(), "account.mfa.status_off")
                                                    }}
                                                </span>
                                            </div>
                                            <p class="text-sm text-sage leading-relaxed mt-2 mb-6">
                                                {move || if mfa_enabled.get() {
                                                    translate(i18n.locale.get(), "account.mfa.enabled")
                                                } else {
                                                    translate(i18n.locale.get(), "account.mfa.disabled")
                                                }}
                                            </p>

                                            {mfa_enabled.get().then(|| view! {
                                                <p class="text-xs text-sage leading-relaxed mb-4">
                                                    {translate(i18n.locale.get(), "account.mfa.backup_remaining")
                                                        .replace("{count}", &backup_remaining.get().to_string())}
                                                </p>
                                            })}

                                            {move || if let Some(codes) = backup_codes.get() {
                                                view! {
                                                    <div class="mt-4 py-[1.15rem] px-5 rounded-2xl border border-line/70 bg-[color-mix(in_srgb,var(--color-brand)4%,var(--color-canvas))]">
                                                        <p class="text-[15px] font-semibold tracking-tight text-hero mb-[0.35rem]">
                                                            {translate(i18n.locale.get(), "account.mfa.backup_codes_title")}
                                                        </p>
                                                        <p class="text-xs text-sage leading-relaxed">
                                                            {translate(i18n.locale.get(), "account.mfa.backup_codes_hint")}
                                                        </p>
                                                        <div class="grid-cols-[repeat(3,_minmax(0,_1fr))] grid grid-cols-[repeat(2,_minmax(0,_1fr))] gap-2 mt-3">
                                                            {codes.into_iter().map(|code| view! {
                                                                <span class="font-mono text-xs text-center py-2 px-[0.4rem] rounded-[0.55rem] text-sage-dark bg-canvas">{code}</span>
                                                            }).collect_view()}
                                                        </div>
                                                    </div>
                                                }.into_any()
                                            } else if let Some(setup) = mfa_setup.get() {
                                                let qr_png = mfa_qr_png_data_url(setup.qr_code.as_deref());
                                                let qr_svg = mfa_qr_svg(&setup.otpauth_url);
                                                view! {
                                                    <div class="mt-5 rounded-[1.25rem] border border-line bg-canvas overflow-hidden">
                                                        <div class="sm:py-[1.85rem] sm:px-7 py-6 px-5">
                                                            <div class="md:grid-cols-[auto_minmax(0,_1fr)] md:gap-[2.25rem] grid gap-7">
                                                                <div>
                                                                    <p class="font-mono text-[0.6875rem] font-semibold tracking-wider uppercase text-sage-light mb-3.5">
                                                                        {translate(i18n.locale.get(), "account.mfa.step_scan")}
                                                                    </p>
                                                                    <p class="text-xs text-sage leading-relaxed mb-3">
                                                                        {translate(i18n.locale.get(), "account.mfa.scan_apps")}
                                                                    </p>
                                                                    <div class="flex justify-center">
                                                                        <div class="w-[11rem] h-[11rem] rounded-[1.1rem] bg-white p-3.5 border border-line/70 shadow-sm">
                                                                            {if let Some(src) = qr_png {
                                                                                view! {
                                                                                    <img src=src alt="MFA QR code" />
                                                                                }.into_any()
                                                                            } else if let Some(svg) = qr_svg {
                                                                                view! {
                                                                                    <div inner_html=svg></div>
                                                                                }.into_any()
                                                                            } else {
                                                                                view! {
                                                                                    <p class="text-xs text-sage leading-relaxed text-center py-8">
                                                                                        {translate(i18n.locale.get(), "account.mfa.qr_error")}
                                                                                    </p>
                                                                                }.into_any()
                                                                            }}
                                                                        </div>
                                                                    </div>
                                                                </div>

                                                                <div>
                                                                    <p class="font-mono text-[0.6875rem] font-semibold tracking-wider uppercase text-sage-light mb-3.5">
                                                                        {translate(i18n.locale.get(), "account.mfa.step_verify")}
                                                                    </p>
                                                                    <p class="text-xs text-sage leading-relaxed mb-4">
                                                                        {translate(i18n.locale.get(), "account.mfa.setup_hint")}
                                                                    </p>
                                                                    <form on:submit=move |ev| on_mfa_enable.run(ev)>
                                                                        <div class="flex flex-col gap-1.5 min-w-0 max-w-xs">
                                                                            <label for="mfa-font-mono text-sm bg-canvas-muted border border-line rounded-lg px-2 py-1" class="text-xs font-semibold tracking-wide text-sage uppercase">
                                                                                {translate(i18n.locale.get(), "auth.mfa.code")}
                                                                            </label>
                                                                            <input
                                                                                id="mfa-font-mono text-sm bg-canvas-muted border border-line rounded-lg px-2 py-1"
                                                                                type="text"
                                                                                inputmode="numeric"
                                                                                autocomplete="off"
                                                                                maxlength="8"
                                                                                required
                                                                                class="w-full min-h-[2.9rem] py-2.5 px-3.5 rounded-[0.85rem] border border-line bg-canvas text-hero text-base outline-none focus:border-brand/40 focus:ring-2 focus:ring-brand/10 transition-all"
                                                                                prop:value=move || mfa_code.get()
                                                                                on:input=move |ev| set_mfa_code.set(event_target_value(&ev))
                                                                                placeholder=translate(i18n.locale.get(), "account.mfa.code_placeholder")
                                                                            />
                                                                        </div>
                                                                        <div class="flex flex-wrap items-center gap-3 mt-5">
                                                                            <AnimatedButton
                                                                                submit=true
                                                                                loading=Signal::derive(move || busy.get())
                                                                                disabled=Signal::derive(|| false)
                                                                                btn_class="bg-brand text-canvas border border-brand hover:bg-hero"
                                                                                idle_text=Signal::derive(move || translate(i18n.locale.get(), "account.mfa.confirm_enable"))
                                                                                busy_text=Signal::derive(move || translate(i18n.locale.get(), "account.action.enabling"))
                                                                            />
                                                                        </div>
                                                                    </form>
                                                                </div>
                                                            </div>
                                                        </div>
                                                        <details class="border-t">
                                                            <summary>
                                                                <span>{translate(i18n.locale.get(), "account.mfa.manual_entry")}</span>
                                                                <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                                                    <path d="m9 18 6-6-6-6"/>
                                                                </svg>
                                                            </summary>
                                                            <div class="space-y-2">
                                                                <p class="text-xs font-semibold tracking-wide text-sage uppercase">
                                                                    {translate(i18n.locale.get(), "account.mfa.setup_key_label")}
                                                                </p>
                                                                <p class="font-mono text-xs leading-relaxed text-hero py-3 px-3.5 rounded-xl bg-canvas-muted border border-line">{setup.secret.clone()}</p>
                                                                <a
                                                                    href=setup.otpauth_url.clone()
                                                                    class="text-sm font-medium text-brand hover:underline break-all"
                                                                >
                                                                    {translate(i18n.locale.get(), "account.mfa.open_authenticator")}
                                                                </a>
                                                            </div>
                                                        </details>
                                                    </div>
                                                }.into_any()
                                            } else if !mfa_enabled.get() {
                                                view! {
                                                    <div class="flex flex-wrap items-center gap-3 mt-5">
                                                        <AnimatedButton
                                                            loading=Signal::derive(move || busy.get())
                                                            disabled=Signal::derive(|| false)
                                                            btn_class="bg-brand text-canvas border border-brand hover:bg-hero"
                                                            idle_text=Signal::derive(move || translate(i18n.locale.get(), "account.mfa.start_setup"))
                                                            busy_text=Signal::derive(move || translate(i18n.locale.get(), "account.action.setting_up"))
                                                            on_click=Callback::new(move |_: ()| on_mfa_setup.run(()))
                                                        />
                                                    </div>
                                                }.into_any()
                                            } else {
                                                view! { <span class="hidden" aria-hidden="true"></span> }.into_any()
                                            }}

                                            {mfa_enabled.get().then(|| view! {
                                                <div class="mt-6 pt-6 border-t flex flex-col gap-4">
                                                    <div class="flex flex-col gap-1.5 min-w-0 max-w-sm">
                                                        <label for="mfa-action-code" class="text-xs font-semibold tracking-wide text-sage uppercase">
                                                            {translate(i18n.locale.get(), "account.mfa.password_or_code")}
                                                        </label>
                                                        <input
                                                            id="mfa-action-code"
                                                            type="password"
                                                            autocomplete="current-password"
                                                            class="w-full min-h-[2.9rem] py-2.5 px-3.5 rounded-[0.85rem] border border-line bg-canvas text-hero text-base outline-none focus:border-brand/40 focus:ring-2 focus:ring-brand/10 transition-all"
                                                            prop:value=move || password_or_code.get()
                                                            on:input=move |ev| set_password_or_code.set(event_target_value(&ev))
                                                        />
                                                    </div>
                                                    <div class="flex flex-wrap items-center gap-3 mt-5 !mt-0">
                                                        <AnimatedButton
                                                            loading=Signal::derive(move || busy.get())
                                                            disabled=Signal::derive(|| false)
                                                            btn_class="bg-transparent text-sage-dark border border-line hover:bg-canvas-muted"
                                                            idle_text=Signal::derive(move || translate(i18n.locale.get(), "account.mfa.regenerate_backup"))
                                                            busy_text=Signal::derive(move || translate(i18n.locale.get(), "account.action.regenerating"))
                                                            on_click=Callback::new(move |_: ()| on_regenerate_backup.run(()))
                                                        />
                                                        <AnimatedButton
                                                            loading=Signal::derive(move || busy.get())
                                                            disabled=Signal::derive(|| false)
                                                            btn_class="bg-transparent text-red-800 border border-red-700/40 hover:bg-red-700/5"
                                                            idle_text=Signal::derive(move || translate(i18n.locale.get(), "account.mfa.disable"))
                                                            busy_text=Signal::derive(move || translate(i18n.locale.get(), "account.action.disabling"))
                                                            on_click=Callback::new(move |_: ()| on_mfa_disable.run(()))
                                                        />
                                                    </div>
                                                </div>
                                            })}
                                        </div>
                                    }.into_any(),

                                    AccountTab::Sessions => view! {
                                        <div class=move || format!(
                                            "rounded-2xl border border-line bg-canvas p-5 sm:p-6 md:p-8 {}",
                                            if busy.get() { "opacity-55 pointer-events-none transition-all" } else { "" }
                                        )>
                                            <div class="flex items-center justify-between gap-3 flex-wrap">
                                                <h2 class="text-xl font-semibold tracking-tight text-hero">
                                                    {translate(i18n.locale.get(), "account.sessions.title")}
                                                </h2>
                                            </div>
                                            <p class="text-sm text-sage leading-relaxed mt-2 mb-6">
                                                {translate(i18n.locale.get(), "account.sessions.hint")}
                                            </p>

                                            <div class="max-sm:max-w-[none] mb-6 max-w-[22rem] flex flex-col gap-1.5 min-w-0">
                                                <label for="session-password" class="text-xs font-semibold tracking-wide text-sage uppercase">
                                                    {translate(i18n.locale.get(), "account.sessions.password_label")}
                                                </label>
                                                <input
                                                    id="session-password"
                                                    type="password"
                                                    autocomplete="current-password"
                                                    class="w-full min-h-[2.9rem] py-2.5 px-3.5 rounded-[0.85rem] border border-line bg-canvas text-hero text-base outline-none focus:border-brand/40 focus:ring-2 focus:ring-brand/10 transition-all"
                                                    prop:value=move || session_password.get()
                                                    on:input=move |ev| set_session_password.set(event_target_value(&ev))
                                                />
                                            </div>

                                            {if sessions.get().is_empty() {
                                                view! {
                                                    <p class="text-center py-10 px-6 text-[15px] font-light text-sage rounded-2xl bg-[color-mix(in_srgb,var(--color-canvas)50%,transparent)]">
                                                        {translate(i18n.locale.get(), "account.sessions.empty")}
                                                    </p>
                                                }.into_any()
                                            } else {
                                                view! {
                                                    <div class="flex flex-col">
                                                        {sessions.get().into_iter().enumerate().map(|(index, sess)| {
                                                            view! {
                                                                <SessionRow
                                                                    device=sess.device.clone()
                                                                    ip=sess.ip.clone()
                                                                    created_at=sess.created_at.clone()
                                                                    is_current=sess.is_current
                                                                    session_id=sess.id.clone()
                                                                    index=index
                                                                    busy=Signal::derive(move || busy.get())
                                                                    on_revoke=on_revoke_session
                                                                />
                                                            }
                                                        }).collect_view()}
                                                    </div>
                                                }.into_any()
                                            }}

                                            <div class="flex flex-wrap items-center gap-3 mt-5 mt-6">
                                                <AnimatedButton
                                                    loading=Signal::derive(move || busy.get())
                                                    disabled=Signal::derive(|| false)
                                                    btn_class="bg-transparent text-red-800 border border-red-700/40 hover:bg-red-700/5"
                                                    idle_text=Signal::derive(move || translate(i18n.locale.get(), "account.sessions.logout_all"))
                                                    busy_text=Signal::derive(move || translate(i18n.locale.get(), "account.action.signing_out"))
                                                    on_click=Callback::new(move |_: ()| on_logout_all.run(()))
                                                />
                                            </div>
                                        </div>
                                    }.into_any(),
                                }}
                            </div>
                        </div>
                        </div>
                    }.into_any()
                } else {
                    view! { <span class="hidden" aria-hidden="true"></span> }.into_any()
                }}
                </div>
            </section>
        }
}
