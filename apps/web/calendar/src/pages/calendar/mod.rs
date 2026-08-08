mod account_section;
mod canvas;
mod command_palette;
mod context_panel;
mod day_header_row;
mod forms;

mod keyboard;
mod luna;
mod merge;
mod mock_store;
mod next_meeting;
mod notion_colors;
mod overlap;
mod overlay;
mod panels;
mod rail;
mod realtime;
mod service;
mod settings;
mod settings_panel;
mod settings_sync;
mod styles;
mod time;
mod timeline_view;
mod toast_layer;
mod top_bar;
mod view_state;

use std::collections::HashMap;

use chrono::{Datelike, Duration, NaiveDate};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::use_query_map;

use self::canvas::CalendarCanvas;
use self::command_palette::{CommandAction, CommandBar};
use self::context_panel::ContextDock;
use self::keyboard::{CalendarKeyboard, KeyboardHandlers};
use self::luna::next_free_slot;
use self::merge::merge_events;
use self::overlay::{CalOverlay, OverlayState, SharedOverlayBackdrop};
use self::panels::CalendarToolsPanel;
use self::rail::CalendarRail;
use self::realtime::{CalendarRealtime, mount_calendar_realtime};
use self::service::{CalendarServiceCtx, spawn_calendar};
use self::settings::{SettingsCtx, week_start_of};
use self::settings_panel::SettingsPanel;
use self::styles::NOTION_CALENDAR_STYLES;
use self::time::GridRange;
use self::time::{
    day_index_in_range, days_in_month, default_event_range, format_display_date, format_naive,
    minutes_per_day, minutes_within_day, month_fetch_range, month_title, parse_naive,
    range_for_days, range_title_with_format, slot_to_datetime, snap_within_day, today_naive,
};
use self::toast_layer::{ToastBus, ToastLayer};
use self::top_bar::TopBar;
use self::view_state::{
    CalViewMode, DateRangeFilter, EventComposeDraft, GoPrefix, NlCommandPreview,
};
use crate::api::{
    ApiClient, ApiError, CalendarAiAssistRequest, CalendarResponse, CreateCalendarRequest,
    CreateShareLinkRequest, EventResponse, MemberRole, ProductUserStatus, UpdateEventRequest,
    UserProductsResponse,
};
use crate::auth_session::AuthSession;
use crate::i18n::{main_app_href, set_document_title, translate};
use crate::oauth;
use crate::soft_load::{await_min_skeleton, loading_started};

const CALENDAR_SHELL: &str = "cal-nc-page";
const CALENDAR_SHELL_GATES: &str = "w-full flex-1 overflow-y-auto";

#[component]
fn NotionCalendarStyles() -> impl IntoView {
    view! { <style>{NOTION_CALENDAR_STYLES}</style> }
}

