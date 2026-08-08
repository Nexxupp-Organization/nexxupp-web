use leptos::prelude::*;

use super::account_section::AccountSections;
use super::service::spawn_calendar;
use super::settings::{CalTheme, SUPPORTED_DATE_FORMATS, SUPPORTED_LOCALES, SettingsCtx};
use super::settings_sync::SettingsSync;
use super::toast_layer::ToastBus;
use crate::api::{ApiClient, CalendarResponse, UpdateCalendarNotificationPreferencesRequest};
use crate::auth_session::AuthSession;
use crate::i18n::translate;
use crate::oauth;
use std::collections::HashMap;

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
    "Asia/Dubai",
    "Asia/Kolkata",
    "Asia/Shanghai",
    "Asia/Tokyo",
    "Asia/Seoul",
    "Australia/Sydney",
    "Pacific/Auckland",
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum SettingsTab {
    General,
    Appearance,
    Scheduling,
    Account,
}

#[component]
pub fn SettingsPanel(
    open: ReadSignal<bool>,
    calendars: ReadSignal<Vec<CalendarResponse>>,
    is_demo: Signal<bool>,
    on_close: Callback<()>,
) -> impl IntoView {
    let ctx = SettingsCtx::use_ctx();
    let i18n = crate::i18n::I18n::use_ctx();
    let api = expect_context::<ApiClient>();
    let session = AuthSession::use_ctx();
    let toast = ToastBus::use_ctx();
    let sync_ctl = SettingsSync::new();
    let (tab, set_tab) = signal(SettingsTab::General);
    let (notif_by_cal, set_notif_by_cal) = signal::<HashMap<String, bool>>(HashMap::new());

    // Load per-calendar notification prefs when Account tab is open (live only).
    Effect::new(move |_| {
        if tab.get() != SettingsTab::Account || is_demo.get() || !open.get() {
            return;
        }
        let list = calendars.get();
        for cal in list {
            let id = cal.id.clone();
            if notif_by_cal.get_untracked().contains_key(&id) {
                continue;
            }
            spawn_calendar(move |svc| async move {
                if let Ok(p) = svc.calendar_notification_preferences(&id).await {
                    set_notif_by_cal.update(|m| {
                        m.insert(id, p.notifications_enabled);
                    });
                }
            });
        }
    });

    let sign_out = Callback::new({
        move |_: ()| {
            oauth::clear_tokens();
            session.mark_logged_out();
            on_close.run(());
        }
    });

    // Capture ApiClient at setup (not expect_context inside the click Callback —
    // reactive Owner context is gone by the time the event fires).
    let sync = Callback::new({
        let api = api.clone();
        move |_: ()| {
            sync_ctl.schedule_account_sync(
                ctx,
                is_demo.get_untracked(),
                session,
                toast,
                api.clone(),
            );
        }
    });
    let save_now = Callback::new({
        let api = api.clone();
        move |_: ()| {
            sync_ctl.save_now(ctx, is_demo.get_untracked(), session, toast, api.clone());
        }
    });
    let save_local = Callback::new(move |_: ()| {
        sync_ctl.mark_local_saved();
    });

    view! {
        <aside
            class="cal-settings-panel cal-popup-panel cal-popup-panel--right cal-popup-panel--glass"
            class:cal-popup-panel--open=move || open.get()
            role="dialog"
            aria-modal="true"
            aria-label=move || translate("calendar.settings.title")
            aria-hidden=move || !open.get()
        >
            <div class="cal-popup-panel-head">
                <div class="cal-popup-panel-head-text">
                    <p class="cal-popup-panel-title">{move || translate("calendar.settings.title")}</p>
                    <Show when=move || !sync_ctl.status().get().is_empty()>
                        <p
                            class="cal-settings-hint"
                            class:cal-settings-sync--busy=move || sync_ctl.syncing().get()
                            role="status"
                        >
                            {move || sync_ctl.status().get()}
                        </p>
                    </Show>
                </div>
            </div>

            <div class="cal-popup-panel-body cal-settings-body">
                <nav class="cal-settings-nav" aria-label="Settings sections">
                    {[
                        (SettingsTab::General, "calendar.settings.tab.general"),
                        (SettingsTab::Appearance, "calendar.settings.tab.appearance"),
                        (SettingsTab::Scheduling, "calendar.settings.tab.scheduling"),
                        (SettingsTab::Account, "calendar.settings.tab.account"),
                    ]
                    .into_iter()
                    .map(|(t, key)| {
                        let active = move || tab.get() == t;
                        view! {
                            <button
                                type="button"
                                class="cal-settings-nav-btn"
                                class:cal-settings-nav-btn--active=active
                                aria-current=move || active().then_some("page")
                                on:click=move |_| set_tab.set(t)
                            >
                                {move || translate(key)}
                            </button>
                        }
                    })
                    .collect_view()}
                </nav>

                <div class="cal-settings-scroll">
                    <Show when=move || tab.get() == SettingsTab::General>
                        <SettingsSection title=move || translate("calendar.settings.general.title")>
                            <SettingsField label=move || translate("calendar.settings.language")>
                                <select
                                    class="cal-settings-input cal-settings-select"
                                    // Keep closed-control label in sync (prop:value alone is flaky
                                    // with static option children in WASM — options also set selected).
                                    prop:value=move || {
                                        let code = i18n.locale.get().code().to_string();
                                        if SUPPORTED_LOCALES.iter().any(|(c, _)| *c == code) {
                                            code
                                        } else {
                                            "en".to_string()
                                        }
                                    }
                                    on:click=move |ev| {
                                        ev.stop_propagation();
                                    }
                                    on:mousedown=move |ev| {
                                        ev.stop_propagation();
                                    }
                                    on:change=move |ev| {
                                        ev.stop_propagation();
                                        let v = event_target_value(&ev);
                                        ctx.set_locale_ui_only(v);
                                        // Soft apply — reactive translate() updates chrome without reload.
                                    }
                                >
                                    {SUPPORTED_LOCALES
                                        .iter()
                                        .copied()
                                        .map(|(code, label)| {
                                            let selected = move || i18n.locale.get().code() == code;
                                            view! {
                                                <option value=code selected=selected>
                                                    {format!("{label} ({code})")}
                                                </option>
                                            }
                                        })
                                        .collect_view()}
                                </select>
                                <p class="cal-settings-hint">
                                    {move || translate("calendar.settings.language_hint")}
                                </p>
                            </SettingsField>
                            <SettingsField label=move || translate("calendar.settings.timezone")>
                                <select
                                    class="cal-settings-input cal-settings-select"
                                    prop:value=move || ctx.read().get().timezone.clone()
                                    on:click=move |ev| ev.stop_propagation()
                                    on:mousedown=move |ev| ev.stop_propagation()
                                    on:change=move |ev| {
                                        ev.stop_propagation();
                                        let v = event_target_value(&ev);
                                        ctx.update(|s| s.timezone = v);
                                        sync.run(());
                                    }
                                >
                                    {move || {
                                        let current = ctx.read().get().timezone;
                                        let mut zones: Vec<String> = COMMON_TIMEZONES
                                            .iter()
                                            .map(|s| (*s).to_string())
                                            .collect();
                                        if !zones.iter().any(|z| z == &current) && !current.is_empty() {
                                            zones.insert(0, current.clone());
                                        }
                                        zones
                                            .into_iter()
                                            .map(|tz| {
                                                let label = tz.clone();
                                                let tz_val = tz.clone();
                                                let selected = {
                                                    let c = current.clone();
                                                    let t = tz.clone();
                                                    move || c == t
                                                };
                                                view! {
                                                    <option value=tz_val selected=selected>
                                                        {label}
                                                    </option>
                                                }
                                            })
                                            .collect_view()
                                    }}
                                </select>
                            </SettingsField>
                            <SettingsField label=move || translate("calendar.settings.date_format")>
                                <div class="cal-settings-segment">
                                    {SUPPORTED_DATE_FORMATS.iter().copied().map(|fmt| {
                                        let active = move || ctx.read().get().date_format == fmt;
                                        view! {
                                            <button
                                                type="button"
                                                class="cal-settings-segment-btn"
                                                class:cal-settings-segment-btn--active=active
                                                on:click=move |_| {
                                                    ctx.update(|s| s.date_format = fmt.to_string());
                                                    sync.run(());
                                                }
                                            >
                                                {fmt}
                                            </button>
                                        }
                                    }).collect_view()}
                                </div>
                            </SettingsField>
                            <SettingsToggle
                                label=move || translate("calendar.settings.week_monday")
                                checked=Signal::derive(move || ctx.read().get().week_starts_monday)
                                on_change=Callback::new(move |v| {
                                    ctx.update(|s| s.week_starts_monday = v);
                                    sync.run(());
                                })
                            />
                            <SettingsToggle
                                label=move || translate("calendar.settings.time_12h")
                                checked=Signal::derive(move || ctx.read().get().time_12h)
                                on_change=Callback::new(move |v| {
                                    ctx.update(|s| s.time_12h = v);
                                    sync.run(());
                                })
                            />
                            <SettingsField label=move || translate("calendar.settings.default_duration")>
                                <div class="cal-settings-segment">
                                    {[30, 45, 60, 90].into_iter().map(|mins| {
                                        let active = move || ctx.read().get().default_duration_mins == mins;
                                        view! {
                                            <button
                                                type="button"
                                                class="cal-settings-segment-btn"
                                                class:cal-settings-segment-btn--active=active
                                                on:click=move |_| {
                                                    ctx.update(|s| s.default_duration_mins = mins);
                                                    save_local.run(());
                                                }
                                            >
                                                {format!("{mins}m")}
                                            </button>
                                        }
                                    }).collect_view()}
                                </div>
                            </SettingsField>
                        </SettingsSection>
                    </Show>

                    <Show when=move || tab.get() == SettingsTab::Appearance>
                        <SettingsSection title=move || translate("calendar.settings.appearance.title")>
                            <SettingsField label=move || translate("calendar.settings.theme")>
                                <div class="cal-settings-segment">
                                    {[
                                        (CalTheme::System, "calendar.settings.theme.system"),
                                        (CalTheme::Light, "calendar.settings.theme.light"),
                                        (CalTheme::Dark, "calendar.settings.theme.dark"),
                                    ]
                                    .into_iter()
                                    .map(|(theme, key)| {
                                        let active = move || ctx.read().get().theme == theme;
                                        view! {
                                            <button
                                                type="button"
                                                class="cal-settings-segment-btn"
                                                class:cal-settings-segment-btn--active=active
                                                on:click=move |_| {
                                                    ctx.update(|s| s.theme = theme);
                                                    sync.run(());
                                                }
                                            >
                                                {move || translate(key)}
                                            </button>
                                        }
                                    })
                                    .collect_view()}
                                </div>
                            </SettingsField>
                            <SettingsField label=move || translate("calendar.settings.density")>
                                <div class="cal-settings-segment">
                                    {[
                                        (0.75, "calendar.settings.density.compact"),
                                        (1.0, "calendar.settings.density.default"),
                                        (1.35, "calendar.settings.density.comfort"),
                                    ]
                                    .into_iter()
                                    .map(|(zoom, key)| {
                                        let active = move || (ctx.read().get().time_zoom - zoom).abs() < 0.01;
                                        view! {
                                            <button
                                                type="button"
                                                class="cal-settings-segment-btn"
                                                class:cal-settings-segment-btn--active=active
                                                on:click=move |_| {
                                                    ctx.update(|s| s.time_zoom = zoom);
                                                    save_local.run(());
                                                }
                                            >
                                                {move || translate(key)}
                                            </button>
                                        }
                                    })
                                    .collect_view()}
                                </div>
                            </SettingsField>
                            <SettingsToggle
                                label=move || translate("calendar.settings.animations")
                                checked=Signal::derive(move || ctx.read().get().animations)
                                on_change=Callback::new(move |v| {
                                    ctx.update(|s| s.animations = v);
                                    save_local.run(());
                                })
                            />
                        </SettingsSection>
                    </Show>

                    <Show when=move || tab.get() == SettingsTab::Scheduling>
                        <SettingsSection title=move || translate("calendar.settings.scheduling.title")>
                            <SettingsToggle
                                label=move || translate("calendar.settings.show_weekends")
                                checked=Signal::derive(move || ctx.read().get().show_weekends)
                                on_change=Callback::new(move |v| {
                                    ctx.update(|s| s.show_weekends = v);
                                    save_local.run(());
                                })
                            />
                            <SettingsToggle
                                label=move || translate("calendar.conflict.toggle")
                                checked=Signal::derive(move || ctx.read().get().conflict_aware)
                                on_change=Callback::new(move |v| {
                                    ctx.update(|s| s.conflict_aware = v);
                                    save_local.run(());
                                })
                            />
                            <SettingsField label=move || translate("calendar.settings.default_reminder")>
                                <div class="cal-settings-segment">
                                    {[5, 15, 30, 60].into_iter().map(|mins| {
                                        let active = move || ctx.read().get().default_reminder_mins == mins;
                                        view! {
                                            <button
                                                type="button"
                                                class="cal-settings-segment-btn"
                                                class:cal-settings-segment-btn--active=active
                                                on:click=move |_| {
                                                    ctx.update(|s| s.default_reminder_mins = mins);
                                                    save_local.run(());
                                                }
                                            >
                                                {format!("{mins}m")}
                                            </button>
                                        }
                                    }).collect_view()}
                                </div>
                            </SettingsField>
                        </SettingsSection>
                    </Show>

                    <Show when=move || tab.get() == SettingsTab::Account>
                        <SettingsSection title=move || translate("calendar.settings.notifications")>
                            <SettingsToggle
                                label=move || translate("calendar.settings.email_notifications")
                                hint_key="calendar.settings.email_notifications_hint"
                                checked=Signal::derive(move || ctx.read().get().email_notifications)
                                on_change=Callback::new(move |v| {
                                    ctx.update(|s| s.email_notifications = v);
                                    sync.run(());
                                })
                            />
                            {move || {
                                calendars.get().into_iter().map(|cal| {
                                    let cal_id = cal.id.clone();
                                    let cal_name = cal.name.clone();
                                    let cal_color = cal.color.clone();
                                    let cal_id_n = cal_id.clone();
                                    let cal_id_n2 = cal_id.clone();
                                    view! {
                                        <SettingsToggle
                                            label=move || cal_name.clone()
                                            color=cal_color.clone()
                                            checked=Signal::derive(move || {
                                                notif_by_cal
                                                    .get()
                                                    .get(&cal_id_n)
                                                    .copied()
                                                    .unwrap_or(true)
                                            })
                                            on_change=Callback::new(move |v| {
                                                if is_demo.get_untracked() {
                                                    return;
                                                }
                                                let id = cal_id_n2.clone();
                                                set_notif_by_cal.update(|m| {
                                                    m.insert(id.clone(), v);
                                                });
                                                spawn_calendar(move |svc| async move {
                                                    let body =
                                                        UpdateCalendarNotificationPreferencesRequest {
                                                            notifications_enabled: v,
                                                        };
                                                    if let Ok(p) = svc
                                                        .calendar_update_notification_preferences(
                                                            &id, &body,
                                                        )
                                                        .await
                                                    {
                                                        set_notif_by_cal.update(|m| {
                                                            m.insert(id, p.notifications_enabled);
                                                        });
                                                    }
                                                });
                                            })
                                        />
                                    }
                                }).collect_view()
                            }}
                        </SettingsSection>
                        <Show when=move || !is_demo.get()>
                            <AccountSections is_demo=is_demo on_sign_out=sign_out />
                        </Show>
                        <Show when=move || session.logged_in.get()>
                            <section class="cal-settings-card">
                                <div class="cal-settings-card-body">
                                    <button
                                        type="button"
                                        class="cal-nc-btn cal-nc-btn--ghost cal-nc-btn--danger cal-settings-btn-block"
                                        on:click=move |_| sign_out.run(())
                                    >
                                        {move || translate("calendar.shell.sign_out")}
                                    </button>
                                </div>
                            </section>
                        </Show>
                    </Show>
                </div>
            </div>

            <div class="cal-popup-panel-foot">
                <p class="cal-settings-hint" style="flex:1; margin:0;" role="status">
                    {move || {
                        let s = sync_ctl.status().get();
                        if s.is_empty() {
                            if sync_ctl.dirty().get() {
                                translate("calendar.settings.unsaved")
                            } else {
                                String::new()
                            }
                        } else {
                            s
                        }
                    }}
                </p>
                <button
                    type="button"
                    class="cal-nc-btn cal-nc-btn--ghost"
                    on:click=move |_| on_close.run(())
                >
                    {move || translate("calendar.compose.cancel")}
                </button>
                <button
                    type="button"
                    class="cal-nc-btn cal-nc-btn--primary"
                    disabled=move || sync_ctl.syncing().get()
                    on:click=move |_| save_now.run(())
                >
                    {move || if sync_ctl.syncing().get() {
                        translate("calendar.settings.syncing")
                    } else {
                        translate("calendar.settings.save")
                    }}
                </button>
            </div>
        </aside>
    }
}

