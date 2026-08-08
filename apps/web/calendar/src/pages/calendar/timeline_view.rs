use std::collections::{HashMap, HashSet};

use chrono::{Datelike, Duration, NaiveDate, Utc};
use leptos::ev;
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;

use super::day_header_row::DayHeaderRow;

use super::merge::slot_conflicts;
use super::overlap::{PositionedEvent, layout_day_events, slot_height_scaled};

use super::luna::hour_density_multipliers;
use super::notion_colors;
use super::service::CalendarServiceCtx;
use super::settings::CalendarSettings;
use super::time::{
    DAY_END_HOUR, DAY_START_HOUR, GridRange, MONTH_GRID_CELLS, SLOT_MINUTES, SLOTS_PER_DAY,
    day_index_in_range, duration_minutes, event_on_day, format_event_when_opts, format_naive,
    format_time, format_time_12h, format_time_range, grid_point_from_client, is_today,
    minutes_per_day, minutes_within_day, month_grid_start, parse_naive, slot_to_datetime,
    snap_within_day,
};
use super::view_state::{CalViewMode, EventLifecycleState, TimeZoom};
use crate::api::{EventResponse, UpdateEventRequest};
use crate::i18n::translate;

const DRAG_THRESHOLD_PX: f64 = 8.0;
const DAY_WIDTH: &str = "9rem";

#[component]
pub fn TimelineView(
    view_mode: ReadSignal<CalViewMode>,
    range_start: ReadSignal<NaiveDate>,
    num_days: Signal<i32>,
    time_zoom: RwSignal<TimeZoom>,
    focus_mode: ReadSignal<bool>,
    events: ReadSignal<Vec<EventResponse>>,
    calendar_colors: Signal<HashMap<String, String>>,
    muted_calendars: ReadSignal<HashSet<String>>,
    isolated_calendar: ReadSignal<Option<String>>,
    selected_event_ids: ReadSignal<Vec<String>>,
    selected_slot: ReadSignal<Option<(i32, i32)>>,
    conflict_aware: ReadSignal<bool>,
    busy_events: ReadSignal<Vec<EventResponse>>,
    on_slot_select: Callback<(i32, i32)>,
    on_events_change: Callback<Vec<EventResponse>>,
    on_event_select: Callback<String>,
    on_multi_select: Callback<Vec<String>>,
    on_create_draft: Callback<GridRange>,
    on_day_select: Callback<NaiveDate>,
    settings: ReadSignal<CalendarSettings>,
) -> impl IntoView {
    view! {
        <div class="cal-canvas-timeline">
        {move || match view_mode.get() {
            CalViewMode::Month => view! {
                <MonthView
                    range_start=range_start
                    events=events
                    calendar_colors=calendar_colors
                    on_event_select=on_event_select
                    on_day_select=on_day_select
                    settings=settings
                />
            }.into_any(),
            _ => view! {
                <TimeGridView
                    range_start=range_start
                    num_days=num_days
                    time_zoom=time_zoom
                    focus_mode=focus_mode
                    events=events
                    calendar_colors=calendar_colors
                    muted_calendars=muted_calendars
                    isolated_calendar=isolated_calendar
                    selected_event_ids=selected_event_ids
                    selected_slot=selected_slot
                    conflict_aware=conflict_aware
                    busy_events=busy_events
                    on_slot_select=on_slot_select
                    on_events_change=on_events_change
                    on_event_select=on_event_select
                    on_multi_select=on_multi_select
                    on_create_draft=on_create_draft
                    settings=settings
                />
            }.into_any(),
        }}
        </div>
    }
}