#[component]
pub fn CalendarPage() -> impl IntoView {
    let api = expect_context::<ApiClient>();
    let session = AuthSession::use_ctx();
    let query = use_query_map();
    let is_demo = Memo::new(move |_| query.get().get("mock").as_deref() == Some("1"));
    let _cal_ctx = CalendarServiceCtx::provide(api.clone(), is_demo);

    let (gate_loading, set_gate_loading) = signal(true);
    let (product_enabled, set_product_enabled) = signal(false);
    let (provisioning, set_provisioning) = signal(false);
    let provision_attempted = StoredValue::new(false);
    let (calendars, set_calendars) = signal::<Vec<CalendarResponse>>(Vec::new());
    let (calendar_order, set_calendar_order) = signal::<Vec<String>>(Vec::new());
    let (visible_calendars, set_visible_calendars) = signal::<Vec<String>>(Vec::new());
    let (events, set_events) = signal::<Vec<EventResponse>>(Vec::new());
    let (page_loading, set_page_loading) = signal(true);
    let (page_error, set_page_error) = signal(false);
    let (page_error_detail, set_page_error_detail) = signal(String::new());
    let (range_start, set_range_start) = signal(today_naive());
    let (num_days, set_num_days) = signal(7i32);
    let (view_mode, set_view_mode) = signal(CalViewMode::Week);
    let (reload, set_reload) = signal(0u32);
    let (events_tick, set_events_tick) = signal(0u32);
    let (events_fetch_gen, set_events_fetch_gen) = signal(0u32);
    let (selected_event_ids, set_selected_event_ids) = signal::<Vec<String>>(Vec::new());
    let (selected_event_id, set_selected_event_id) = signal::<Option<String>>(None);
    let (compose_draft, set_compose_draft) = signal::<Option<EventComposeDraft>>(None);
    let (selected_slot, set_selected_slot) = signal::<Option<(i32, i32)>>(None);
    let (go_prefix, set_go_prefix) = signal(GoPrefix::None);
    let (vim_mode, _set_vim_mode) = signal(false);
    let sidebar_open = RwSignal::new(false);
    let settings_open = RwSignal::new(false);
    let tools_open = RwSignal::new(false);
    let event_panel_open = RwSignal::new(false);
    let (command_open, set_command_open) = signal(false);
    let (focus_mode, set_focus_mode) = signal(false);
    let (ai_busy, set_ai_busy) = signal(false);
    let (ai_reply, set_ai_reply) = signal::<Option<String>>(None);
    let settings_ctx = SettingsCtx::provide();
    let toast_bus = ToastBus::provide();
    let realtime = CalendarRealtime::provide();
    mount_calendar_realtime(
        realtime,
        visible_calendars,
        is_demo,
        session.logged_in.read_only(),
    );

    // Soft-reload events when remote collaborators change a calendar (no extra toast UI).
    Effect::new(move |_| {
        let tick = realtime.remote_tick.get();
        if tick == 0 {
            return;
        }
        set_events_tick.update(|n| *n = n.wrapping_add(1));
    });

    Effect::new(move |_| {
        set_selected_event_id.set(selected_event_ids.get().first().cloned());
    });

    Effect::new(move |_| {
        let open = compose_draft.get().is_some() || selected_event_ids.get().len() == 1;
        event_panel_open.set(open);
    });

    let overlay = OverlayState::provide(sidebar_open, settings_open, tools_open, event_panel_open);

    let close_event_panel = move || {
        set_selected_event_ids.set(Vec::new());
        set_compose_draft.set(None);
    };

    // Panel scrim only — command palette has its own backdrop (avoid double dim / stuck layer).
    let overlay_open = Signal::derive(move || overlay.any_open());

    let close_top_overlay = move || {
        if command_open.get_untracked() {
            set_command_open.set(false);
            return;
        }
        match overlay.active() {
            CalOverlay::Event => close_event_panel(),
            _ => overlay.close_topmost(),
        }
    };

    Effect::new(move |_| {
        let list = calendars.get();
        set_calendar_order.update(|order| {
            let ids: Vec<_> = list.iter().map(|c| c.id.clone()).collect();
            order.retain(|id| ids.contains(id));
            for id in ids {
                if !order.contains(&id) {
                    order.push(id);
                }
            }
        });
    });

    let primary_calendar_id = Signal::derive(move || {
        let order = calendar_order.get();
        let visible = visible_calendars.get();
        order
            .iter()
            .find(|id| visible.contains(id))
            .cloned()
            .or_else(|| visible.first().cloned())
    });

    let calendar_colors = Signal::derive(move || {
        calendars
            .get()
            .iter()
            .map(|c| (c.id.clone(), c.color.clone()))
            .collect::<HashMap<_, _>>()
    });

    // Product + auth gate (skipped in demo mode); hydrate account settings from `/me`.
    Effect::new({
        let base_api = api.clone();
        move |_| {
            if is_demo.get() {
                set_gate_loading.set(false);
                set_product_enabled.set(true);
                return;
            }
            if session.checking.get() {
                return;
            }
            if !session.logged_in.get() {
                set_gate_loading.set(false);
                set_product_enabled.set(false);
                return;
            }
            set_gate_loading.set(true);
            let api = api_with_session(&base_api);
            spawn_local(async move {
                // Prefer dedicated settings endpoint; fall back to `/me.settings`.
                match api.me_settings().await {
                    Ok(s) => settings_ctx.apply_server_settings(&s),
                    Err(_) => {
                        if let Ok(me) = api.me().await {
                            settings_ctx.apply_server_settings(&me.settings);
                        }
                    }
                }
                match api.my_products().await {
                    Ok(r) => set_product_enabled.set(product_calendar_enabled(&r)),
                    Err(e) => {
                        toast_bus.error(format!("{e}"));
                        set_product_enabled.set(false);
                    }
                }
                set_gate_loading.set(false);
            });
        }
    });

    // Load calendars
    Effect::new({
        let cal_ctx = _cal_ctx;
        move |_| {
            let _ = reload.get();
            let demo = is_demo.get();
            if !demo && (!session.logged_in.get() || !product_enabled.get()) {
                set_page_loading.set(false);
                return;
            }
            let svc = cal_ctx.get();
            let first_load = calendars.get_untracked().is_empty();
            if first_load {
                set_page_loading.set(true);
            }
            set_page_error.set(false);
            set_page_error_detail.set(String::new());
            let started = loading_started();
            spawn_local(async move {
                match svc.calendar_list(None).await {
                    Ok(mut list) => {
                        if list.is_empty() && !demo && !provision_attempted.get_value() {
                            provision_attempted.set_value(true);
                            set_provisioning.set(true);
                            let body = default_calendar_request();
                            match svc.calendar_create(&body).await {
                                Ok(cal) => {
                                    list.push(cal.clone());
                                    set_visible_calendars.set(vec![cal.id]);
                                }
                                Err(e) => {
                                    set_page_error_detail.set(api_error_message(&e));
                                    toast_bus.error(format!("{e}"));
                                }
                            }
                            set_provisioning.set(false);
                        } else if visible_calendars.get_untracked().is_empty() {
                            set_visible_calendars.set(list.iter().map(|c| c.id.clone()).collect());
                        }
                        set_calendars.set(list);
                    }
                    Err(e) => {
                        set_page_error.set(true);
                        set_page_error_detail.set(api_error_message(&e));
                        toast_bus.error(format!("{e}"));
                    }
                }
                await_min_skeleton(started).await;
                set_page_loading.set(false);
            });
        }
    });

    // Keep week column count in sync when weekend visibility changes.
    Effect::new(move |_| {
        let prefs = settings_ctx.get();
        if view_mode.get() != CalViewMode::Week {
            return;
        }
        let max = if prefs.show_weekends {
            7.min(mobile_max_days())
        } else {
            5.min(mobile_max_days())
        };
        if num_days.get_untracked() != max {
            set_num_days.set(max);
        }
        set_range_start.update(|d| {
            *d = week_start_of(*d, prefs.week_starts_monday);
        });
    });

    // Reload merged events when range, visibility, or view changes (debounced)
    Effect::new({
        let cal_ctx = _cal_ctx;
        move |_| {
            let range = range_start.get();
            let mode = view_mode.get();
            let prefs = settings_ctx.get();
            let days = effective_days(mode, num_days.get(), range, &prefs);
            let visible = visible_calendars.get();
            let demo = is_demo.get();
            let _ = events_tick.get();
            if visible.is_empty() || !product_enabled.get() || (!demo && !session.logged_in.get()) {
                return;
            }
            set_events_fetch_gen.update(|g| *g += 1);
            let fetch_gen = events_fetch_gen.get_untracked();
            let svc = cal_ctx.get();
            let (start, end) = if mode == CalViewMode::Month {
                let month_first = NaiveDate::from_ymd_opt(range.year(), range.month(), 1).unwrap();
                month_fetch_range(month_first, prefs.week_starts_monday)
            } else {
                let range_filter = DateRangeFilter::from_view(range, days);
                range_for_days(range_filter.start, days)
            };
            spawn_local(async move {
                gloo_timers::future::TimeoutFuture::new(180).await;
                if events_fetch_gen.get_untracked() != fetch_gen {
                    return;
                }
                let mut all = Vec::new();
                for id in visible {
                    if let Ok(evts) = svc.calendar_events(&id, &start, &end, None).await {
                        all.extend(evts);
                    }
                }
                set_events.set(merge_events(all));
            });
        }
    });

    let create_calendar = Callback::new(move |_: ()| {
        set_provisioning.set(true);
        set_page_error.set(false);
        set_page_error_detail.set(String::new());
        spawn_calendar(move |svc| async move {
            let body = default_calendar_request();
            match svc.calendar_create(&body).await {
                Ok(cal) => {
                    set_calendars.update(|list| {
                        if !list.iter().any(|c| c.id == cal.id) {
                            list.push(cal.clone());
                        }
                    });
                    set_visible_calendars.update(|list| {
                        if !list.iter().any(|id| id == &cal.id) {
                            list.push(cal.id.clone());
                        }
                    });
                    set_page_error.set(false);
                    set_page_error_detail.set(String::new());
                    toast_bus.success(format!("Created calendar “{}”", cal.name));
                }
                Err(e) => {
                    let msg = api_error_message(&e);
                    set_page_error_detail.set(msg.clone());
                    toast_bus.error(format!("{} {}", translate("calendar.create_failed"), msg));
                }
            }
            set_provisioning.set(false);
        });
    });

    let retry_load = Callback::new(move |_: ()| {
        provision_attempted.set_value(false);
        set_page_error.set(false);
        set_page_error_detail.set(String::new());
        set_reload.update(|n| *n += 1);
    });

    Effect::new(move |_| {
        // Only re-run when locale changes — never touch network / event reload.
        let page_title = translate("calendar.title");
        set_document_title(&format!("{page_title} | Nexxupp"));
    });

    let open_compose =
        move |start: chrono::NaiveDateTime, end: chrono::NaiveDateTime, title: Option<String>| {
            let Some(cal_id) = primary_calendar_id.get_untracked() else {
                toast_bus.show(translate("calendar.no_visible_calendar"));
                return;
            };
            let prefs = settings_ctx.get();
            settings_open.set(false);
            tools_open.set(false);
            set_command_open.set(false);
            sidebar_open.set(false);
            set_selected_event_ids.set(Vec::new());
            set_selected_slot.set(None);
            set_compose_draft.set(Some(EventComposeDraft {
                start_at: format_naive(start),
                end_at: format_naive(end),
                timezone: prefs.timezone,
                calendar_id: cal_id,
                title,
            }));
        };

    let open_command = Callback::new(move |_: ()| {
        close_event_panel();
        overlay.close_all();
        set_ai_reply.set(None);
        set_ai_busy.set(false);
        set_command_open.set(true);
    });

    let apply_nl = Callback::new(move |preview: NlCommandPreview| {
        let range = range_start.get_untracked();
        let summary = preview.summary.to_lowercase();
        if summary.contains("deep work") || summary.contains("block") {
            let start = range.and_hms_opt(13, 0, 0).unwrap();
            let end = start + Duration::hours(2);
            open_compose(start, end, Some("Deep work".to_string()));
        } else if summary.contains("tomorrow") {
            move_events_by_days(&preview.event_ids, 1, set_events, toast_bus);
        } else if summary.contains("friday") && summary.contains("monday") {
            move_events_by_days(&preview.event_ids, 3, set_events, toast_bus);
        } else {
            toast_bus.show(preview.summary);
        }
        set_command_open.set(false);
    });

    let run_ai_query = Callback::new(move |query: String| {
        let Some(cal_id) = primary_calendar_id.get_untracked() else {
            toast_bus.show(translate("calendar.no_visible_calendar"));
            return;
        };
        set_ai_busy.set(true);
        set_ai_reply.set(None);
        let prefs = settings_ctx.get();
        let range = range_start.get_untracked();
        let days = effective_days(
            view_mode.get_untracked(),
            num_days.get_untracked(),
            range,
            &prefs,
        );
        let (ctx_start, ctx_end) = range_for_days(range, days);
        let bus = toast_bus;
        spawn_calendar(move |svc| async move {
            let body = CalendarAiAssistRequest {
                message: query,
                timezone: Some(prefs.timezone),
                context_start: Some(ctx_start),
                context_end: Some(ctx_end),
            };
            match svc.calendar_ai_assist(&cal_id, &body).await {
                Ok(r) => {
                    set_ai_reply.set(Some(r.reply.clone()));
                    set_ai_busy.set(false);
                    if !r.actions_executed.is_empty() {
                        bus.success(r.reply);
                        set_reload.update(|n| *n += 1);
                        set_command_open.set(false);
                    }
                }
                Err(e) => {
                    set_ai_busy.set(false);
                    bus.show(format!("{e}"));
                }
            }
        });
    });

    let create_event = Callback::new(move |_: ()| {
        let range = range_start.get_untracked();
        let days = effective_days(
            view_mode.get_untracked(),
            num_days.get_untracked(),
            range,
            &settings_ctx.get(),
        );
        let dur = settings_ctx.get().default_duration_mins as i64;
        let (start, end) = if let Some((day_idx, minutes)) = selected_slot.get_untracked() {
            let slot_start = slot_to_datetime(range, day_idx * minutes_per_day() + minutes, days);
            let slot_end = slot_start + Duration::minutes(dur);
            (slot_start, slot_end)
        } else {
            let (s, _) = default_event_range(range);
            (s, s + Duration::minutes(dur))
        };
        open_compose(start, end, None);
    });

    let compose_at_range = move |selection: GridRange| {
        let range = range_start.get_untracked();
        let days = effective_days(
            view_mode.get_untracked(),
            num_days.get_untracked(),
            range,
            &settings_ctx.get(),
        );
        let (start, end) = selection.to_datetimes(range, days);
        open_compose(start, end, None);
    };

    let shift_range = move |delta: i32| {
        set_range_start.update(|d| {
            if view_mode.get_untracked() == CalViewMode::Month {
                let mut y = d.year();
                let mut m = d.month() as i32 + delta;
                while m > 12 {
                    m -= 12;
                    y += 1;
                }
                while m < 1 {
                    m += 12;
                    y -= 1;
                }
                *d = NaiveDate::from_ymd_opt(y, m as u32, 1).unwrap();
            } else {
                *d += Duration::days(delta as i64);
            }
        });
    };

    let go_today = move || {
        let today = today_naive();
        let prefs = settings_ctx.get();
        set_range_start.set(today);
        if view_mode.get_untracked() == CalViewMode::Week {
            set_range_start.set(week_start_of(today, prefs.week_starts_monday));
        } else if view_mode.get_untracked() == CalViewMode::Month {
            let today = today_naive();
            set_range_start.set(NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap());
        }
        close_event_panel();
        set_selected_slot.set(None);
    };

    let toggle_focus = Callback::new(move |_: ()| {
        set_focus_mode.update(|f| *f = !*f);
        toast_bus.show(if focus_mode.get_untracked() {
            translate("calendar.focus.on")
        } else {
            translate("calendar.focus.off")
        });
    });

    let open_settings = Callback::new(move |_: ()| {
        close_event_panel();
        set_command_open.set(false);
        overlay.open_only(CalOverlay::Settings);
    });

    let open_tools = Callback::new(move |_: ()| {
        close_event_panel();
        set_command_open.set(false);
        overlay.open_only(CalOverlay::Tools);
    });

    let create_share_link = Callback::new(move |_: ()| {
        let Some(cal_id) = primary_calendar_id.get_untracked() else {
            toast_bus.show(translate("calendar.no_visible_calendar"));
            return;
        };
        let bus = toast_bus;
        spawn_calendar(move |svc| async move {
            let body = CreateShareLinkRequest {
                permission: MemberRole::Viewer,
                max_uses: 50,
                expires_in_hours: Some(168),
            };
            match svc.calendar_create_share_link(&cal_id, &body).await {
                Ok(link) => {
                    let href = main_app_href(&format!("/calendar?share={}", link.token));
                    let url = web_sys::window()
                        .and_then(|w| w.location().origin().ok())
                        .map(|origin| format!("{origin}{href}"))
                        .unwrap_or(href);
                    let url_for_toast = url.clone();
                    copy_to_clipboard(&url, move || {
                        bus.success(format!(
                            "{} {}",
                            translate("calendar.share.copied"),
                            url_for_toast
                        ));
                    });
                }
                Err(e) => bus.show(format!("{e}")),
            }
        });
    });

    let go_next_free = move || {
        let evts = events.get_untracked();
        let Some(start_str) = next_free_slot(&evts) else {
            toast_bus.show(translate("calendar.go.no_free"));
            return;
        };
        let Some(dt) = parse_naive(&start_str) else {
            return;
        };
        let prefs = settings_ctx.get();
        let mode = view_mode.get_untracked();
        let view_start = match mode {
            CalViewMode::Week => week_start_of(dt.date(), prefs.week_starts_monday),
            CalViewMode::Month => {
                NaiveDate::from_ymd_opt(dt.date().year(), dt.date().month(), 1).unwrap()
            }
            CalViewMode::Day => dt.date(),
        };
        set_range_start.set(view_start);
        let days = effective_days(mode, num_days.get_untracked(), view_start, &prefs);
        let day_idx = day_index_in_range(view_start, dt, days).unwrap_or(0);
        let minutes = snap_within_day(minutes_within_day(dt).max(0));
        set_selected_slot.set(Some((day_idx, minutes)));
        set_selected_event_ids.set(Vec::new());
        toast_bus.show(translate("calendar.go.next_free"));
    };

    let go_conflict = move || {
        let evts = events.get_untracked();
        let Some((id, day)) = first_conflicting_event(&evts) else {
            toast_bus.show(translate("calendar.go.no_conflict"));
            return;
        };
        let prefs = settings_ctx.get();
        let mode = view_mode.get_untracked();
        let view_start = match mode {
            CalViewMode::Week => week_start_of(day, prefs.week_starts_monday),
            CalViewMode::Month => NaiveDate::from_ymd_opt(day.year(), day.month(), 1).unwrap(),
            CalViewMode::Day => day,
        };
        set_range_start.set(view_start);
        set_selected_event_ids.set(vec![id]);
        set_selected_slot.set(None);
        set_compose_draft.set(None);
        toast_bus.show(translate("calendar.go.conflict"));
    };

    let nav_prev = Callback::new(move |_: ()| {
        close_event_panel();
        set_selected_slot.set(None);
        let prefs = settings_ctx.get();
        let range = range_start.get_untracked();
        shift_range(-effective_days(
            view_mode.get_untracked(),
            num_days.get_untracked(),
            range,
            &prefs,
        ));
    });

    let nav_next = Callback::new(move |_: ()| {
        close_event_panel();
        set_selected_slot.set(None);
        let prefs = settings_ctx.get();
        let range = range_start.get_untracked();
        shift_range(effective_days(
            view_mode.get_untracked(),
            num_days.get_untracked(),
            range,
            &prefs,
        ));
    });

    let open_sidebar = Callback::new(move |_: ()| {
        close_event_panel();
        overlay.open_only(CalOverlay::Sidebar);
    });

    let toggle_conflict = Callback::new(move |_: ()| {
        settings_ctx.update(|s| s.conflict_aware = !s.conflict_aware);
        toast_bus.show(if settings_ctx.get().conflict_aware {
            translate("calendar.conflict.on")
        } else {
            translate("calendar.conflict.off")
        });
    });

    let command_actions = vec![
        CommandAction {
            label_key: "calendar.new_event",
            shortcut: "N",
            run: create_event,
        },
        CommandAction {
            label_key: "calendar.today",
            shortcut: "T",
            run: Callback::new(move |_: ()| go_today()),
        },
        CommandAction {
            label_key: "calendar.prev_week",
            shortcut: "←",
            run: nav_prev,
        },
        CommandAction {
            label_key: "calendar.next_week",
            shortcut: "→",
            run: nav_next,
        },
        CommandAction {
            label_key: "calendar.view.day",
            shortcut: "D",
            run: Callback::new(move |_: ()| set_view_mode.set(CalViewMode::Day)),
        },
        CommandAction {
            label_key: "calendar.view.week",
            shortcut: "W",
            run: Callback::new(move |_: ()| set_view_mode.set(CalViewMode::Week)),
        },
        CommandAction {
            label_key: "calendar.view.month",
            shortcut: "M",
            run: Callback::new(move |_: ()| set_view_mode.set(CalViewMode::Month)),
        },
        CommandAction {
            label_key: "calendar.command.focus",
            shortcut: "F",
            run: toggle_focus,
        },
        CommandAction {
            label_key: "calendar.sidebar.toggle",
            shortcut: "",
            run: open_sidebar,
        },
        CommandAction {
            label_key: "calendar.command.settings",
            shortcut: "",
            run: open_settings,
        },
        CommandAction {
            label_key: "calendar.command.tools",
            shortcut: "",
            run: open_tools,
        },
        CommandAction {
            label_key: "calendar.command.share",
            shortcut: "S",
            run: create_share_link,
        },
        CommandAction {
            label_key: "calendar.conflict.toggle",
            shortcut: "B",
            run: toggle_conflict,
        },
        CommandAction {
            label_key: "calendar.command.next_free",
            shortcut: "G N",
            run: Callback::new(move |_: ()| go_next_free()),
        },
        CommandAction {
            label_key: "calendar.command.go_conflict",
            shortcut: "G C",
            run: Callback::new(move |_: ()| go_conflict()),
        },
    ];

    let display_days = Signal::derive(move || {
        effective_days(
            view_mode.get(),
            num_days.get(),
            range_start.get(),
            &settings_ctx.get(),
        )
    });

    let range_title_signal = Signal::derive(move || {
        if view_mode.get() == CalViewMode::Month {
            month_title(range_start.get())
        } else {
            // Track settings so date_format changes refresh the title.
            let fmt = settings_ctx.read().get().date_format;
            range_title_with_format(range_start.get(), display_days.get(), &fmt)
        }
    });

    let today_label = Signal::derive(move || {
        let today = today_naive();
        let start = range_start.get();
        let days = effective_days(view_mode.get(), num_days.get(), start, &settings_ctx.get());
        let in_range = if view_mode.get() == CalViewMode::Month {
            today.month() == start.month() && today.year() == start.year()
        } else {
            let end = start + Duration::days((days - 1) as i64);
            today >= start && today <= end
        };
        if in_range {
            translate("calendar.today")
        } else {
            let fmt = settings_ctx.read().get().date_format;
            format_display_date(today, &fmt)
        }
    });

    let shift_delta = Signal::derive(move || match view_mode.get() {
        CalViewMode::Month => 1,
        _ => display_days.get(),
    });

    let calendars_hidden = Signal::derive(move || visible_calendars.get().is_empty());

    let keyboard_enabled = Signal::derive(move || {
        product_enabled.get() && (is_demo.get() || session.logged_in.get()) && !page_loading.get()
    });

    let shell_class = Signal::derive(move || {
        // Theme / motion only. Language uses update_untracked so this does not
        // re-run on locale change (that was freezing the whole calendar).
        let _ = settings_ctx.read().get();
        let mut classes = vec![
            "cal-nc", "w-full", "h-full", "flex-1", "min-h-0", "flex", "flex-col",
        ];
        let theme = settings_ctx.theme_class();
        if !theme.is_empty() {
            classes.push(theme);
        }
        let motion = settings_ctx.motion_class();
        if !motion.is_empty() {
            classes.push(motion);
        }
        classes.join(" ")
    });

    view! {
        <section class=shell_class>
            <NotionCalendarStyles />
            <div class=Signal::derive(move || {
                let full_app = is_demo.get()
                    || (session.logged_in.get()
                        && product_enabled.get()
                        && !page_loading.get()
                        && !page_error.get()
                        && !calendars.get().is_empty());
                if full_app { CALENDAR_SHELL } else { CALENDAR_SHELL_GATES }
            })>
                {move || if is_demo.get() {
                    view! {
                        <div class="cal-demo-banner">
                            <span class="cal-demo-badge">"Demo mode"</span>
                            <span>"All calendar data is stored in your browser — no backend required."</span>
                        </div>
                    }.into_any()
                } else {
                    ().into_any()
                }}
                {move || if !is_demo.get() && (session.checking.get() || gate_loading.get()) {
                    view! {
                        <crate::components::AuthSplitShell active_step=1>
                            <div class="auth-skeleton">
                                <span class="auth-skeleton-mark"></span>
                                <span class="auth-skeleton-line" style="width:56%"></span>
                                <span class="auth-skeleton-line" style="width:92%"></span>
                                <span class="auth-skeleton-line" style="width:74%"></span>
                                <span class="auth-skeleton-line" style="width:100%; height:50px; border-radius:999px; margin-top:10px;"></span>
                            </div>
                        </crate::components::AuthSplitShell>
                    }.into_any()
                } else if !is_demo.get() && !session.logged_in.get() {
                    view! {
                        <OAuthGatePanel
                            title_key="calendar.gate.auth_title"
                            body_key="calendar.gate.auth_body"
                            action_key="calendar.gate.login"
                        />
                    }.into_any()
                } else if !is_demo.get() && !product_enabled.get() {
                    view! {
                        <LinkGatePanel
                            title_key="calendar.gate.product_title"
                            body_key="calendar.gate.product_body"
                            action_key="calendar.gate.enable"
                            action_href=move || main_app_href("/enable")
                        />
                    }.into_any()
                } else if page_loading.get() {
                    view! {
                        <div class="animate-pulse h-96 rounded-2xl bg-line/25"></div>
                    }.into_any()
                } else if page_error.get() || calendars.get().is_empty() {
                    view! {
                        <CalendarSetupPanel
                            page_error=page_error
                            error_detail=page_error_detail
                            provisioning=provisioning
                            on_retry=retry_load
                            on_create_calendar=create_calendar
                        />
                    }.into_any()
                } else {
                    view! {
                        <div class="cal-nc-shell relative">
                            <ToastLayer />
                            <SharedOverlayBackdrop
                                open=overlay_open
                                on_close=Callback::new(move |_: ()| close_top_overlay())
                            />

                            <CommandBar
                                open=command_open
                                events=events
                                on_close=Callback::new(move |_: ()| set_command_open.set(false))
                                on_apply_nl=apply_nl
                                on_ai_query=run_ai_query
                                ai_busy=ai_busy
                                ai_reply=ai_reply
                                actions=command_actions.clone()
                            />

                            <div class="cal-nc-main">
                                <div class="cal-nc-chrome">
                                 <TopBar
                                    session=session
                                    range_title=range_title_signal
                                    today_label=today_label
                                    view_mode=view_mode
                                    num_days=num_days.into()
                                    shift_delta=shift_delta
                                    sidebar_open=sidebar_open.read_only()
                                    settings_open=settings_open.read_only()
                                    tools_open=tools_open.read_only()
                                    overlay_open=overlay_open
                                    on_shift_range=Callback::new(shift_range)
                                    on_go_today=Callback::new(move |_: ()| go_today())
                                    on_set_view=Callback::new(move |mode| {
                                        set_view_mode.set(mode);
                                        match mode {
                                            CalViewMode::Day => set_num_days.set(1),
                                            CalViewMode::Week => {
                                                let prefs = settings_ctx.get();
                                                let max = if prefs.show_weekends {
                                                    7.min(mobile_max_days())
                                                } else {
                                                    5.min(mobile_max_days())
                                                };
                                                set_num_days.set(max);
                                                set_range_start.set(week_start_of(
                                                    range_start.get_untracked(),
                                                    prefs.week_starts_monday,
                                                ));
                                            }
                                            CalViewMode::Month => {
                                                let r = range_start.get_untracked();
                                                set_range_start.set(
                                                    NaiveDate::from_ymd_opt(r.year(), r.month(), 1).unwrap(),
                                                );
                                            }
                                        }
                                    })
                                    on_set_week_days=Callback::new(move |days| {
                                        set_view_mode.set(CalViewMode::Week);
                                        set_num_days.set(days);
                                        let prefs = settings_ctx.get();
                                        set_range_start.set(week_start_of(
                                            range_start.get_untracked(),
                                            prefs.week_starts_monday,
                                        ));
                                    })
                                    on_create_event=create_event
                                    on_open_command=open_command
                                    on_toggle_sidebar=Callback::new(move |_: ()| {
                                        if sidebar_open.get_untracked() {
                                            sidebar_open.set(false);
                                        } else {
                                            close_event_panel();
                                            overlay.open_only(CalOverlay::Sidebar);
                                        }
                                    })
                                    on_toggle_settings=Callback::new(move |_: ()| {
                                        if settings_open.get_untracked() {
                                            settings_open.set(false);
                                        } else {
                                            close_event_panel();
                                            overlay.open_only(CalOverlay::Settings);
                                        }
                                    })
                                    on_toggle_tools=Callback::new(move |_: ()| {
                                        if tools_open.get_untracked() {
                                            tools_open.set(false);
                                        } else {
                                            close_event_panel();
                                            overlay.open_only(CalOverlay::Tools);
                                        }
                                    })
                                />

                                <Show when=move || calendars_hidden.get()>
                                    <div class="cal-nc-alert-bar" role="status">
                                        <p class="cal-nc-alert-bar-text">
                                            {move || translate("calendar.no_visible_calendar")}
                                        </p>
                                        <button
                                            type="button"
                                            class="cal-nc-btn cal-nc-btn--ghost cal-nc-alert-bar-btn"
                                            on:click=move |_| {
                                                close_event_panel();
                                                overlay.open_only(CalOverlay::Sidebar);
                                            }
                                        >
                                            {move || translate("calendar.sidebar.toggle")}
                                        </button>
                                    </div>
                                </Show>
                                </div>

                                <div class="cal-nc-body">
                                    <CalendarCanvas
                                        view_mode=view_mode
                                        range_start=range_start
                                        num_days=display_days
                                        events=events
                                        calendar_colors=calendar_colors
                                        selected_event_ids=selected_event_ids
                                        selected_slot=selected_slot
                                        focus_mode=focus_mode
                                        on_slot_select=Callback::new(move |slot| {
                                            set_selected_slot.set(Some(slot));
                                            set_selected_event_ids.set(Vec::new());
                                            set_compose_draft.set(None);
                                        })
                                        on_events_change=Callback::new(move |evts| set_events.set(evts))
                                        on_event_select=Callback::new(move |id| {
                                            settings_open.set(false);
                                            tools_open.set(false);
                                            sidebar_open.set(false);
                                            set_selected_event_ids.set(vec![id]);
                                            set_selected_slot.set(None);
                                            set_compose_draft.set(None);
                                        })
                                        on_multi_select=Callback::new(move |ids: Vec<String>| {
                                            settings_open.set(false);
                                            let n = ids.len();
                                            set_selected_event_ids.set(ids);
                                            set_selected_slot.set(None);
                                            if n > 1 {
                                                toast_bus.show(format!("{n} events selected"));
                                            }
                                        })
                                        on_day_select=Callback::new(move |day| {
                                            set_view_mode.set(CalViewMode::Day);
                                            set_num_days.set(1);
                                            set_range_start.set(day);
                                            set_selected_slot.set(None);
                                            set_selected_event_ids.set(Vec::new());
                                        })
                                        on_create_draft=Callback::new(move |selection| {
                                            compose_at_range(selection);
                                        })
                                        settings=settings_ctx.read()
                                    />
                                </div>
                            </div>

                            <aside
                                class="cal-tools-panel cal-popup-panel cal-popup-panel--right cal-popup-panel--glass"
                                class:cal-popup-panel--open=move || tools_open.get()
                                role="dialog"
                                aria-modal="true"
                                aria-label=move || translate("calendar.tools_title")
                                aria-hidden=move || !tools_open.get()
                            >
                                <div class="cal-popup-panel-head">
                                    <p class="cal-popup-panel-title">{move || translate("calendar.tools_title")}</p>
                                </div>
                                <div class="cal-popup-panel-body">
                                <CalendarToolsPanel
                                    calendar_id=primary_calendar_id
                                    calendars=calendars
                                    selected_event_id=selected_event_id
                                    week_start=range_start
                                    is_demo=is_demo
                                    on_calendars=Callback::new(move |list| set_calendars.set(list))
                                    on_events=Callback::new(move |list| set_events.set(list))
                                    on_reload=Callback::new(move |_: ()| set_reload.update(|n| *n += 1))
                                />
                                </div>
                            </aside>

                            <CalendarRail
                                open=sidebar_open.read_only()
                                calendars=calendars
                                calendar_order=calendar_order
                                visible_calendars=visible_calendars
                                events=events
                                range_start=range_start
                                on_range_start=Callback::new(move |d| set_range_start.set(d))
                                on_toggle_calendar=Callback::new(move |id| {
                                    set_visible_calendars.update(|list| {
                                        if let Some(pos) = list.iter().position(|v| v == &id) {
                                            if list.len() <= 1 {
                                                toast_bus.show(translate(
                                                    "calendar.keep_one_calendar",
                                                ));
                                                return;
                                            }
                                            list.remove(pos);
                                        } else {
                                            list.push(id);
                                        }
                                    });
                                })
                                on_reorder_calendars=Callback::new(move |(from, to)| {
                                    let cals = calendars.get_untracked();
                                    set_calendar_order.update(|order| {
                                        let mut sorted: Vec<String> = order
                                            .iter()
                                            .filter(|id| cals.iter().any(|c| &c.id == *id))
                                            .cloned()
                                            .chain(
                                                cals.iter()
                                                    .filter(|c| !order.contains(&c.id))
                                                    .map(|c| c.id.clone()),
                                            )
                                            .collect();
                                        if from >= sorted.len() || to >= sorted.len() {
                                            return;
                                        }
                                        let item = sorted.remove(from);
                                        sorted.insert(to, item);
                                        *order = sorted;
                                    });
                                })
                                on_add_calendar=create_calendar
                                on_close=Callback::new(move |_: ()| sidebar_open.set(false))
                            />

                            <SettingsPanel
                                open=settings_open.read_only()
                                calendars=calendars
                                is_demo=Signal::derive(move || is_demo.get())
                                on_close=Callback::new(move |_: ()| settings_open.set(false))
                            />

                            <ContextDock
                                selected_event_ids=selected_event_ids
                                compose_draft=compose_draft
                                calendars=calendars
                                calendar_colors=calendar_colors
                                on_close=Callback::new(move |_: ()| {
                                    set_selected_event_ids.set(Vec::new());
                                    set_compose_draft.set(None);
                                })
                                on_updated=Callback::new(move |e: EventResponse| {
                                    upsert_event(set_events, e);
                                })
                                on_created=Callback::new(move |e: EventResponse| {
                                    upsert_event(set_events, e.clone());
                                    toast_bus.success(format!("Created event “{}”", e.title));
                                    set_compose_draft.set(None);
                                    set_selected_event_ids.set(vec![e.id]);
                                })
                                on_deleted=Callback::new(move |_: ()| {
                                    let ids = selected_event_ids.get_untracked();
                                    set_events.update(|list| list.retain(|e| !ids.contains(&e.id)));
                                    toast_bus.undo("Event deleted", Callback::new(move |_: ()| {
                                        set_events_tick.update(|n| *n += 1);
                                    }));
                                })
                            />

                        </div>

                        <CalendarKeyboard
                            enabled=keyboard_enabled
                            command_open=command_open
                            go_prefix=go_prefix
                            vim_mode=vim_mode
                            handlers=KeyboardHandlers {
                                on_days: Callback::new(move |d: i32| {
                                    let capped = d.min(mobile_max_days());
                                    set_num_days.set(capped);
                                    set_view_mode.set(if capped == 1 { CalViewMode::Day } else { CalViewMode::Week });
                                }),
                                on_days_preview: Callback::new(|_: Option<i32>| ()),
                                on_view: Callback::new(move |mode| {
                                    set_view_mode.set(mode);
                                    match mode {
                                        CalViewMode::Day => set_num_days.set(1),
                                        CalViewMode::Week => {
                                            let prefs = settings_ctx.get();
                                            let max = if prefs.show_weekends {
                                                7.min(mobile_max_days())
                                            } else {
                                                5.min(mobile_max_days())
                                            };
                                            set_num_days.set(max);
                                            set_range_start.set(week_start_of(
                                                range_start.get_untracked(),
                                                prefs.week_starts_monday,
                                            ));
                                        }
                                        CalViewMode::Month => {
                                            let r = range_start.get_untracked();
                                            set_range_start.set(
                                                NaiveDate::from_ymd_opt(r.year(), r.month(), 1).unwrap(),
                                            );
                                        }
                                    }
                                }),
                                on_today: Callback::new(move |_: ()| go_today()),
                                on_prev: Callback::new(move |_: ()| {
                                    let prefs = settings_ctx.get();
                                    let range = range_start.get_untracked();
                                    shift_range(-effective_days(
                                        view_mode.get_untracked(),
                                        num_days.get_untracked(),
                                        range,
                                        &prefs,
                                    ))
                                }),
                                on_next: Callback::new(move |_: ()| {
                                    let prefs = settings_ctx.get();
                                    let range = range_start.get_untracked();
                                    shift_range(effective_days(
                                        view_mode.get_untracked(),
                                        num_days.get_untracked(),
                                        range,
                                        &prefs,
                                    ))
                                }),
                                on_new_event: create_event,
                                on_command: open_command,
                                on_schedule_link: create_share_link,
                                on_conflict: Callback::new(move |_: ()| {
                                    settings_ctx.update(|s| s.conflict_aware = !s.conflict_aware);
                                    toast_bus.show(if settings_ctx.get().conflict_aware {
                                        translate("calendar.conflict.on")
                                    } else {
                                        translate("calendar.conflict.off")
                                    });
                                }),
                                on_focus_mode: toggle_focus,
                                on_go_prefix: Callback::new(move |g| set_go_prefix.set(g)),
                                on_go_today: Callback::new(move |_: ()| go_today()),
                                on_go_next_free: Callback::new(move |_: ()| go_next_free()),
                                on_go_conflict: Callback::new(move |_: ()| go_conflict()),
                                on_vim_scroll: Callback::new(move |dir: i32| shift_range(dir)),
                                on_escape: Callback::new(move |_: ()| {
                                    if command_open.get_untracked() {
                                        set_command_open.set(false);
                                    } else if overlay_open.get_untracked() {
                                        close_top_overlay();
                                    } else if selected_slot.get_untracked().is_some() {
                                        set_selected_slot.set(None);
                                    }
                                    set_go_prefix.set(GoPrefix::None);
                                }),
                            }
                        />
                    }.into_any()
                }}
            </div>
        </section>
    }
}

