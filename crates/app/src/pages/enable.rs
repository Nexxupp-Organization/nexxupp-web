use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;

use crate::components::ui::skeleton::Skeleton;
use crate::i18n::{I18n, translate};
use crate::soft_load::{await_min_skeleton, loading_started};
use nexxupp_api::{
    ApiClient, ApiError, ProductCatalogItem, ProductUserStatus, UserProductsResponse,
};

const ENABLE_SHELL: &str = "w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px]";
const ENABLE_HEADLINE: &str = "w-full max-w-none sm:max-w-[36rem] md:max-w-[38rem] lg:max-w-[36rem] xl:max-w-[38rem] text-[2.375rem] sm:text-[2.625rem] md:text-[2.875rem] lg:text-[3.125rem] xl:text-[3.375rem] font-semibold leading-[1.14] sm:leading-[1.12] lg:leading-[1.15] tracking-[-0.02em] lg:tracking-[-0.025em] text-left text-hero";
const ENABLE_HERO_IMAGE: &str = "/hero/hero.png";
const ENABLE_PANEL: &str = "sm:py-[2.25rem] sm:px-8 sm:rounded-2xl sm:min-h-[280px] lg:py-11 lg:px-10 lg:rounded-2xl p-4 rounded-2xl block w-full border border-line bg-canvas-muted";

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
                "relative min-h-10 py-2 px-4 rounded-xl text-sm font-semibold cursor-pointer inline-flex items-center justify-center transition-all gap-[0.4rem] rounded-[0.65rem] font-medium no-underline {btn_class} {}",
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
            <span class="max-sm:min-w-0 max-sm:w-full relative inline-flex items-center justify-center min-w-[5.75rem] min-h-[1.3rem]">
                <span class="inline-flex items-center justify-center gap-[0.45rem] whitespace-nowrap transition-all opacity-100">
                    {move || idle_text.get()}
                </span>
                <span class="inline-flex items-center justify-center gap-[0.45rem] whitespace-nowrap transition-all absolute inset-0 opacity-0 pointer-events-none">
                    <EnableSpinner />
                    {move || busy_text.get()}
                </span>
            </span>
        </button>
    }
}

