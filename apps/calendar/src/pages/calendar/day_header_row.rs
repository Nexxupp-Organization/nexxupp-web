use chrono::{Duration, NaiveDate};
use leptos::prelude::*;

use super::time::{day_head_label, is_today};

/// Weekday + date pills above the time grid (Mon 14, Tue 15, …).
#[component]
pub fn DayHeaderRow(
    range_start: ReadSignal<NaiveDate>,
    num_days: Signal<i32>,
    isolated_calendar: ReadSignal<Option<String>>,
) -> impl IntoView {
    view! {
        <div class="cal-nc-timeline-head">
            <div class="cal-nc-time-gutter" aria-hidden="true"></div>
            <div class="cal-nc-days-head" role="row">
                {move || {
                    let days = num_days.get();
                    let start = range_start.get();
                    let iso = isolated_calendar.get();
                    (0..days).map(|i| {
                        let day = start + Duration::days(i as i64);
                        let today = is_today(day);
                        let faded = iso.is_some();
                        let (weekday, date_num) = day_head_label(day);
                        let aria_label = format!("{weekday} {date_num}");
                        view! {
                            <div
                                class="cal-nc-day-head"
                                class:cal-nc-day-head--today=today
                                class:opacity-40=faded
                                role="columnheader"
                                aria-label=aria_label
                            >
                                <span class="cal-nc-day-name">{weekday}</span>
                                <span class="cal-nc-day-num">{date_num}</span>
                            </div>
                        }
                    }).collect_view()
                }}
            </div>
        </div>
    }
}