#[component]
fn OAuthGatePanel(
    title_key: &'static str,
    body_key: &'static str,
    action_key: &'static str,
) -> impl IntoView {
    let recent = oauth::load_recent_accounts();

    if recent.is_empty() {
        view! {
            <crate::components::AuthSplitShell active_step=1>
                <crate::components::AuthFormHeading title_key=title_key body_key=body_key />
                <button
                    type="button"
                    class="auth-cta"
                    on:click=move |_| {
                        let _ = oauth::start_login();
                    }
                >
                    {move || translate(action_key)}
                    <span class="auth-cta-arrow">
                        <svg width="14" height="14" viewBox="0 0 16 16" fill="none" aria-hidden="true">
                            <path d="M3 8h10M9 4l4 4-4 4" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
                        </svg>
                    </span>
                </button>
                <p class="auth-hint">{move || translate("calendar.gate.oauth_hint")}</p>
            </crate::components::AuthSplitShell>
        }.into_any()
    } else {
        view! {
            <crate::components::AccountPicker
                accounts=recent
                title_key=title_key
                body_key="calendar.gate.choose_account_body"
            />
        }
        .into_any()
    }
}

#[component]
fn LinkGatePanel(
    title_key: &'static str,
    body_key: &'static str,
    action_key: &'static str,
    action_href: impl Fn() -> String + Send + Sync + 'static,
) -> impl IntoView {
    view! {
        <crate::components::AuthSplitShell active_step=2>
            <crate::components::AuthFormHeading title_key=title_key body_key=body_key />
            <A href=action_href attr:class="auth-cta">
                {move || translate(action_key)}
                <span class="auth-cta-arrow">
                    <svg width="14" height="14" viewBox="0 0 16 16" fill="none" aria-hidden="true">
                        <path d="M3 8h10M9 4l4 4-4 4" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
                    </svg>
                </span>
            </A>
        </crate::components::AuthSplitShell>
    }
}

