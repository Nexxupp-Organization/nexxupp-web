use chrono::{Duration, NaiveDate};
use leptos::ev;
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;

use super::time::{
    DAY_END_HOUR, DAY_START_HOUR, SLOT_MINUTES, SLOTS_PER_DAY, day_index, day_label,
    duration_minutes, format_naive, minutes_per_day, minutes_within_day, parse_naive,
    slot_to_datetime, snap_within_day,
};
use crate::api::{ApiClient, EventResponse, UpdateEventRequest};

const SLOT_HEIGHT: f64 = 28.0;
const DRAG_THRESHOLD_PX: f64 = 6.0;

#[derive(Clone, PartialEq)]
struct LayoutEvent {
    event: EventResponse,
    day_index: i32,
    top_px: f64,
    height_px: f64,
    color: String,
}

#[component]
pub fn WeekView(
    week_start: ReadSignal<NaiveDate>,
    events: ReadSignal<Vec<EventResponse>>,
    selected_event_id: ReadSignal<Option<String>>,
    on_events_change: Callback<Vec<EventResponse>>,
    on_event_select: Callback<String>,
) -> impl IntoView {
    let api = expect_context::<ApiClient>();
    let (dragging, set_dragging) = signal::<Option<(String, i32)>>(None);
    let (drag_offset, set_drag_offset) = signal(0i32);
    let (drag_moved, set_drag_moved) = signal(false);
    let (pointer_origin_y, set_pointer_origin_y) = signal(0f64);

    let layouts = Memo::new(move |_| {
        let start = week_start.get();
        events
            .get()
            .into_iter()
            .filter_map(|event| {
                let start_dt = parse_naive(&event.start_at)?;
                let end_dt = parse_naive(&event.end_at)?;
                let day_idx = day_index(start, start_dt)?;
                let within_day = minutes_within_day(start_dt);
                if within_day < 0 {
                    return None;
                }
                let height_min = duration_minutes(start_dt, end_dt);
                let color = event
                    .color
                    .clone()
                    .filter(|c| !c.is_empty())
                    .unwrap_or_else(|| "#2B3C21".to_string());
                Some(LayoutEvent {
                    event,
                    day_index: day_idx,
                    top_px: (within_day as f64 / SLOT_MINUTES as f64) * SLOT_HEIGHT,
                    height_px: ((height_min.max(SLOT_MINUTES) as f64) / SLOT_MINUTES as f64)
                        * SLOT_HEIGHT,
                    color,
                })
            })
            .collect::<Vec<_>>()
    });

    let on_pointer_down = Callback::new(move |(event_id, day_idx, offset, client_y): (String, i32, i32, f64)| {
        set_drag_moved.set(false);
        set_pointer_origin_y.set(client_y);
        set_dragging.set(Some((event_id, day_idx)));
        set_drag_offset.set(offset);
    });

    let on_pointer_move = Callback::new(move |client_y: f64| {
        if dragging.get_untracked().is_none() {
            return;
        }
        if (client_y - pointer_origin_y.get_untracked()).abs() >= DRAG_THRESHOLD_PX {
            set_drag_moved.set(true);
        }
        if let Some(grid) = grid_element() {
            let rect = grid.get_bounding_client_rect();
            let y = client_y - rect.top();
            let minutes = (y / SLOT_HEIGHT * SLOT_MINUTES as f64) as i32;
            set_drag_offset.set(snap_within_day(minutes));
        }
    });

    let on_pointer_up = Callback::new(move |_: ()| {
        let Some((event_id, day_idx)) = dragging.get_untracked() else {
            return;
        };
        let moved = drag_moved.get_untracked();
        set_dragging.set(None);

        if !moved {
            on_event_select.run(event_id);
            return;
        }

        let Some(layout) = layouts
            .get_untracked()
            .into_iter()
            .find(|l| l.event.id == event_id)
        else {
            return;
        };

        let start_dt = match parse_naive(&layout.event.start_at) {
            Some(v) => v,
            None => return,
        };
        let end_dt = match parse_naive(&layout.event.end_at) {
            Some(v) => v,
            None => return,
        };
        let duration = duration_minutes(start_dt, end_dt);
        let week = week_start.get_untracked();
        let total_minutes = day_idx * minutes_per_day() + drag_offset.get_untracked();
        let new_start = slot_to_datetime(week, total_minutes);
        let new_end = new_start + Duration::minutes(duration as i64);

        if format_naive(new_start) == layout.event.start_at {
            return;
        }

        let api = api.clone();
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
            if let Ok(updated) = api.event_update(&event_id, &body).await {
                on_events_change.run(update_event_list(events.get_untracked(), updated));
            }
        });
    });

    view! {
        <div
            class="cal-week-grid relative select-none touch-none"
            on:pointermove=move |ev: ev::PointerEvent| on_pointer_move.run(ev.client_y() as f64)
            on:pointerup=move |_| on_pointer_up.run(())
            on:pointercancel=move |_| {
                set_dragging.set(None);
            }
        >
            <div class="cal-week-head">
                <div class="cal-week-gutter"></div>
                {(0..7).map(|i| {
                    let day = move || week_start.get() + Duration::days(i);
                    view! {
                        <div class="cal-week-day-head">{move || day_label(day())}</div>
                    }
                }).collect_view()}
            </div>

            <div class="cal-week-body">
                <div class="cal-week-times">
                    {(DAY_START_HOUR..DAY_END_HOUR).map(|hour| view! {
                        <div class="cal-week-time-label" style=format!("height: {}px", SLOT_HEIGHT * 2.0)>
                            {format!("{hour:02}:00")}
                        </div>
                    }).collect_view()}
                </div>

                <div class="cal-week-columns" id="cal-week-grid">
                    {(0..7).map(|_day| {
                        view! {
                            <div class="cal-week-column">
                                {(0..SLOTS_PER_DAY).map(|_| view! {
                                    <div class="cal-week-slot" style=format!("height: {SLOT_HEIGHT}px")></div>
                                }).collect_view()}
                            </div>
                        }
                    }).collect_view()}

                    <div class="cal-week-events">
                        {move || {
                            let week = week_start.get();
                            layouts.get().into_iter().map(|layout| {
                            let id = layout.event.id.clone();
                            let title = layout.event.title.clone();
                            let start_at = layout.event.start_at.clone();
                            let color = layout.color.clone();
                            let day_idx = layout.day_index;
                            let top = layout.top_px;
                            let height = layout.height_px;
                            let id_for_drag = id.clone();
                            let is_dragging = move || {
                                dragging
                                    .get()
                                    .as_ref()
                                    .is_some_and(|(drag_id, _)| drag_id == &id_for_drag)
                            };
                            let id_for_selected = id.clone();
                            let is_selected = move || {
                                selected_event_id
                                    .get()
                                    .as_deref()
                                    .is_some_and(|sel| sel == id_for_selected.as_str())
                            };
                            let id_for_display = id.clone();
                            let display_top = move || {
                                if dragging
                                    .get()
                                    .as_ref()
                                    .is_some_and(|(drag_id, _)| drag_id == &id_for_display)
                                {
                                    (drag_offset.get() as f64 / SLOT_MINUTES as f64) * SLOT_HEIGHT
                                } else {
                                    top
                                }
                            };
                            view! {
                                <div
                                    class="cal-event-block"
                                    class:cal-event-block--dragging=is_dragging
                                    class:cal-event-block--selected=is_selected
                                    style=move || format!(
                                        "top: {}px; height: {}px; left: calc({day_idx} * 100% / 7 + 0.2rem); width: calc(100% / 7 - 0.4rem); --event-color: {color}",
                                        display_top(),
                                        height
                                    )
                                    on:pointerdown=move |ev: ev::PointerEvent| {
                                        ev.prevent_default();
                                        if let Some(dt) = parse_naive(&start_at) {
                                            let day_idx = day_index(week, dt).unwrap_or(0);
                                            on_pointer_down.run((
                                                id.clone(),
                                                day_idx,
                                                snap_within_day(minutes_within_day(dt)),
                                                ev.client_y() as f64,
                                            ));
                                        }
                                    }
                                >
                                    <span class="cal-event-title">{title}</span>
                                </div>
                            }
                        }).collect_view()
                        }}
                    </div>
                </div>
            </div>
        </div>
    }
}

fn grid_element() -> Option<web_sys::HtmlElement> {
    web_sys::window()?
        .document()?
        .get_element_by_id("cal-week-grid")?
        .dyn_into()
        .ok()
}

fn update_event_list(mut list: Vec<EventResponse>, updated: EventResponse) -> Vec<EventResponse> {
    if let Some(item) = list.iter_mut().find(|e| e.id == updated.id) {
        *item = updated;
    }
    list
}