#[component]
fn TimeGridView(
    range_start: ReadSignal<NaiveDate>,
    num_days: Signal<i32>,
    time_zoom: RwSignal<TimeZoom>,
    focus_mode: ReadSignal<bool>,
    events: ReadSignal<Vec<EventResponse>>,
    calendar_colors: Signal<HashMap<String, String>>,
    muted_calendars: ReadSignal<HashSet<String>>,
    isolated_calendar: ReadSignal<Option<String>>,
    selected_event_ids: ReadSignal<Vec<String>>,
    selected_slot: ReadSignal<Option<(i32, i32)>>,
    conflict_aware: ReadSignal<bool>,
    busy_events: ReadSignal<Vec<EventResponse>>,
    on_slot_select: Callback<(i32, i32)>,
    on_events_change: Callback<Vec<EventResponse>>,
    on_event_select: Callback<String>,
    on_multi_select: Callback<Vec<String>>,
    on_create_draft: Callback<GridRange>,
    settings: ReadSignal<CalendarSettings>,
) -> impl IntoView {
    let cal_ctx = expect_context::<CalendarServiceCtx>();
    let (dragging, set_dragging) = signal::<Option<(String, bool)>>(None);
    let (drag_pos, set_drag_pos) = signal::<Option<(i32, i32)>>(None);
    let (drag_duration, set_drag_duration) = signal(SLOT_MINUTES);
    let (drag_moved, set_drag_moved) = signal(false);
    let (pointer_origin_x, set_pointer_origin_x) = signal(0f64);
    let (pointer_origin_y, set_pointer_origin_y) = signal(0f64);
    let (pointer_anchor, set_pointer_anchor) = signal::<Option<(i32, i32)>>(None);
    let (draft, set_draft) = signal::<Option<GridRange>>(None);
    let (aria_msg, set_aria_msg) = signal(String::new());
    let (active_pointer, set_active_pointer) = signal::<Option<i32>>(None);
    let scroll_area = NodeRef::<leptos::html::Div>::new();

    let density_boost = Memo::new(move |_| {
        let mults = hour_density_multipliers(&events.get(), range_start.get(), num_days.get());
        if mults.is_empty() {
            1.0
        } else {
            mults.iter().sum::<f64>() / mults.len() as f64
        }
    });
    let slot_height =
        Memo::new(move |_| slot_height_scaled(time_zoom.get().slot_scale() * density_boost.get()));
    let slot_h = move || slot_height.get();
    let slot_h_untracked = move || slot_height.get_untracked();
    let has_visible_events = move || {
        let start = range_start.get();
        let days = num_days.get();
        events.get().iter().any(|e| {
            parse_naive(&e.start_at)
                .and_then(|dt| day_index_in_range(start, dt, days))
                .is_some()
        })
    };

    let layouts_by_day = Memo::new(move |_| {
        let start = range_start.get();
        let days = num_days.get();
        let colors = calendar_colors.get();
        let muted = muted_calendars.get();
        let isolated = isolated_calendar.get();
        let mut by_day: HashMap<i32, Vec<EventResponse>> = HashMap::new();
        for event in events.get() {
            if isolated.as_ref().is_some_and(|id| &event.calendar_id != id) {
                continue;
            }
            let (Some(start_dt), Some(end_dt)) =
                (parse_naive(&event.start_at), parse_naive(&event.end_at))
            else {
                continue;
            };
            for day_idx in 0..days {
                let day_date = start + Duration::days(day_idx as i64);
                if event_on_day(day_date, start_dt, end_dt) {
                    by_day.entry(day_idx).or_default().push(event.clone());
                }
            }
        }
        let mut result = HashMap::new();
        for day_idx in 0..days {
            let day_date = start + Duration::days(day_idx as i64);
            let day_events = by_day.remove(&day_idx).unwrap_or_default();
            let color_for = |e: &EventResponse| {
                let base = colors
                    .get(&e.calendar_id)
                    .cloned()
                    .or_else(|| e.color.clone())
                    .filter(|c| !c.is_empty())
                    .unwrap_or_else(|| "#a8a29e".to_string());
                if muted.contains(&e.calendar_id) {
                    format!("color-mix(in srgb, {base} 45%, var(--color-canvas))")
                } else {
                    base
                }
            };
            result.insert(
                day_idx,
                layout_day_events(day_idx, day_date, &day_events, color_for),
            );
        }
        result
    });

    let grid_height = move || slot_h() * SLOTS_PER_DAY as f64;

    let focus_window = move || {
        if !focus_mode.get() {
            return None;
        }
        let now = Utc::now().naive_utc();
        let end = now + Duration::hours(3);
        Some((now, end))
    };

    let on_pointer_down = Callback::new(
        move |(event_id, day_idx, offset, client_x, client_y, duplicate, duration): (
            String,
            i32,
            i32,
            f64,
            f64,
            bool,
            i32,
        )| {
            set_drag_moved.set(false);
            set_pointer_origin_x.set(client_x);
            set_pointer_origin_y.set(client_y);
            set_dragging.set(Some((event_id, duplicate)));
            set_drag_pos.set(Some((day_idx, offset)));
            set_drag_duration.set(duration);
        },
    );

    let on_pointer_move = Callback::new(move |(client_x, client_y): (f64, f64)| {
        if dragging.get_untracked().is_none() && draft.get_untracked().is_none() {
            return;
        }
        let dx = (client_x - pointer_origin_x.get_untracked()).abs();
        let dy = (client_y - pointer_origin_y.get_untracked()).abs();
        if dx >= DRAG_THRESHOLD_PX || dy >= DRAG_THRESHOLD_PX {
            set_drag_moved.set(true);
            if let (Some(grid), Some(pid)) = (grid_element(), active_pointer.get_untracked()) {
                let _ = grid.set_pointer_capture(pid);
            }
        }
        let Some(grid) = grid_element() else { return };
        let rect = grid.get_bounding_client_rect();
        let days = num_days.get_untracked();
        let sh = slot_h_untracked();
        let (day, minutes) = grid_point_from_client(
            rect.left(),
            rect.top(),
            rect.width(),
            days,
            sh,
            client_x,
            client_y,
        );

        if draft.get_untracked().is_some()
            && let Some((anchor_day, anchor_min)) = pointer_anchor.get_untracked()
        {
            set_draft.set(Some(GridRange::from_points(
                anchor_day, anchor_min, day, minutes, days,
            )));
        }

        if dragging.get_untracked().is_some() {
            set_drag_pos.set(Some((day, minutes)));
        }
    });

    let scroll_anchor = StoredValue::new(None::<(NaiveDate, i32)>);
    Effect::new(move |_| {
        let days = num_days.get();
        let start = range_start.get();
        let anchor = (start, days);
        if scroll_anchor.get_value() == Some(anchor) {
            return;
        }
        if !(0..days).any(|i| is_today(start + Duration::days(i as i64))) {
            return;
        }
        scroll_anchor.set_value(Some(anchor));
        let sh = slot_height.get_untracked();
        spawn_local(async move {
            gloo_timers::future::TimeoutFuture::new(60).await;
            let Some(el) = scroll_area.get_untracked() else {
                return;
            };
            let now = Utc::now().naive_utc();
            let minutes = minutes_within_day(now).max(0) as f64;
            let top = (minutes / SLOT_MINUTES as f64) * sh - (el.client_height() as f64 * 0.3);
            el.set_scroll_top(top.max(0.0) as i32);
        });
    });

    let on_pointer_up = Callback::new(move |_: ()| {
        if let Some(selection) = draft.get_untracked() {
            set_draft.set(None);
            set_pointer_anchor.set(None);
            let mpd = minutes_per_day();
            let start_day = selection.start_total / mpd;
            let start_min = selection.start_total % mpd;
            if drag_moved.get_untracked() {
                on_create_draft.run(selection);
                set_aria_msg.set(format!(
                    "New event form opened, {} minutes",
                    selection.duration_minutes()
                ));
            } else {
                on_slot_select.run((start_day, start_min));
            }
        }

        let Some((event_id, duplicate)) = dragging.get_untracked() else {
            set_drag_pos.set(None);
            return;
        };
        let moved = drag_moved.get_untracked();
        let drop_pos = drag_pos.get_untracked();
        set_dragging.set(None);
        set_drag_pos.set(None);
        if !moved {
            on_event_select.run(event_id);
            return;
        }

        let Some((drop_day, drop_min)) = drop_pos else {
            return;
        };

        let all_layouts = layouts_by_day.get_untracked();
        let layout = all_layouts
            .values()
            .flatten()
            .find(|l| l.event.id == event_id);
        let Some(layout) = layout else { return };
        let (Some(start_dt), Some(end_dt)) = (
            parse_naive(&layout.event.start_at),
            parse_naive(&layout.event.end_at),
        ) else {
            return;
        };
        let duration = drag_duration
            .get_untracked()
            .max((end_dt - start_dt).num_minutes() as i32);
        let range = range_start.get_untracked();
        let days = num_days.get_untracked();
        let mpd = minutes_per_day();
        let total_minutes = drop_day * mpd + drop_min;
        let new_start = slot_to_datetime(range, total_minutes, days);
        let new_end = new_start + Duration::minutes(duration as i64);

        if duplicate {
            let dup_range = GridRange::from_points(
                drop_day,
                drop_min,
                drop_day,
                drop_min + duration - SLOT_MINUTES,
                days,
            );
            set_aria_msg.set(format!(
                "Duplicated event to {}",
                format_event_when_opts(
                    &format_naive(new_start),
                    &format_naive(new_end),
                    settings.get_untracked().time_12h
                )
            ));
            on_create_draft.run(dup_range);
            return;
        }

        if format_naive(new_start) == layout.event.start_at {
            return;
        }

        let svc = cal_ctx.get();
        let body = UpdateEventRequest {
            title: None,
            description: None,
            location: None,
            color: None,
            notes: None,
            start_at: Some(format_naive(new_start)),
            end_at: Some(format_naive(new_end)),
            is_all_day: None,
            timezone: None,
        };
        spawn_local(async move {
            if let Ok(updated) = svc.event_update(&event_id, &body).await {
                on_events_change.run(update_event_list(events.get_untracked(), updated));
            }
        });
        set_aria_msg.set(format!(
            "Moved event to {}",
            format_event_when_opts(
                &format_naive(new_start),
                &format_naive(new_end),
                settings.get_untracked().time_12h
            )
        ));
    });

    view! {
        <div class="cal-nc-timeline-wrap">
            <div class="sr-only" aria-live="polite" aria-atomic="true">{move || aria_msg.get()}</div>
            <div class="cal-nc-timeline-xscroll">
                <div
                    class="cal-nc-timeline"
                    style=move || {
                        let days = num_days.get();
                        let sh = slot_h();
                        format!(
                            "--cal-day-w: {DAY_WIDTH}; --cal-slot-h: {sh}px; --cal-num-days: {days}; min-width: calc({DAY_WIDTH} * {days} + 3.25rem)"
                        )
                    }
                >
                    <DayHeaderRow
                        range_start=range_start
                        num_days=num_days
                        isolated_calendar=isolated_calendar
                    />

                    <div
                        class="cal-nc-timeline-yscroll"
                        node_ref=scroll_area
                        on:wheel=move |ev: ev::WheelEvent| {
                            if ev.ctrl_key() || ev.meta_key() {
                                ev.prevent_default();
                                let delta = if ev.delta_y() < 0.0 { 0.06 } else { -0.06 };
                                time_zoom.update(|z| *z = z.pinch_delta(delta));
                            }
                        }
                    >
                <div class="cal-nc-timeline-body" style=move || format!("min-height: {}px", grid_height())>
                    <div class="cal-nc-time-axis" style=move || format!("height: {}px", grid_height())>
                        {(DAY_START_HOUR..DAY_END_HOUR).map(|hour| {
                            view! {
                                <span
                                    class="cal-nc-time-label"
                                    style=move || {
                                        let top = (hour - DAY_START_HOUR) as f64 * slot_h() * 2.0;
                                        format!("top: {top}px")
                                    }
                                >
                                    {move || {
                                        let dt = range_start.get().and_hms_opt(hour as u32, 0, 0).unwrap();
                                        if settings.get().time_12h {
                                            format_time_12h(dt)
                                        } else {
                                            format_time(dt)
                                        }
                                    }}
                                </span>
                            }
                        }).collect_view()}
                    </div>

                    <div
                        class="cal-nc-days-grid"
                        id="cal-timeline-grid"
                        style=move || format!("height: {}px", grid_height())
                        on:pointerdown=move |ev: ev::PointerEvent| {
                            if ev.button() == 2 {
                                ev.prevent_default();
                            }
                            if ev.button() != 0 {
                                return;
                            }
                            if pointer_on_interactive(&ev) {
                                return;
                            }
                            if let Some(grid) = grid_element() {
                                let days = num_days.get_untracked();
                                let rect = grid.get_bounding_client_rect();
                                let (day, minutes) = grid_point_from_client(
                                    rect.left(),
                                    rect.top(),
                                    rect.width(),
                                    days,
                                    slot_h_untracked(),
                                    ev.client_x() as f64,
                                    ev.client_y() as f64,
                                );
                                set_pointer_origin_x.set(ev.client_x() as f64);
                                set_pointer_origin_y.set(ev.client_y() as f64);
                                set_pointer_anchor.set(Some((day, minutes)));
                                set_draft.set(Some(GridRange::single_slot(day, minutes, days)));
                                set_drag_moved.set(false);
                                set_active_pointer.set(Some(ev.pointer_id()));
                            }
                        }
                        on:pointermove=move |ev: ev::PointerEvent| {
                            on_pointer_move.run((ev.client_x() as f64, ev.client_y() as f64));
                        }
                        on:pointerup=move |ev: ev::PointerEvent| {
                            let _ = ev.current_target()
                                .and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok())
                                .map(|el| el.release_pointer_capture(ev.pointer_id()));
                            set_active_pointer.set(None);
                            on_pointer_up.run(());
                        }
                        on:pointercancel=move |ev: ev::PointerEvent| {
                            let _ = ev
                                .current_target()
                                .and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok())
                                .map(|el| el.release_pointer_capture(ev.pointer_id()));
                            set_active_pointer.set(None);
                            set_dragging.set(None);
                            set_drag_pos.set(None);
                            set_draft.set(None);
                            set_pointer_anchor.set(None);
                            set_drag_moved.set(false);
                        }
                    >
                        {move || {
                            let days = num_days.get();
                            let start = range_start.get();
                            let slot_sel = selected_slot.get();
                                            let conflict_mode = conflict_aware.get();
                                            let muted_cals = muted_calendars.get();
                                            let busy = busy_events.get();
                            let day_layouts = layouts_by_day.get();
                            let selected = selected_event_ids.get();
                            let focus = focus_window();
                            let iso = isolated_calendar.get();
                            let draft_sel = draft.get();
                            let sh = slot_h();

                            (0..days).map(|i| {
                                let today = is_today(start + Duration::days(i as i64));
                                let day_events = day_layouts.get(&i).cloned().unwrap_or_default();
                                let col_fade = iso.as_ref().is_some_and(|id| {
                                    !day_events.iter().any(|l| &l.event.calendar_id == id)
                                });
                                let now_top = today.then(|| {
                                    let now = Utc::now().naive_utc();
                                    let minutes = minutes_within_day(now).max(0);
                                    (minutes as f64 / SLOT_MINUTES as f64) * sh
                                });
                                view! {
                                    <div
                                        class="cal-nc-day-col"
                                        class:cal-nc-day-col--today=today
                                        class:cal-nc-day-col--faded=col_fade
                                    >
                                        {now_top.map(|top| view! {
                                            <div class="cal-nc-now-line" style=format!("top:{top}px")></div>
                                        })}
                                        {(0..SLOTS_PER_DAY).map(|slot| {
                                            let minutes = slot * SLOT_MINUTES;
                                            let is_selected = slot_sel.is_some_and(|(d, s)| d == i && s == minutes);
                                            let is_busy = conflict_mode
                                                && slot_conflicts(&busy, start, i, minutes, SLOT_MINUTES);
                                            let mut classes = "cal-nc-slot".to_string();
                                            if is_selected { classes.push_str(" cal-nc-slot--selected"); }
                                            if is_busy { classes.push_str(" cal-nc-slot--busy"); }
                                            view! {
                                                <div class=classes />
                                            }
                                        }).collect_view()}

                                        {draft_sel.and_then(|sel| {
                                            sel.segment_on_day(i).map(|(sm, dur)| (sel, sm, dur))
                                        }).map(|(sel, sm, dur)| {
                                            let top = (sm as f64 / SLOT_MINUTES as f64) * sh;
                                            let height = (dur as f64 / SLOT_MINUTES as f64) * sh;
                                            let mpd = minutes_per_day();
                                            let is_multi = sel.end_total / mpd > sel.start_total / mpd;
                                            let show_label = sel.start_total / mpd == i;
                                            view! {
                                                <div
                                                    class=format!(
                                                        "cal-nc-draft {}",
                                                        EventLifecycleState::for_draft().css_modifier()
                                                    )
                                                    class:cal-nc-draft--span=is_multi
                                                    style=format!("top:{top}px;height:{height}px")
                                                    aria-label="Creating event"
                                                >
                                                    {show_label.then(|| view! {
                                                        <span class="cal-nc-draft-label">
                                                            {format!("{} min", sel.duration_minutes())}
                                                        </span>
                                                    })}
                                                </div>
                                            }
                                        })}

                                        <div class="cal-nc-events-layer">
                                            {day_events.iter().cloned().filter_map(|layout| {
                                                let drag_id = dragging.get().as_ref().map(|(id, _)| id.clone());
                                                if drag_id.as_ref() == Some(&layout.event.id) {
                                                    return None;
                                                }
                                                let in_conflict = conflict_mode
                                                    && day_events.iter().any(|other| {
                                                        other.event.id != layout.event.id
                                                            && events_overlap(
                                                                &layout.event,
                                                                &other.event,
                                                            )
                                                    });
                                                let lifecycle = if muted_cals
                                                    .contains(&layout.event.calendar_id)
                                                {
                                                    EventLifecycleState::for_removed()
                                                } else {
                                                    EventLifecycleState::for_event(in_conflict, false)
                                                };
                                                Some(event_block(EventBlockProps {
                                                    layout,
                                                    range_start: start,
                                                    num_days: days,
                                                    slot_h: sh,
                                                    use_12h: settings.get_untracked().time_12h,
                                                    selected_ids: selected.clone(),
                                                    focus,
                                                    lifecycle,
                                                    on_pointer_down,
                                                    on_event_select,
                                                    on_multi_select,
                                                }))
                                            }).collect_view()}

                                            {dragging.get().and_then(|(id, _)| {
                                                drag_pos.get().filter(|(day, _)| *day == i).map(|(_, min)| {
                                                    let dur = drag_duration.get();
                                                    let all = layouts_by_day.get();
                                                    let title = all.values().flatten()
                                                        .find(|l| l.event.id == id)
                                                        .map(|l| l.event.title.clone())
                                                        .unwrap_or_else(|| "Event".to_string());
                                                    let aria = format!("Moving {title}");
                                                    let moving = EventLifecycleState::for_event(false, true)
                                                    .css_modifier();
                                                    let top = (min as f64 / SLOT_MINUTES as f64) * sh;
                                                    let height = (dur as f64 / SLOT_MINUTES as f64) * sh;
                                                    view! {
                                                        <div
                                                            class=format!(
                                                                "cal-nc-event cal-nc-event--ghost-drag {moving}"
                                                            )
                                                            style=format!("top:{top}px;height:{height}px;left:2px;right:2px;")
                                                            aria-label=aria
                                                        >
                                                            <span class="cal-nc-event-title">{title}</span>
                                                        </div>
                                                    }
                                                })
                                            })}
                                        </div>
                                    </div>
                                }
                            }).collect_view()
                        }}
                    </div>
                    {move || (!has_visible_events()).then(|| view! {
                        <div class="cal-nc-empty">
                            <span>{translate("calendar.empty_range")}</span>
                        </div>
                    })}
                </div>
                    </div>
                </div>
            </div>
        </div>
    }
}