#[component]
fn CalendarSetupPanel(
    page_error: ReadSignal<bool>,
    error_detail: ReadSignal<String>,
    provisioning: ReadSignal<bool>,
    on_retry: Callback<()>,
    on_create_calendar: Callback<()>,
) -> impl IntoView {
    view! {
        <crate::components::AuthSplitShell active_step=3>
            <h2 class="auth-form-title">
                {move || if page_error.get() {
                    translate("calendar.error")
                } else {
                    translate("calendar.title")
                }}
            </h2>
            <p class="auth-form-body">
                {move || if page_error.get() {
                    translate("calendar.error_hint")
                } else {
                    translate("calendar.empty")
                }}
            </p>
            {move || {
                let detail = error_detail.get();
                (!detail.is_empty()).then(|| view! {
                    <p class="auth-error-detail">
                        {detail}
                    </p>
                })
            }}
            <Show
                when=move || provisioning.get()
                fallback=move || view! {
                    <div class="flex flex-col gap-3">
                        <button
                            type="button"
                            class="auth-cta"
                            on:click=move |_| on_create_calendar.run(())
                        >
                            {move || translate("calendar.new_calendar")}
                        </button>
                        <Show when=move || page_error.get()>
                            <button
                                type="button"
                                class="auth-cta auth-cta--secondary"
                                on:click=move |_| on_retry.run(())
                            >
                                {move || translate("calendar.action.retry")}
                            </button>
                        </Show>
                    </div>
                }
            >
                <div class="flex items-center gap-3">
                    <div class="h-5 w-5 rounded-full border-2 border-hairline border-t-white animate-spin"></div>
                    <p class="auth-provisioning">{move || translate("calendar.provisioning")}</p>
                </div>
            </Show>
        </crate::components::AuthSplitShell>
    }
}

