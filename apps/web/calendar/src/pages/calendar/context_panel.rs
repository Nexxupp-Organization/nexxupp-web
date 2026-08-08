use leptos::prelude::*;
use leptos::task::spawn_local;

use super::forms::{download_text, opt_string, parse_i32, show_status};
use super::merge::{detect_linked_page, detect_video_link};
use super::service::{CalendarServiceCtx, spawn_calendar};
use super::settings::SettingsCtx;
use super::time::{
    compose_day_span, compose_duration_mins, end_at_with_duration, format_compose_duration_label,
    format_compose_schedule, format_event_when_opts, format_naive, from_datetime_local_value,
    parse_naive, to_datetime_local_value,
};
use super::view_state::EventComposeDraft;
use crate::api::ApiError;
use crate::api::{
    AttendeeResponse, CalendarResponse, CreateEventRequest, CreateReminderRequest, EventResponse,
    InviteAttendeeRequest, ReminderResponse, UpdateEventRequest,
};
use crate::i18n::translate;

fn api_err(e: ApiError) -> String {
    format!("Error: {e}")
}

#[component]
pub fn ContextDock(
    selected_event_ids: ReadSignal<Vec<String>>,
    compose_draft: ReadSignal<Option<EventComposeDraft>>,
    calendars: ReadSignal<Vec<CalendarResponse>>,
    calendar_colors: Signal<std::collections::HashMap<String, String>>,
    on_close: Callback<()>,
    on_updated: Callback<EventResponse>,
    on_created: Callback<EventResponse>,
    on_deleted: Callback<()>,
) -> impl IntoView {
    let cal_ctx = expect_context::<CalendarServiceCtx>();
    let settings_ctx = SettingsCtx::use_ctx();
    let (title, set_title) = signal(String::new());
    let (description, set_description) = signal(String::new());
    let (location, set_location) = signal(String::new());
    let (notes, set_notes) = signal(String::new());
    let (start_at, set_start_at) = signal(String::new());
    let (end_at, set_end_at) = signal(String::new());
    let (timezone, set_timezone) = signal("UTC".to_string());
    let (calendar_id, set_calendar_id) = signal(String::new());
    let (attendees, set_attendees) = signal::<Vec<AttendeeResponse>>(Vec::new());
    let (reminders, set_reminders) = signal::<Vec<ReminderResponse>>(Vec::new());
    let (invite_email, set_invite_email) = signal(String::new());
    let (reminder_minutes, set_reminder_minutes) =
        signal(settings_ctx.get().default_reminder_mins.to_string());
    let (loading, set_loading) = signal(false);
    let (status, set_status) = signal(String::new());
    let (loaded_id, set_loaded_id) = signal::<Option<String>>(None);
    let (video_link, set_video_link) = signal::<Option<String>>(None);
    let (linked_page, set_linked_page) = signal::<Option<String>>(None);
    let (saved_tick, set_saved_tick) = signal(0u32);
    let (autosave_gen, set_autosave_gen) = signal(0u32);
    let title_ref = NodeRef::<leptos::html::Input>::new();

    let load_event = Callback::new(move |id: String| {
        set_loading.set(true);
        set_status.set(String::new());
        spawn_calendar(move |svc| async move {
            match svc.event_get(&id).await {
                Ok(e) => {
                    set_title.set(e.title.clone());
                    set_description.set(e.description.clone().unwrap_or_default());
                    set_location.set(e.location.clone().unwrap_or_default());
                    set_notes.set(e.notes.clone().unwrap_or_default());
                    set_start_at.set(e.start_at.clone());
                    set_end_at.set(e.end_at.clone());
                    set_timezone.set(e.timezone.clone());
                    set_calendar_id.set(e.calendar_id.clone());
                    set_video_link.set(detect_video_link(&e));
                    set_linked_page.set(detect_linked_page(&e));
                    set_loaded_id.set(Some(e.id.clone()));
                    match svc.event_attendees(&id).await {
                        Ok(list) => set_attendees.set(list),
                        Err(_) => set_attendees.set(Vec::new()),
                    }
                    match svc.event_reminders(&id).await {
                        Ok(list) => set_reminders.set(list),
                        Err(_) => set_reminders.set(Vec::new()),
                    }
                }
                Err(err) => show_status(set_status, api_err(err)),
            }
            set_loading.set(false);
        });
    });

    Effect::new(move |_| {
        if compose_draft.get().is_some() {
            spawn_local(async move {
                gloo_timers::future::TimeoutFuture::new(120).await;
                if let Some(el) = title_ref.get() {
                    let _ = el.focus();
                }
            });
        }
    });

    Effect::new(move |_| {
        if let Some(draft) = compose_draft.get() {
            set_title.set(draft.title.unwrap_or_default());
            set_description.set(String::new());
            set_location.set(String::new());
            set_notes.set(String::new());
            set_start_at.set(draft.start_at);
            set_end_at.set(draft.end_at);
            set_timezone.set(draft.timezone);
            set_calendar_id.set(draft.calendar_id);
            set_loaded_id.set(None);
            set_status.set(String::new());
            set_attendees.set(Vec::new());
            set_reminders.set(Vec::new());
            set_invite_email.set(String::new());
            set_reminder_minutes.set(settings_ctx.get().default_reminder_mins.to_string());
            set_video_link.set(None);
            set_linked_page.set(None);
            return;
        }
        match selected_event_ids.get().first().cloned() {
            Some(id) if selected_event_ids.get().len() == 1 => load_event.run(id),
            _ => {
                set_loaded_id.set(None);
                set_status.set(String::new());
                set_attendees.set(Vec::new());
                set_reminders.set(Vec::new());
                set_invite_email.set(String::new());
            }
        }
    });

    Effect::new(move |_| {
        let _ = (
            title.get(),
            description.get(),
            location.get(),
            notes.get(),
            start_at.get(),
            end_at.get(),
            loaded_id.get(),
        );
        let Some(id) = loaded_id.get_untracked() else {
            return;
        };
        if loading.get_untracked() {
            return;
        }
        set_autosave_gen.update(|g| *g += 1);
        let save_gen = autosave_gen.get_untracked();
        let save_title = title.get_untracked();
        let save_desc = description.get_untracked();
        let save_loc = location.get_untracked();
        let save_notes = notes.get_untracked();
        let save_start = start_at.get_untracked();
        let save_end = end_at.get_untracked();
        let save_tz = timezone.get_untracked();
        let on_updated = on_updated;
        let svc = cal_ctx.get();
        spawn_local(async move {
            gloo_timers::future::TimeoutFuture::new(500).await;
            if autosave_gen.get_untracked() != save_gen {
                return;
            }
            let body = UpdateEventRequest {
                title: Some(save_title),
                description: opt_string(&save_desc),
                location: opt_string(&save_loc),
                color: None,
                notes: opt_string(&save_notes),
                start_at: Some(save_start),
                end_at: Some(save_end),
                is_all_day: None,
                timezone: Some(save_tz),
            };
            if let Ok(e) = svc.event_update(&id, &body).await {
                set_saved_tick.update(|t| *t += 1);
                on_updated.run(e);
            }
        });
    });

    let is_compose = move || compose_draft.get().is_some();
    let open = move || is_compose() || selected_event_ids.get().len() == 1;
    let accent_color = move || {
        let cid = calendar_id.get();
        calendar_colors
            .get()
            .get(&cid)
            .cloned()
            .unwrap_or_else(|| "#a8a29e".to_string())
    };

    let duration_mins = move || compose_duration_mins(&start_at.get(), &end_at.get()).unwrap_or(60);

    let apply_duration = move |mins: i32| {
        if let Some(end) = end_at_with_duration(&start_at.get_untracked(), mins) {
            set_end_at.set(end);
        }
    };

    let duration_chip_options = move || {
        let mut chips = vec![15, 30, 45, 60, 90, 120];
        let default_mins = settings_ctx.read().get().default_duration_mins;
        if !chips.contains(&default_mins) {
            chips.push(default_mins);
            chips.sort_unstable();
        }
        chips
    };

    let run_create = move || {
        let cal_id = calendar_id.get_untracked();
        if cal_id.is_empty()
            || start_at.get_untracked().is_empty()
            || end_at.get_untracked().is_empty()
        {
            return;
        }
        let event_title = title.get_untracked();
        let event_title = if event_title.trim().is_empty() {
            translate("calendar.compose.untitled")
        } else {
            event_title
        };
        spawn_calendar(move |svc| async move {
            set_loading.set(true);
            let body = CreateEventRequest {
                title: event_title,
                description: opt_string(&description.get_untracked()),
                location: opt_string(&location.get_untracked()),
                color: None,
                notes: opt_string(&notes.get_untracked()),
                start_at: start_at.get_untracked(),
                end_at: end_at.get_untracked(),
                is_all_day: false,
                timezone: Some(timezone.get_untracked()),
                recurrence: None,
            };
            match svc.calendar_create_event(&cal_id, &body).await {
                Ok(e) => {
                    // Apply default reminder from settings when the user left the default.
                    let mins = parse_i32(&reminder_minutes.get_untracked()).unwrap_or(0);
                    if mins > 0 {
                        let eid = e.id.clone();
                        let _ = svc
                            .event_create_reminder(
                                &eid,
                                &CreateReminderRequest {
                                    minutes_before: mins,
                                },
                            )
                            .await;
                    }
                    on_created.run(e);
                }
                Err(e) => show_status(set_status, api_err(e)),
            }
            set_loading.set(false);
        });
    };

    view! {
        <aside
            class="cal-nc-context cal-dock cal-popup-panel cal-popup-panel--right cal-popup-panel--glass"
            class:cal-popup-panel--open=move || open()
            class:cal-nc-context--compose=move || is_compose()
            class:cal-settings-panel=move || is_compose()
            role="dialog"
            aria-modal="true"
            aria-label=move || if is_compose() {
                translate("calendar.compose.kicker")
            } else {
                translate("calendar.drawer.kicker")
            }
            aria-hidden=move || !open()
        >
            <Show
                when=move || is_compose()
                fallback=move || view! {
                    <div class="cal-popup-panel-head cal-nc-context-head">
                        <div class="cal-popup-panel-head-text">
                            <input
                                class="cal-nc-context-title-input"
                                type="text"
                                node_ref=title_ref
                                placeholder=move || translate("calendar.context.title_placeholder")
                                prop:value=move || title.get()
                                on:input=move |ev| set_title.set(event_target_value(&ev))
                            />
                            <Show when=move || !start_at.get().is_empty()>
                                {move || {
                                    let use_12h = settings_ctx.read().get().time_12h;
                                    view! {
                                        <p class="cal-nc-context-when">
                                            {format_event_when_opts(&start_at.get(), &end_at.get(), use_12h)}
                                        </p>
                                    }
                                }}
                            </Show>
                        </div>
                        <div class="cal-nc-context-head-actions">
                            {move || (saved_tick.get() > 0).then(|| view! {
                                <span class="cal-dock-saved">"✓"</span>
                            })}
                        </div>
                    </div>
                }
            >
                <div class="cal-popup-panel-head">
                    <p class="cal-popup-panel-title">{move || translate("calendar.compose.kicker")}</p>
                </div>
            </Show>

            {move || (!status.get().is_empty()).then(|| {
                let text = status.get();
                view! {
                    <p class="cal-panel-status" role="status">{text}</p>
                }
            })}

            <div class=move || if is_compose() {
                "cal-popup-panel-scroll cal-settings-scroll"
            } else {
                "cal-popup-panel-scroll"
            }>
                <Show when=move || is_compose() fallback=|| ()>
                    <div class="cal-settings-section">
                        <h3 class="cal-settings-section-title">{move || translate("calendar.compose.untitled")}</h3>
                        <div class="cal-settings-section-body">
                            <label class="cal-settings-field">
                                <span class="cal-settings-label">{move || translate("calendar.context.title_placeholder")}</span>
                                <input
                                    class="cal-settings-input"
                                    type="text"
                                    node_ref=title_ref
                                    placeholder=move || translate("calendar.compose.untitled")
                                    prop:value=move || title.get()
                                    on:input=move |ev| set_title.set(event_target_value(&ev))
                                    on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                                        if ev.key() == "Enter" && !loading.get_untracked() {
                                            ev.prevent_default();
                                            run_create();
                                        }
                                    }
                                />
                            </label>
                        </div>
                    </div>

                    <div class="cal-settings-section">
                        <h3 class="cal-settings-section-title">{move || translate("calendar.compose.when")}</h3>
                        <div class="cal-settings-section-body">
                            <Show when=move || !start_at.get().is_empty()>
                                {move || {
                                    let use_12h = settings_ctx.read().get().time_12h;
                                    let summary = format_compose_schedule(
                                        &start_at.get(),
                                        &end_at.get(),
                                        use_12h,
                                    );
                                    let mins = duration_mins();
                                    let duration_label = format_compose_duration_label(mins);
                                    let span = compose_day_span(&start_at.get(), &end_at.get())
                                        .filter(|d| *d > 1)
                                        .map(|d| {
                                            format!(
                                                " · {}",
                                                translate("calendar.compose.days_span")
                                                    .replace("{count}", &d.to_string())
                                            )
                                        })
                                        .unwrap_or_default();
                                    view! {
                                        <p class="cal-settings-hint">
                                            {format!("{summary} · {duration_label}{span}")}
                                        </p>
                                    }
                                }}
                            </Show>
                            <div class="cal-compose-datetime-grid">
                                <label class="cal-settings-field">
                                    <span class="cal-settings-label">{move || translate("calendar.compose.start")}</span>
                                    <input
                                        class="cal-settings-input"
                                        type="datetime-local"
                                        prop:value=move || {
                                            parse_naive(&start_at.get())
                                                .map(to_datetime_local_value)
                                                .unwrap_or_default()
                                        }
                                        on:change=move |ev| {
                                            let v = event_target_value(&ev);
                                            if let Some(dt) = from_datetime_local_value(&v) {
                                                set_start_at.set(format_naive(dt));
                                                if parse_naive(&end_at.get_untracked())
                                                    .is_some_and(|e| e <= dt)
                                                {
                                                    let mins = settings_ctx.read().get().default_duration_mins;
                                                    if let Some(end) = end_at_with_duration(&format_naive(dt), mins) {
                                                        set_end_at.set(end);
                                                    }
                                                }
                                            }
                                        }
                                    />
                                </label>
                                <label class="cal-settings-field">
                                    <span class="cal-settings-label">{move || translate("calendar.compose.end")}</span>
                                    <input
                                        class="cal-settings-input"
                                        type="datetime-local"
                                        prop:value=move || {
                                            parse_naive(&end_at.get())
                                                .map(to_datetime_local_value)
                                                .unwrap_or_default()
                                        }
                                        on:change=move |ev| {
                                            let v = event_target_value(&ev);
                                            if let Some(dt) = from_datetime_local_value(&v) {
                                                set_end_at.set(format_naive(dt));
                                            }
                                        }
                                    />
                                </label>
                            </div>
                            <label class="cal-settings-field">
                                <span class="cal-settings-label">{move || translate("calendar.compose.duration")}</span>
                                <div class="cal-settings-segment" role="group">
                                    {move || duration_chip_options().into_iter().map(|mins| {
                                        let active = move || duration_mins() == mins;
                                        let label = if mins >= 60 && mins % 60 == 0 {
                                            format!("{}h", mins / 60)
                                        } else {
                                            format!("{mins}m")
                                        };
                                        view! {
                                            <button
                                                type="button"
                                                class="cal-settings-segment-btn"
                                                class:cal-settings-segment-btn--active=active
                                                on:click=move |_| apply_duration(mins)
                                            >
                                                {label}
                                            </button>
                                        }
                                    }).collect_view()}
                                </div>
                            </label>
                        </div>
                    </div>

                    <div class="cal-settings-section">
                        <h3 class="cal-settings-section-title">{move || translate("calendar.compose.calendar")}</h3>
                        <div class="cal-settings-section-body">
                            <div class="cal-settings-segment cal-compose-cal-segment" role="listbox">
                                {move || {
                                    calendars.get().into_iter().map(|cal| {
                                        let id = cal.id.clone();
                                        let color = cal.color.clone();
                                        let id_sel = id.clone();
                                        let id_cls = id.clone();
                                        let id_click = id;
                                        view! {
                                            <button
                                                type="button"
                                                role="option"
                                                aria-selected=move || calendar_id.get() == id_sel
                                                class="cal-settings-segment-btn cal-compose-cal-seg"
                                                class:cal-settings-segment-btn--active=move || calendar_id.get() == id_cls
                                                on:click=move |_| set_calendar_id.set(id_click.clone())
                                            >
                                                <span
                                                    class="cal-compose-cal-dot"
                                                    style=format!("background: {color}")
                                                    aria-hidden="true"
                                                ></span>
                                                <span class="truncate">{cal.name}</span>
                                            </button>
                                        }
                                    }).collect_view()
                                }}
                            </div>
                        </div>
                    </div>

                    <div class="cal-settings-section">
                        <h3 class="cal-settings-section-title">{move || translate("calendar.context.location")}</h3>
                        <div class="cal-settings-section-body">
                            <label class="cal-settings-field">
                                <span class="cal-settings-label">{move || translate("calendar.context.location")}</span>
                                <input
                                    class="cal-settings-input"
                                    type="text"
                                    placeholder=move || translate("calendar.compose.location_placeholder")
                                    prop:value=move || location.get()
                                    on:input=move |ev| set_location.set(event_target_value(&ev))
                                />
                            </label>
                        </div>
                    </div>

                    <div class="cal-settings-section">
                        <h3 class="cal-settings-section-title">{move || translate("calendar.context.reminders")}</h3>
                        <div class="cal-settings-section-body">
                            <label class="cal-settings-field">
                                <span class="cal-settings-label">{move || translate("calendar.settings.default_reminder")}</span>
                                <div class="cal-settings-segment" role="group">
                                    {[0, 5, 15, 30, 60].into_iter().map(|mins| {
                                        let active = move || {
                                            parse_i32(&reminder_minutes.get()).unwrap_or(0) == mins
                                        };
                                        let label = if mins == 0 {
                                            "Off".to_string()
                                        } else if mins >= 60 {
                                            format!("{}h", mins / 60)
                                        } else {
                                            format!("{mins}m")
                                        };
                                        view! {
                                            <button
                                                type="button"
                                                class="cal-settings-segment-btn"
                                                class:cal-settings-segment-btn--active=active
                                                on:click=move |_| set_reminder_minutes.set(mins.to_string())
                                            >
                                                {label}
                                            </button>
                                        }
                                    }).collect_view()}
                                </div>
                            </label>
                        </div>
                    </div>

                    <div class="cal-settings-section">
                        <h3 class="cal-settings-section-title">{move || translate("calendar.compose.more_details")}</h3>
                        <div class="cal-settings-section-body">
                            <label class="cal-settings-field">
                                <span class="cal-settings-label">{move || translate("calendar.compose.notes")}</span>
                                <textarea
                                    class="cal-settings-input"
                                    rows="2"
                                    prop:value=move || notes.get()
                                    on:input=move |ev| set_notes.set(event_target_value(&ev))
                                />
                            </label>
                            <label class="cal-settings-field">
                                <span class="cal-settings-label">{move || translate("calendar.compose.description")}</span>
                                <textarea
                                    class="cal-settings-input"
                                    rows="2"
                                    prop:value=move || description.get()
                                    on:input=move |ev| set_description.set(event_target_value(&ev))
                                />
                            </label>
                            <p class="cal-settings-hint">{move || translate("calendar.compose.hint")}</p>
                        </div>
                    </div>
                </Show>

                <Show when=move || !is_compose() fallback=|| ()>
                <div class="cal-nc-context-section">
                    <p class="cal-nc-context-label">
                        {move || translate("calendar.context.time")}
                    </p>
                    <div class="cal-nc-context-row">
                        <input class="cal-nc-context-input cal-nc-context-input--grow" prop:value=move || start_at.get() on:input=move |ev| set_start_at.set(event_target_value(&ev)) />
                        <input class="cal-nc-context-input cal-nc-context-input--grow" prop:value=move || end_at.get() on:input=move |ev| set_end_at.set(event_target_value(&ev)) />
                    </div>
                </div>

                <div class="cal-nc-context-section">
                    <p class="cal-nc-context-label">
                        {move || translate("calendar.context.location")}
                    </p>
                    <input
                        class="cal-nc-context-input"
                        placeholder=move || translate("calendar.compose.location_placeholder")
                        prop:value=move || location.get()
                        on:input=move |ev| set_location.set(event_target_value(&ev))
                    />
                </div>
                {move || video_link.get().map(|url| view! {
                    <div class="cal-nc-context-section">
                        <p class="cal-nc-context-label">
                            {move || translate("calendar.context.video")}
                        </p>
                        <a class="cal-nc-join-btn" href=url.clone() target="_blank" rel="noopener noreferrer">
                            <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                                <path d="M8 5v14l11-7z"/>
                            </svg>
                            {move || translate("calendar.context.join")}
                        </a>
                    </div>
                })}
                <div class="cal-nc-context-section">
                    <p class="cal-nc-context-label">
                        {move || translate("calendar.context.guests")}
                    </p>
                    <div class="cal-nc-context-chips">
                        {move || {
                            let list = attendees.get();
                            if list.is_empty() {
                                view! {
                                    <span class="cal-nc-context-empty">
                                        {translate("calendar.context.no_guests")}
                                    </span>
                                }.into_any()
                            } else {
                                list.into_iter().map(|a| view! {
                                    <span class="cal-nc-guest-chip">
                                        <span
                                            class="cal-nc-guest-dot"
                                            style=move || format!("background:{}", accent_color())
                                        ></span>
                                        {a.email}
                                    </span>
                                }).collect_view().into_any()
                            }
                        }}
                    </div>
                    <div class="cal-nc-context-row">
                        <input
                            class="cal-nc-context-input cal-nc-context-input--grow"
                            type="email"
                            placeholder=move || translate("calendar.context.invite_placeholder")
                            prop:value=move || invite_email.get()
                            on:input=move |ev| set_invite_email.set(event_target_value(&ev))
                        />
                        <button
                            type="button"
                            class="cal-nc-btn cal-nc-btn--ghost"
                            disabled=move || loading.get() || loaded_id.get().is_none() || invite_email.get().trim().is_empty()
                            on:click=move |_| {
                                let Some(id) = loaded_id.get_untracked() else { return };
                                let email = invite_email.get_untracked();
                                if email.trim().is_empty() {
                                    return;
                                }
                                spawn_calendar(move |svc| async move {
                                    let body = InviteAttendeeRequest {
                                        email: email.trim().to_string(),
                                        max_uses: 1,
                                        expires_in_hours: 48,
                                    };
                                    match svc.event_invite_attendee(&id, &body).await {
                                        Ok(m) => {
                                            show_status(set_status, m.message);
                                            set_invite_email.set(String::new());
                                            if let Ok(list) = svc.event_attendees(&id).await {
                                                set_attendees.set(list);
                                            }
                                        }
                                        Err(e) => show_status(set_status, api_err(e)),
                                    }
                                });
                            }
                        >
                            {move || translate("calendar.context.invite_guest")}
                        </button>
                    </div>
                </div>

                <div class="cal-nc-context-section">
                    <p class="cal-nc-context-label">
                        {move || translate("calendar.context.reminders")}
                    </p>
                    <div class="cal-nc-context-list">
                        {move || {
                            let list = reminders.get();
                            if list.is_empty() {
                                view! {
                                    <span class="cal-nc-context-empty">
                                        {translate("calendar.context.no_reminders")}
                                    </span>
                                }.into_any()
                            } else {
                                list.into_iter().map(|r| {
                                    let rid = r.id.clone();
                                    let label = format!("{} min before", r.minutes_before);
                                    view! {
                                        <div class="cal-nc-context-list-row">
                                            <span>{label}</span>
                                            <button
                                                type="button"
                                                class="cal-nc-btn cal-nc-btn--ghost cal-nc-btn--compact cal-nc-btn--danger"
                                                on:click=move |_| {
                                                    let rid = rid.clone();
                                                    let event_id = loaded_id.get_untracked();
                                                    spawn_calendar(move |svc| async move {
                                                        match svc.reminder_delete(&rid).await {
                                                            Ok(_) => {
                                                                if let Some(eid) = event_id
                                                                    && let Ok(list) = svc.event_reminders(&eid).await
                                                                {
                                                                    set_reminders.set(list);
                                                                }
                                                            }
                                                            Err(e) => show_status(set_status, api_err(e)),
                                                        }
                                                    });
                                                }
                                            >
                                                "×"
                                            </button>
                                        </div>
                                    }
                                }).collect_view().into_any()
                            }
                        }}
                    </div>
                    <div class="cal-nc-context-row">
                        <input
                            class="cal-nc-context-input cal-nc-context-input--grow"
                            type="number"
                            min="1"
                            placeholder=move || translate("calendar.context.reminder_before")
                            prop:value=move || reminder_minutes.get()
                            on:input=move |ev| set_reminder_minutes.set(event_target_value(&ev))
                        />
                        <button
                            type="button"
                            class="cal-nc-btn cal-nc-btn--ghost"
                            disabled=move || loading.get() || loaded_id.get().is_none()
                            on:click=move |_| {
                                let Some(id) = loaded_id.get_untracked() else { return };
                                let Some(mins) = parse_i32(&reminder_minutes.get_untracked()) else {
                                    show_status(set_status, "Invalid minutes".to_string());
                                    return;
                                };
                                spawn_calendar(move |svc| async move {
                                    let body = CreateReminderRequest { minutes_before: mins };
                                    match svc.event_create_reminder(&id, &body).await {
                                        Ok(_) => {
                                            if let Ok(list) = svc.event_reminders(&id).await {
                                                set_reminders.set(list);
                                            }
                                        }
                                        Err(e) => show_status(set_status, api_err(e)),
                                    }
                                });
                            }
                        >
                            {move || translate("calendar.context.add_reminder")}
                        </button>
                    </div>
                </div>

                {move || linked_page.get().map(|url| {
                    let href = url.clone();
                    let label = url;
                    view! {
                        <div class="cal-nc-context-section">
                            <p class="cal-nc-context-label">
                                {move || translate("calendar.context.linked")}
                            </p>
                            <a
                                class="cal-nc-context-link"
                                href=href
                                target="_blank"
                                rel="noopener noreferrer"
                            >
                                {label}
                            </a>
                        </div>
                    }
                })}
                <div class="cal-nc-context-section">
                    <p class="cal-nc-context-label">{move || translate("calendar.compose.notes")}</p>
                    <textarea
                        class="cal-nc-context-input cal-nc-context-input--area"
                        rows="3"
                        prop:value=move || notes.get()
                        on:input=move |ev| set_notes.set(event_target_value(&ev))
                    />
                </div>

                <div class="cal-nc-context-section cal-nc-context-section--last">
                    <p class="cal-nc-context-label">{move || translate("calendar.compose.description")}</p>
                    <textarea
                        class="cal-nc-context-input cal-nc-context-input--area"
                        rows="3"
                        prop:value=move || description.get()
                        on:input=move |ev| set_description.set(event_target_value(&ev))
                    />
                </div>
                </Show>
            </div>

            {move || if is_compose() {
                view! {
                    <div class="cal-popup-panel-foot">
                        <button
                            type="button"
                            class="cal-nc-btn cal-nc-btn--ghost"
                            disabled=move || loading.get()
                            on:click=move |_| on_close.run(())
                        >
                            {move || translate("calendar.compose.cancel")}
                        </button>
                        <button
                            type="button"
                            class="cal-nc-btn cal-nc-btn--primary"
                            disabled=move || loading.get() || calendar_id.get().is_empty() || start_at.get().is_empty() || end_at.get().is_empty()
                            on:click=move |_| run_create()
                        >
                            {move || if loading.get() {
                                "…".to_string()
                            } else {
                                translate("calendar.compose.create")
                            }}
                        </button>
                    </div>
                }.into_any()
            } else {
                view! {
                    <div class="cal-popup-panel-foot">
                        <button
                            type="button"
                            class="cal-nc-btn cal-nc-btn--ghost"
                            disabled=move || loading.get() || loaded_id.get().is_none()
                            on:click=move |_| {
                                let Some(id) = loaded_id.get_untracked() else { return };
                                let filename = format!("event-{id}.ics");
                                spawn_calendar(move |svc| async move {
                                    match svc.event_export_ics(&id).await {
                                        Ok(ics) => download_text(&filename, &ics),
                                        Err(e) => show_status(set_status, api_err(e)),
                                    }
                                });
                            }
                        >
                            {move || translate("calendar.context.export_ics")}
                        </button>
                        <button
                            type="button"
                            class="cal-nc-btn cal-nc-btn--primary"
                            disabled=move || loading.get() || loaded_id.get().is_none()
                            on:click=move |_| {
                                let Some(id) = loaded_id.get_untracked() else { return };
                                spawn_calendar(move |svc| async move {
                                    set_loading.set(true);
                                    let body = UpdateEventRequest {
                                        title: Some(title.get_untracked()),
                                        description: opt_string(&description.get_untracked()),
                                        location: opt_string(&location.get_untracked()),
                                        color: None,
                                        notes: opt_string(&notes.get_untracked()),
                                        start_at: Some(start_at.get_untracked()),
                                        end_at: Some(end_at.get_untracked()),
                                        is_all_day: None,
                                        timezone: Some(timezone.get_untracked()),
                                    };
                                    match svc.event_update(&id, &body).await {
                                        Ok(e) => {
                                            set_video_link.set(detect_video_link(&e));
                                            set_linked_page.set(detect_linked_page(&e));
                                            show_status(set_status, translate("calendar.drawer.saved"));
                                            on_updated.run(e);
                                        }
                                        Err(e) => show_status(set_status, api_err(e)),
                                    }
                                    set_loading.set(false);
                                });
                            }
                        >
                            {move || translate("calendar.drawer.save")}
                        </button>
                        <button
                            type="button"
                            class="cal-nc-btn cal-nc-btn--ghost cal-nc-btn--danger"
                            disabled=move || loading.get() || loaded_id.get().is_none()
                            on:click=move |_| {
                                let Some(id) = loaded_id.get_untracked() else { return };
                                let confirmed = web_sys::window()
                                    .and_then(|w| {
                                        w.confirm_with_message(&translate("calendar.drawer.delete_confirm")).ok()
                                    })
                                    .unwrap_or(false);
                                if !confirmed {
                                    return;
                                }
                                spawn_calendar(move |svc| async move {
                                    set_loading.set(true);
                                    match svc.event_delete(&id).await {
                                        Ok(_) => {
                                            on_deleted.run(());
                                            on_close.run(());
                                        }
                                        Err(e) => show_status(set_status, api_err(e)),
                                    }
                                    set_loading.set(false);
                                });
                            }
                        >
                            {move || translate("calendar.drawer.delete")}
                        </button>
                    </div>
                }.into_any()
            }}
        </aside>
    }
}
