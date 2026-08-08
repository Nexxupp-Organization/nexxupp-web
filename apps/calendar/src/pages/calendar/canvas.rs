use std::collections::HashMap;

use chrono::NaiveDate;
use leptos::prelude::*;

use super::next_meeting::NextMeetingWidget;
use super::settings::CalendarSettings;
use super::time::GridRange;
use super::timeline_view::TimelineView;
use super::view_state::{CalViewMode, TimeZoom};
use crate::api::EventResponse;

#[component]
pub fn CalendarCanvas(
    view_mode: ReadSignal<CalViewMode>,
    range_start: ReadSignal<NaiveDate>,
    num_days: Signal<i32>,
    events: ReadSignal<Vec<EventResponse>>,
    calendar_colors: Signal<HashMap<String, String>>,
    selected_event_ids: ReadSignal<Vec<String>>,
    selected_slot: ReadSignal<Option<(i32, i32)>>,
    focus_mode: ReadSignal<bool>,
    on_slot_select: Callback<(i32, i32)>,
    on_events_change: Callback<Vec<EventResponse>>,
    on_event_select: Callback<String>,
    on_multi_select: Callback<Vec<String>>,
    on_create_draft: Callback<GridRange>,
    on_day_select: Callback<chrono::NaiveDate>,
    settings: ReadSignal<CalendarSettings>,
) -> impl IntoView {
    let time_zoom = RwSignal::new(TimeZoom::default());
    Effect::new(move |_| {
        let zoom = settings.get().time_zoom;
        time_zoom.set(TimeZoom(zoom));
    });
    let muted_calendars = RwSignal::new(std::collections::HashSet::<String>::new());
    let isolated_calendar = RwSignal::new(None::<String>);
    let conflict_aware = RwSignal::new(false);
    Effect::new(move |_| {
        conflict_aware.set(settings.get().conflict_aware);
    });
    let busy_events = events;

    view! {
        <div
            class="cal-canvas"
            class:cal-canvas--focus=move || focus_mode.get()
        >
            <div class="cal-dash-strip">
                <NextMeetingWidget events=events />
            </div>

            <TimelineView
                view_mode=view_mode
                range_start=range_start
                num_days=num_days
                time_zoom=time_zoom
                focus_mode=focus_mode
                events=events
                calendar_colors=calendar_colors
                muted_calendars=muted_calendars.read_only()
                isolated_calendar=isolated_calendar.read_only()
                selected_event_ids=selected_event_ids
                selected_slot=selected_slot
                conflict_aware=conflict_aware.read_only()
                settings=settings
                busy_events=busy_events
                on_slot_select=on_slot_select
                on_events_change=on_events_change
                on_event_select=on_event_select
                on_multi_select=on_multi_select
                on_create_draft=on_create_draft
                on_day_select=on_day_select
            />
        </div>
    }
}