fn default_calendar_request() -> CreateCalendarRequest {
    CreateCalendarRequest {
        name: "My calendar".to_string(),
        color: Some(notion_colors::DEFAULT_CALENDAR_HEX.to_string()),
        description: None,
    }
}

fn product_calendar_enabled(products: &UserProductsResponse) -> bool {
    products
        .products
        .iter()
        .any(|p| p.slug == "calendar" && matches!(p.status, ProductUserStatus::Enabled))
}

fn effective_days(
    mode: CalViewMode,
    days: i32,
    range_start: NaiveDate,
    settings: &settings::CalendarSettings,
) -> i32 {
    match mode {
        CalViewMode::Month => days_in_month(range_start),
        CalViewMode::Day => 1,
        CalViewMode::Week => {
            let cap = if settings.show_weekends {
                mobile_max_days()
            } else {
                mobile_max_days().min(5)
            };
            days.clamp(1, cap)
        }
    }
}

fn mobile_max_days() -> i32 {
    web_sys::window()
        .and_then(|w| w.inner_width().ok())
        .and_then(|w| w.as_f64())
        .map(|w| if w < 768.0 { 3 } else { 9 })
        .unwrap_or(9)
}

fn move_events_by_days(
    ids: &[String],
    days: i32,
    set_events: WriteSignal<Vec<EventResponse>>,
    toast_bus: ToastBus,
) {
    if ids.is_empty() {
        return;
    }
    let ids = ids.to_vec();
    spawn_calendar(move |svc| async move {
        let mut moved = 0usize;
        for id in ids {
            let Ok(event) = svc.event_get(&id).await else {
                continue;
            };
            let (Some(start), Some(end)) =
                (parse_naive(&event.start_at), parse_naive(&event.end_at))
            else {
                continue;
            };
            let delta = Duration::days(days as i64);
            let body = UpdateEventRequest {
                title: None,
                description: None,
                location: None,
                color: None,
                notes: None,
                start_at: Some(format_naive(start + delta)),
                end_at: Some(format_naive(end + delta)),
                is_all_day: None,
                timezone: None,
            };
            if let Ok(updated) = svc.event_update(&id, &body).await {
                upsert_event(set_events, updated);
                moved += 1;
            }
        }
        if moved > 0 {
            toast_bus.success(format!("Moved {moved} event(s)"));
        }
    });
}