fn events_overlap(a: &EventResponse, b: &EventResponse) -> bool {
    let (Some(as_), Some(ae), Some(bs), Some(be)) = (
        parse_naive(&a.start_at),
        parse_naive(&a.end_at),
        parse_naive(&b.start_at),
        parse_naive(&b.end_at),
    ) else {
        return false;
    };
    as_ < be && ae > bs
}

struct EventBlockProps {
    layout: PositionedEvent,
    range_start: NaiveDate,
    num_days: i32,
    slot_h: f64,
    use_12h: bool,
    selected_ids: Vec<String>,
    focus: Option<(chrono::NaiveDateTime, chrono::NaiveDateTime)>,
    lifecycle: EventLifecycleState,
    on_pointer_down: Callback<(String, i32, i32, f64, f64, bool, i32)>,
    on_event_select: Callback<String>,
    on_multi_select: Callback<Vec<String>>,
}

fn event_block(props: EventBlockProps) -> impl IntoView {
    let EventBlockProps {
        layout,
        range_start,
        num_days,
        slot_h,
        use_12h,
        selected_ids,
        focus,
        lifecycle,
        on_pointer_down,
        on_event_select,
        on_multi_select,
    } = props;
    let id = layout.event.id.clone();
    let title = layout.event.title.clone();
    let notes = layout.event.notes.clone().unwrap_or_default();
    let start_at = layout.event.start_at.clone();
    let end_at = layout.event.end_at.clone();
    let when = match (parse_naive(&start_at), parse_naive(&end_at)) {
        (Some(s), Some(e)) if !use_12h => format_time_range(s, e),
        _ => format_event_when_opts(&start_at, &end_at, use_12h),
    };
    let lifecycle_modifier = lifecycle.css_modifier();
    let color = layout.color.clone();
    let day_idx = layout.day_index;
    let top = layout.top_px * (slot_h / 48.0);
    let height = layout.height_px * (slot_h / 48.0);
    let col = layout.col;
    let col_count = layout.col_count;
    let show_time = height >= slot_h * 1.2;
    let col_w = 100.0 / col_count as f64;
    let left_pct = col as f64 * col_w;

    let id_for_sel = id.clone();
    let selected_for_sel = selected_ids.clone();
    let is_selected = move || selected_for_sel.iter().any(|s| s == &id_for_sel);
    let selected_for_ptr = selected_ids;
    let start_for_dim = start_at.clone();
    let end_for_dim = end_at.clone();
    let is_dimmed = move || {
        if let Some((f_start, f_end)) = focus {
            match (parse_naive(&start_for_dim), parse_naive(&end_for_dim)) {
                (Some(s), Some(e)) => e <= f_start || s >= f_end,
                _ => false,
            }
        } else {
            false
        }
    };
    let start_for_ptr = start_at;
    view! {
        <div
            class=move || {
                let mut classes = String::from("cal-nc-event");
                if !lifecycle_modifier.is_empty() {
                    classes.push(' ');
                    classes.push_str(lifecycle_modifier);
                }
                classes
            }
            class:cal-nc-event--selected=is_selected
            class:cal-nc-event--dimmed=is_dimmed
            style=move || {
                let vars = notion_colors::event_style(&color);
                format!(
                    "top:{}px;height:{}px;left:calc({left_pct}% + 2px);width:calc({col_w}% - 4px);{vars}",
                    top,
                    height,
                    left_pct = left_pct,
                    col_w = col_w,
                )
            }
            on:pointerdown=move |ev: ev::PointerEvent| {
                ev.stop_propagation();
                if ev.button() == 1 {
                    ev.prevent_default();
                    on_event_select.run(id.clone());
                    return;
                }
                if ev.button() != 0 { return; }
                if ev.shift_key() {
                    let mut ids = selected_for_ptr.clone();
                    if ids.iter().any(|s| s == &id) {
                        ids.retain(|s| s != &id);
                    } else {
                        ids.push(id.clone());
                    }
                    on_multi_select.run(ids);
                    return;
                }
                if let Some(grid) = grid_element() {
                    let _ = grid.set_pointer_capture(ev.pointer_id());
                }
                if let Some(dt) = parse_naive(&start_for_ptr) {
                    let idx = day_index_in_range(range_start, dt, num_days).unwrap_or(day_idx);
                    let dup = ev.meta_key() || ev.ctrl_key();
                    let dur = duration_minutes(
                        dt,
                        parse_naive(&end_at).unwrap_or(dt + Duration::minutes(SLOT_MINUTES as i64)),
                    );
                    on_pointer_down.run((
                        id.clone(),
                        idx,
                        snap_within_day(minutes_within_day(dt)),
                        ev.client_x() as f64,
                        ev.client_y() as f64,
                        dup,
                        dur,
                    ));
                }
            }
        >
            <div class="cal-nc-event-body">
                <span class="cal-nc-event-title">{title.clone()}</span>
                {show_time.then(|| {
                    let when_label = when.clone();
                    view! { <span class="cal-nc-event-time">{when_label}</span> }
                })}
            </div>
            <div class="cal-nc-peek" role="tooltip">
                <strong>{title}</strong>
                <span>{when}</span>
                {(!notes.is_empty()).then(|| view! { <p class="text-xs opacity-80 truncate">{notes.clone()}</p> })}
            </div>
        </div>
    }
}