#[component]
fn SettingsSection(
    title: impl Fn() -> String + Send + Sync + 'static,
    children: Children,
) -> impl IntoView {
    view! {
        <section class="cal-settings-card">
            // Invoke in a reactive scope so language switches re-render the title.
            <h3 class="cal-settings-card-title">{move || title()}</h3>
            <div class="cal-settings-card-body">{children()}</div>
        </section>
    }
}

#[component]
fn SettingsField(
    label: impl Fn() -> String + Send + Sync + 'static,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="cal-settings-field">
            <span class="cal-settings-label">{move || label()}</span>
            {children()}
        </div>
    }
}

#[component]
fn SettingsToggle(
    label: impl Fn() -> String + Send + Sync + Clone + 'static,
    #[prop(optional)] hint_key: Option<&'static str>,
    #[prop(optional)] color: Option<String>,
    checked: Signal<bool>,
    on_change: Callback<bool>,
) -> impl IntoView {
    let label_aria = label.clone();
    let label_text = label;
    view! {
        <button
            type="button"
            class="cal-settings-toggle-row"
            class:cal-settings-toggle-row--on=move || checked.get()
            role="switch"
            aria-checked=move || checked.get()
            aria-label=label_aria
            on:click=move |_| on_change.run(!checked.get_untracked())
        >
            <span class="cal-settings-toggle-copy">
                <span class="cal-settings-label">
                    {color.map(|c| view! {
                        <span class="cal-settings-cal-dot" style=format!("background:{}", c)></span>
                    })}
                    {move || label_text()}
                </span>
                {hint_key.map(|key| view! {
                    <span class="cal-settings-hint">{move || translate(key)}</span>
                })}
            </span>
            <span
                class="cal-settings-switch"
                class:cal-settings-switch--on=move || checked.get()
                aria-hidden="true"
            >
                <span class="cal-settings-switch-knob"></span>
            </span>
        </button>
    }
}