fn upsert_event(set_events: WriteSignal<Vec<EventResponse>>, evt: EventResponse) {
    set_events.update(|list| {
        if let Some(item) = list.iter_mut().find(|e| e.id == evt.id) {
            *item = evt;
        } else {
            list.push(evt);
        }
        *list = merge_events(std::mem::take(list));
    });
}

fn api_with_session(base: &ApiClient) -> ApiClient {
    oauth::load_tokens()
        .map(|t| base.with_bearer_token(t.access_token))
        .unwrap_or_else(|| base.clone())
}

fn first_conflicting_event(events: &[EventResponse]) -> Option<(String, NaiveDate)> {
    for (i, a) in events.iter().enumerate() {
        let (Some(as_), Some(ae)) = (parse_naive(&a.start_at), parse_naive(&a.end_at)) else {
            continue;
        };
        for b in events.iter().skip(i + 1) {
            let (Some(bs), Some(be)) = (parse_naive(&b.start_at), parse_naive(&b.end_at)) else {
                continue;
            };
            if as_ < be && ae > bs {
                return Some((a.id.clone(), as_.date()));
            }
        }
    }
    None
}

fn copy_to_clipboard(text: &str, on_ok: impl FnOnce() + 'static) {
    let text = text.to_string();
    spawn_local(async move {
        let Some(win) = web_sys::window() else { return };
        let clipboard = win.navigator().clipboard();
        let promise = clipboard.write_text(&text);
        if wasm_bindgen_futures::JsFuture::from(promise).await.is_ok() {
            on_ok();
        }
    });
}

fn api_error_message(err: &ApiError) -> String {
    match err {
        ApiError::Api { status: 401, .. } => {
            "Not signed in — sign out and log in again.".to_string()
        }
        ApiError::Api { status: 403, .. } => {
            "Calendar product not enabled — enable it on Nexxupp first.".to_string()
        }
        ApiError::Api { status, message } => format!("API {status}: {message}"),
        ApiError::Network(msg) => format!("Network: {msg}"),
        ApiError::Parse(msg) => format!("Parse: {msg}"),
    }
}