const MONTH_PILL_LIMIT: usize = 4;

#[component]
fn MonthView(
    range_start: ReadSignal<NaiveDate>,
    events: ReadSignal<Vec<EventResponse>>,
    calendar_colors: Signal<HashMap<String, String>>,
    on_event_select: Callback<String>,
    on_day_select: Callback<NaiveDate>,
    settings: ReadSignal<CalendarSettings>,
) -> impl IntoView {
    view! {
        <div class="cal-nc-month">
            <div class="cal-nc-month-weekdays">
                {move || {
                    let monday = settings.get().week_starts_monday;
                    let labels: [&str; 7] = if monday {
                        ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
                    } else {
                        ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]
                    };
                    labels.into_iter().map(|label| {
                        view! { <span class="cal-nc-month-weekday">{label}</span> }
                    }).collect_view()
                }}
            </div>
            <div class="cal-nc-month-grid">
                {move || {
                    let month = range_start.get();
                    let monday = settings.get().week_starts_monday;
                    let month_first =
                        NaiveDate::from_ymd_opt(month.year(), month.month(), 1).unwrap();
                    let grid_start = month_grid_start(month_first, monday);
                    (0..MONTH_GRID_CELLS).map(|i| {
                        let day = grid_start + Duration::days(i as i64);
                        let in_month = day.month() == month.month();
                        let today = is_today(day);
                        let mut day_events: Vec<_> = events
                            .get()
                            .into_iter()
                            .filter(|e| {
                                match (parse_naive(&e.start_at), parse_naive(&e.end_at)) {
                                    (Some(s), Some(end)) => event_on_day(day, s, end),
                                    _ => false,
                                }
                            })
                            .collect();
                        day_events.sort_by(|a, b| a.start_at.cmp(&b.start_at));
                        let overflow = day_events.len().saturating_sub(MONTH_PILL_LIMIT);
                        let day_events: Vec<_> = day_events.into_iter().take(MONTH_PILL_LIMIT).collect();
                        let day_for_click = day;
                        view! {
                            <button
                                type="button"
                                class="cal-nc-month-cell"
                                class:cal-nc-month-cell--today=today
                                class:cal-nc-month-cell--muted=!in_month
                                on:click=move |_| on_day_select.run(day_for_click)
                            >
                                <span class="cal-nc-month-day-num">{day.day()}</span>
                                <div class="cal-nc-month-pills">
                                    {day_events.into_iter().map(|e| {
                                        let color = calendar_colors.get().get(&e.calendar_id).cloned()
                                            .unwrap_or_else(|| notion_colors::DEFAULT_CALENDAR_HEX.to_string());
                                        let eid = e.id.clone();
                                        let title = e.title.clone();
                                        let pill_style = notion_colors::event_style(&color);
                                        view! {
                                            <span
                                                class="cal-nc-month-pill"
                                                style=pill_style
                                                on:click=move |ev: ev::MouseEvent| {
                                                    ev.stop_propagation();
                                                    on_event_select.run(eid.clone());
                                                }
                                            >
                                                {title}
                                            </span>
                                        }
                                    }).collect_view()}
                                    {(overflow > 0).then(|| view! {
                                        <span class="cal-nc-month-more">
                                            {format!("+{overflow}")}
                                        </span>
                                    })}
                                </div>
                            </button>
                        }
                    }).collect_view()
                }}
            </div>
        </div>
    }
}

fn pointer_on_interactive(ev: &ev::PointerEvent) -> bool {
    ev.target()
        .and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok())
        .map(|el| {
            el.closest(".cal-nc-event").ok().flatten().is_some()
                || el.closest(".cal-nc-draft").ok().flatten().is_some()
                || el.closest(".cal-nc-ghost").ok().flatten().is_some()
                || el.closest(".cal-nc-proposal").ok().flatten().is_some()
        })
        .unwrap_or(false)
}

fn grid_element() -> Option<web_sys::HtmlElement> {
    web_sys::window()?
        .document()?
        .get_element_by_id("cal-timeline-grid")?
        .dyn_into()
        .ok()
}

fn update_event_list(mut list: Vec<EventResponse>, updated: EventResponse) -> Vec<EventResponse> {
    if let Some(item) = list.iter_mut().find(|e| e.id == updated.id) {
        *item = updated;
    }
    list
}