#[component]
fn EnableStatsRow(response: UserProductsResponse) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let total = response.products.len();
    let enabled = response.enabled_count;
    let needs_setup = response.needs_setup;

    view! {
        <div class="sm:mt-10 max-sm:gap-[0.4rem] flex items-center gap-2 mt-5">
            <span class="max-sm:text-[0.625rem] max-sm:py-[0.4rem] max-sm:px-2.5 inline-flex items-center gap-[0.45rem] py-[0.45rem] px-[0.8rem] rounded-full border border-line bg-canvas font-mono text-[0.6875rem] font-semibold tracking-[0.04em] text-sage">
                <span>{move || translate(i18n.locale.get(), "enable.stats.enabled")}</span>
                <strong>{enabled.to_string()}</strong>
            </span>
            <span class="max-sm:text-[0.625rem] max-sm:py-[0.4rem] max-sm:px-2.5 inline-flex items-center gap-[0.45rem] py-[0.45rem] px-[0.8rem] rounded-full border border-line bg-canvas font-mono text-[0.6875rem] font-semibold tracking-[0.04em] text-sage">
                <span>{move || translate(i18n.locale.get(), "enable.stats.catalog")}</span>
                <strong>{total.to_string()}</strong>
            </span>
            {needs_setup.then(|| view! {
                <p class="max-sm:text-[13px] max-sm:py-2.5 max-sm:px-3 flex-1 w-auto py-3 px-3.5 rounded-[0.85rem] bg-[color-mix(in_srgb,#e8c46810%,var(--color-canvas))] border border-line/70 text-sm leading-normal text-sage-dark">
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
            class="max-sm:items-end max-sm:p-0 fixed inset-0 z-[60] flex items-center justify-center p-5 bg-[color-mix(in_srgb,var(--color-hero)42%,transparent)]"
            role="dialog"
            aria-modal="true"
            aria-labelledby=""
            on:click=move |ev| {
                if ev.target() == ev.current_target() {
                    on_cancel.run(());
                }
            }
        >
            <div class="max-sm:max-w-[none] max-sm:rounded-[1.25rem 1.25rem 0 0] max-sm:overflow-y-auto w-full max-w-[28rem] rounded-[1.25rem] border border-line bg-canvas p-6 shadow-sm" on:click=|ev: leptos::ev::MouseEvent| ev.stop_propagation()>
                <h2 id="" class="text-xl font-semibold tracking-tight text-hero mb-3">
                    {move || translate(i18n.locale.get(), "enable.delete.title")}
                </h2>
                <p class="text-[15px] font-light leading-relaxed text-sage mb-5">{warning}</p>

                <form
                    class="space-y-0"
                    on:submit=move |ev| {
                        ev.prevent_default();
                        if !busy.get_untracked() {
                            on_confirm.run(());
                        }
                    }
                >
                    <div class="flex flex-col gap-[0.4rem] mb-4">
                        <label class="font-mono text-[0.6875rem] font-semibold tracking-wider uppercase text-sage-light" for="">
                            {move || translate(i18n.locale.get(), "enable.delete.confirm_label")}
                        </label>
                        <input
                            id=""
                            class="min-h-11 py-2.5 px-3.5 rounded-xl border border-line bg-canvas-muted text-hero text-[15px]"
                            type="text"
                            autocomplete="off"
                            placeholder=move || translate(i18n.locale.get(), "enable.delete.confirm_placeholder")
                            bind:value=confirm_text
                        />
                    </div>

                    <div class="flex flex-col gap-[0.4rem] mb-4">
                        <label class="font-mono text-[0.6875rem] font-semibold tracking-wider uppercase text-sage-light" for="">
                            {move || translate(i18n.locale.get(), password_label_key())}
                        </label>
                        <input
                            id=""
                            class="min-h-11 py-2.5 px-3.5 rounded-xl border border-line bg-canvas-muted text-hero text-[15px]"
                            type="password"
                            autocomplete="current-password"
                            placeholder=move || translate(i18n.locale.get(), "enable.delete.password_placeholder")
                            bind:value=password_or_code
                        />
                    </div>

                    {move || delete_error.get().map(|message| view! {
                        <p class="text-sm text-brand mb-3" role="alert">{message}</p>
                    })}

                    <div class="max-sm:gap-2 flex items-center justify-end gap-[0.6rem] mt-1">
                        <button
                            type="button"
                            class="relative min-h-10 py-2 px-4 rounded-xl text-sm font-semibold cursor-pointer inline-flex items-center justify-center transition-all text-sage-dark bg-transparent border border-line"
                            disabled=move || busy.get()
                            on:click=move |_| on_cancel.run(())
                        >
                            {move || translate(i18n.locale.get(), "enable.delete.cancel")}
                        </button>
                        <AnimatedButton
                            submit=true
                            loading=Signal::derive(move || busy.get())
                            disabled=Signal::derive(|| false)
                            btn_class="text-canvas bg-brand border border-brand shadow-sm"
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
            <div class="sm:pb-6 sm:mb-6 max-sm:mb-5 pb-5 mb-5 border-b border-line space-y-3">
                <Skeleton class="h-7 w-48" />
                <Skeleton class="h-4 w-full max-w-xl" />
                <Skeleton class="h-4 w-5/6 max-w-lg" />
            </div>
            <div class="flex flex-col gap-5 pt-2">
                {(0..3).map(|_| view! {
                    <div class="md:grid-cols-[7.5rem_minmax(0,_1fr)] md:py-7 md:px-8 md:gap-8 rounded-[1.125rem] border border-line bg-canvas p-5 grid grid-cols-1 gap-6">
                        <div class="flex flex-col items-start gap-3 md:items-center">
                            <Skeleton class="h-[4.5rem] w-[4.5rem] md:h-[5.5rem] md:w-[5.5rem] rounded-[1.25rem]" />
                            <Skeleton class="h-3 w-16" />
                        </div>
                        <div class="space-y-3 min-w-0">
                            <div class="flex gap-2">
                                <Skeleton class="h-3 w-20" />
                                <Skeleton class="h-5 w-24 rounded-full" />
                            </div>
                            <Skeleton class="h-7 w-2/5" />
                            <Skeleton class="h-3 w-full max-w-md" />
                            <div class="flex flex-wrap gap-2 pt-1">
                                <Skeleton class="h-10 w-28 rounded-[0.65rem]" />
                                <Skeleton class="h-10 w-24 rounded-[0.65rem]" />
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
    let _row_delay = format!("{}ms", 120 + index.saturating_mul(70));

    view! {
        <article
            class=move || format!(" {}", if busy_slug.get().as_deref() == Some(slug_busy_row.as_str()) {
                    "opacity-55 pointer-events-none"
                } else {
                    ""
                }
            )
        >
            <div class="md:min-h-[100%] relative min-h-[11rem]">
                <div class="md:absolute md:inset-0 md:min-h-[100%] md:text-[3.25rem] flex items-center justify-center w-full min-h-[11rem] text-[2.75rem] font-semibold tracking-tight text-brand" aria-hidden="true">
                    {initial_of(&name_monogram)}
                </div>
                <span class="font-mono text-[0.6875rem] font-semibold tracking-wider uppercase text-sage-faint">{slug.clone()}</span>
            </div>

            <div class="md:py-7 md:px-8 flex flex-col gap-4 min-w-0 p-5">
                <div class="flex items-center gap-[0.5rem 0.75rem]">
                    {tag_from_api.clone().map(|tag| view! {
                        <span class="text-[0.6875rem] font-semibold tracking-wider uppercase text-sage-light">{tag}</span>
                    })}
                    {match status {
                        ProductUserStatus::Enabled => view! {
                            <span class="inline-flex items-center gap-[0.35rem] py-[0.28rem] px-[0.6rem] rounded-full border border-line/70 bg-[color-mix(in_srgb,var(--color-brand)7%,var(--color-canvas))] font-mono text-[0.625rem] font-semibold tracking-[0.06em] uppercase text-brand">
                                <span class="w-[6px] h-[6px] rounded-full bg-brand" aria-hidden="true"></span>
                                {status_label}
                            </span>
                        }.into_any(),
                        _ => view! {
                            <span class="inline-flex items-center gap-[0.35rem] py-[0.28rem] px-[0.6rem] rounded-full border border-line/70 bg-[color-mix(in_srgb,var(--color-brand)7%,var(--color-canvas))] font-mono text-[0.625rem] font-semibold tracking-[0.06em] uppercase text-brand border-line bg-line/70 text-sage-light">
                                {status_label}
                            </span>
                        }.into_any(),
                    }}
                </div>

                <h2 class="sm:text-[1.75rem] text-2xl font-semibold tracking-tight leading-tight text-hero">{name}</h2>
                {(!description.is_empty()).then(|| view! {
                    <p class="text-[15px] font-light leading-relaxed text-sage max-w-[40rem]">{description}</p>
                })}
                {meta_label().map(|label| view! {
                    <p class="mt-[-0.35rem] font-mono text-[0.6875rem] text-sage-faint">{label}</p>
                })}

                <div class="flex items-center gap-2.5 pt-1">
                    {(status == ProductUserStatus::Enabled).then(|| {
                        let slug_href = slug.clone();
                        view! {
                            <A
                                href=move || i18n.localize(&format!("/products/{slug_href}"))
                                attr:class="relative min-h-10 py-2 px-4 rounded-xl text-sm font-semibold cursor-pointer inline-flex items-center justify-center transition-all gap-[0.4rem] rounded-[0.65rem] font-medium no-underline bg-transparent text-sage-dark border border-line"
                            >
                                <span>{move || translate(i18n.locale.get(), "enable.action.open_product")}</span>
                            </A>
                        }
                    })}

                    <AnimatedButton
                        loading=Signal::derive(move || busy_slug.get().as_deref() == Some(slug_busy_label.as_str()))
                        disabled=Signal::derive(move || !can_enable)
                        btn_class="bg-brand text-canvas border border-brand"
                        idle_text=Signal::derive(move || translate(i18n.locale.get(), "enable.action.enable"))
                        busy_text=Signal::derive(move || translate(i18n.locale.get(), "enable.action.enabling"))
                        on_click=Callback::new(move |_: ()| on_enable.run(slug_for_enable.clone()))
                    />

                    {can_delete.then(|| view! {
                        <button
                            type="button"
                            class=move || format!(
                                "relative min-h-10 py-2 px-4 rounded-xl text-sm font-semibold cursor-pointer inline-flex items-center justify-center transition-all gap-[0.4rem] rounded-[0.65rem] font-medium no-underline bg-transparent text-sage-dark border border-line {}",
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

    Effect::new(move |_| reload.run(()));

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
        move |_: ()| {
            if delete_in_progress.get_untracked() {
                return;
            }

            let locale = i18n.locale.get_untracked();

            if confirm_text.get().trim() != "DELETE" {
                set_delete_error.set(Some(translate(locale, "enable.delete.error_confirm")));
                return;
            }

            let password = password_or_code.get();
            if password.trim().is_empty() {
                set_delete_error.set(Some(translate(locale, "enable.delete.error_auth")));
                return;
            }

            let Some(target) = pending_delete.get_untracked() else {
                return;
            };

            let api = api.clone();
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
            <section class="w-full overflow-x-hidden">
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

                        <A href=move || i18n.localize("/account") attr:class="lg:inline-flex max-md:hidden items-center gap-2 mt-8 self-start text-sm font-medium text-sage-dark no-underline">
                            <span>{move || translate(i18n.locale.get(), "enable.sidebar.account")}</span>
                            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                                <path d="m9 18 6-6-6-6"/>
                            </svg>
                        </A>
                    </div>

                    <A href=move || i18n.localize("/account") attr:class="lg:hidden flex items-center justify-between gap-3 w-full min-h-11 mt-5 py-2.5 px-3.5 rounded-[0.85rem] border border-line bg-canvas text-sm font-medium text-sage-dark no-underline transition-all">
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
                        class="block w-full min-h-[220px] sm:min-h-[280px] md:min-h-[360px] lg:min-h-[420px] rounded-lg object-cover object-center"
                    />
                </div>

                <div class=format!(
                    "{ENABLE_SHELL} pb-6 sm:pb-10 md:pb-12 lg:pb-14 animate-fade-up"
                )>
                    {move || if loading.get() {
                        view! { <EnableLoadingSkeleton /> }.into_any()
                    } else if load_error.get() {
                        view! {
                            <div class="space-y-8 animate-fade-up">
                                <EnableLoadingSkeleton />
                                <div class=ENABLE_PANEL>
                                <div class="max-sm:min-h-0 max-sm:py-5 max-sm:px-1 sm:min-h-[280px] sm:py-12 sm:px-8 flex items-center justify-center py-8 px-4">
                                    <div class="text-center w-full max-w-[26rem]">
                                        <div class="w-[3.25rem] h-[3.25rem] rounded-2xl flex items-center justify-center text-brand bg-[color-mix(in_srgb,var(--color-brand)8%,var(--color-canvas))] border border-line/70" aria-hidden="true">
                                            <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75">
                                                <rect x="3" y="3" width="7" height="7" rx="1.5"/>
                                                <rect x="14" y="3" width="7" height="7" rx="1.5"/>
                                                <rect x="3" y="14" width="7" height="7" rx="1.5"/>
                                                <rect x="14" y="14" width="7" height="7" rx="1.5"/>
                                            </svg>
                                        </div>
                                        <h2 class="max-sm:text-xl text-2xl font-semibold tracking-tight text-hero mb-3">
                                            {translate(i18n.locale.get(), "enable.title")}
                                        </h2>
                                        <p class="max-sm:text-sm max-sm:leading-relaxed text-[15px] font-light leading-relaxed text-sage mb-6">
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
                                                    attr:class="relative min-h-10 py-2 px-4 rounded-xl text-sm font-semibold cursor-pointer inline-flex items-center justify-center transition-all text-canvas bg-brand border border-brand shadow-sm w-full"
                                                >
                                                    {translate(i18n.locale.get(), "nav.login")}
                                                </A>
                                            }.into_any()
                                        } else {
                                            view! {
                                                <button
                                                    type="button"
                                                    class="inline-flex items-center justify-center min-h-10 py-2 px-5 rounded-xl text-sm font-semibold text-canvas bg-brand border border-brand cursor-pointer transition-all w-full"
                                                    on:click=move |_| reload.run(())
                                                >
                                                    {translate(i18n.locale.get(), "enable.action.retry")}
                                                </button>
                                            }.into_any()
                                        }}
                                    </div>
                                </div>
                            </div>
                            </div>
                        }.into_any()
                    } else if let Some(response) = data.get() {
                        view! {
                            <div class=format!("{ENABLE_PANEL} content-reveal")>
                                <div class="sm:pb-6 sm:mb-6 max-sm:mb-5 pb-5 mb-5 border-b border-line">
                                    <h2 class="sm:text-lg max-sm:text-base text-base font-semibold tracking-tight text-hero mb-[0.4rem]">
                                        {translate(i18n.locale.get(), "enable.panel.title")}
                                    </h2>
                                    <p class="sm:text-sm max-sm:text-[13px] max-sm:leading-normal text-[13px] font-light leading-relaxed text-sage max-w-[40rem]">
                                        {translate(i18n.locale.get(), "enable.panel.lead")}
                                    </p>
                                </div>

                                {if response.products.is_empty() {
                                    view! {
                                        <div class="text-center py-10 px-6 text-sage font-light rounded-2xl bg-[color-mix(in_srgb,var(--color-canvas)50%,transparent)]">
                                            {translate(i18n.locale.get(), "enable.empty")}
                                        </div>
                                    }.into_any()
                                } else {
                                    view! {
                                        <div class="flex flex-col gap-5" role="list">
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
