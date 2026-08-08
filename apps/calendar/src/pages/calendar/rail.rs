use chrono::{Datelike, Duration, NaiveDate};
use leptos::ev;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

use super::notion_colors;
use super::settings::SettingsCtx;
use super::time::{is_today, month_grid_start, month_label, parse_naive, today_naive};
use crate::api::{CalendarResponse, EventResponse};
use crate::components::lucide::{ChevronLeft, ChevronRight, Plus};
use crate::i18n::translate;

const ICON_MD: &str = "cal-lucide";

fn events_today_for_calendar(calendar_id: &str, events: &[EventResponse]) -> u32 {
    let today = today_naive();
    events
        .iter()
        .filter(|e| {
            e.calendar_id == calendar_id
                && parse_naive(&e.start_at)
                    .map(|dt| dt.date() == today)
                    .unwrap_or(false)
        })
        .count() as u32
}

fn focus_nav_trigger() {
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    if let Some(el) = doc.get_element_by_id("cal-nav-trigger")
        && let Ok(btn) = el.dyn_into::<web_sys::HtmlElement>()
    {
        let _ = btn.focus();
    }
}

fn focusable_in(root: &web_sys::Element) -> Vec<web_sys::HtmlElement> {
    let Ok(list) = root.query_selector_all(
        "button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex='-1'])",
    ) else {
        return Vec::new();
    };
    (0..list.length())
        .filter_map(|i| {
            list.item(i)
                .and_then(|n| n.dyn_into::<web_sys::HtmlElement>().ok())
        })
        .collect()
}

#[component]
fn CalendarRow(
    id: String,
    name: String,
    color: String,
    checked: bool,
    today_count: u32,
    index: usize,
    drag_over: ReadSignal<Option<usize>>,
    set_drag_over: WriteSignal<Option<usize>>,
    on_toggle: Callback<String>,
    on_reorder: Callback<(usize, usize)>,
) -> impl IntoView {
    let dot_style = notion_colors::dot_style(&color);
    let id_toggle = id.clone();
    let display_name = name.clone();

    view! {
        <button
            type="button"
            class="cal-nav-cal-row"
            class:cal-nav-cal-row--off=!checked
            class:cal-nav-cal-row--drag-over=move || drag_over.get() == Some(index)
            title=display_name
            aria-pressed=checked
            draggable="true"
            on:click=move |_| on_toggle.run(id_toggle.clone())
            on:dragstart=move |ev: ev::DragEvent| {
                ev.stop_propagation();
                if let Some(dt) = ev.data_transfer() {
                    let _ = dt.set_data("text/plain", &index.to_string());
                    dt.set_effect_allowed("move");
                }
            }
            on:dragover=move |ev: ev::DragEvent| {
                ev.prevent_default();
                ev.stop_propagation();
                set_drag_over.set(Some(index));
            }
            on:dragleave=move |_| {
                if drag_over.get_untracked() == Some(index) {
                    set_drag_over.set(None);
                }
            }
            on:drop=move |ev: ev::DragEvent| {
                ev.prevent_default();
                ev.stop_propagation();
                set_drag_over.set(None);
                if let Some(from) = ev
                    .data_transfer()
                    .and_then(|dt| dt.get_data("text/plain").ok())
                    .and_then(|s| s.parse::<usize>().ok())
                    && from != index
                {
                    on_reorder.run((from, index));
                }
            }
        >
            <span class="cal-nav-dot" style=dot_style aria-hidden="true"></span>
            <span class="cal-nav-cal-name">{name}</span>
            <Show when=move || { today_count > 0 }>
                <span class="cal-nav-cal-badge" aria-label=format!("{today_count} events today")>
                    {today_count.to_string()}
                </span>
            </Show>
            <span
                class="cal-mini-switch"
                class:cal-mini-switch--on=checked
                aria-hidden="true"
            >
                <span class="cal-mini-switch-knob"></span>
            </span>
        </button>
    }
}

#[component]
pub fn CalendarRail(
    open: ReadSignal<bool>,
    calendars: ReadSignal<Vec<CalendarResponse>>,
    calendar_order: ReadSignal<Vec<String>>,
    visible_calendars: ReadSignal<Vec<String>>,
    events: ReadSignal<Vec<EventResponse>>,
    range_start: ReadSignal<NaiveDate>,
    on_range_start: Callback<NaiveDate>,
    on_toggle_calendar: Callback<String>,
    on_reorder_calendars: Callback<(usize, usize)>,
    on_add_calendar: Callback<()>,
    on_close: Callback<()>,
) -> impl IntoView {
    let settings = SettingsCtx::use_ctx();
    let (view_month, set_view_month) = signal(range_start.get_untracked());
    let (focused_day, set_focused_day) = signal(range_start.get_untracked());
    let (drag_over, set_drag_over) = signal::<Option<usize>>(None);
    let panel_ref = NodeRef::<leptos::html::Aside>::new();
    let was_open = StoredValue::new(false);

    Effect::new(move |_| {
        let start = range_start.get();
        set_view_month.set(NaiveDate::from_ymd_opt(start.year(), start.month(), 1).unwrap());
        set_focused_day.set(start);
    });

    Effect::new(move |_| {
        let focused = focused_day.get();
        let target = NaiveDate::from_ymd_opt(focused.year(), focused.month(), 1).unwrap();
        if view_month.get_untracked() != target {
            set_view_month.set(target);
        }
    });

    Effect::new(move |_| {
        let is_open = open.get();
        if is_open {
            let panel = panel_ref;
            spawn_local(async move {
                gloo_timers::future::TimeoutFuture::new(60).await;
                if let Some(panel) = panel.get() {
                    let el: web_sys::Element = panel.into();
                    if let Ok(Some(btn)) = el.query_selector(".cal-sheet-close")
                        && let Ok(btn) = btn.dyn_into::<web_sys::HtmlElement>()
                    {
                        let _ = btn.focus();
                    }
                }
            });
        } else if was_open.get_value() {
            focus_nav_trigger();
        }
        was_open.set_value(is_open);
    });

    Effect::new(move |_| {
        if !open.get() {
            return;
        }
        let Some(panel) = panel_ref.get() else {
            return;
        };
        let panel_el: web_sys::Element = panel.into();
        let panel_trap = panel_el.clone();
        let on_close_cb = on_close;

        let trap = Closure::<dyn Fn(ev::KeyboardEvent)>::new(move |ev: ev::KeyboardEvent| {
            if ev.key() == "Escape" {
                ev.prevent_default();
                on_close_cb.run(());
                return;
            }
            if ev.key() != "Tab" {
                return;
            }
            let focusable = focusable_in(&panel_trap);
            if focusable.is_empty() {
                return;
            }
            let active_el = web_sys::window()
                .and_then(|w| w.document())
                .and_then(|d| d.active_element())
                .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok());
            let current_idx = active_el
                .and_then(|active| focusable.iter().position(|f| f == &active))
                .unwrap_or(0);
            ev.prevent_default();
            let next = if ev.shift_key() {
                if current_idx == 0 {
                    focusable.len() - 1
                } else {
                    current_idx - 1
                }
            } else if current_idx + 1 >= focusable.len() {
                0
            } else {
                current_idx + 1
            };
            let _ = focusable[next].focus();
        });

        let _ = panel_el.add_event_listener_with_callback("keydown", trap.as_ref().unchecked_ref());
        trap.forget();
    });

    let week_starts_monday = Signal::derive(move || settings.read().get().week_starts_monday);

    view! {
        <aside
            id="cal-nav-panel"
            node_ref=panel_ref
            class="cal-nav-panel cal-popup-panel cal-popup-panel--left cal-popup-panel--glass"
            class:cal-popup-panel--open=move || open.get()
            role="dialog"
            aria-modal="true"
            aria-label=move || translate("calendar.sidebar.title")
            aria-hidden=move || !open.get()
        >
            <div class="cal-popup-panel-head">
                <p class="cal-popup-panel-title">{move || translate("calendar.sidebar.title")}</p>
            </div>

            <div class="cal-popup-panel-scroll cal-nav-scroll">
                <section class="cal-nav-section">
                    <h3 class="cal-nav-section-title">{move || translate("calendar.sidebar.date")}</h3>
                    <div class="cal-nav-month-head">
                        <button
                            type="button"
                            class="cal-nav-icon-btn"
                            on:click=move |_| {
                                set_view_month.update(|m| *m -= Duration::days(m.day0() as i64 + 1));
                            }
                            aria-label="Previous month"
                        >
                            <ChevronLeft class=ICON_MD />
                        </button>
                        <span class="cal-nav-month-label">{move || month_label(view_month.get())}</span>
                        <button
                            type="button"
                            class="cal-nav-icon-btn"
                            on:click=move |_| {
                                let next = view_month.get_untracked() + Duration::days(32);
                                set_view_month.set(
                                    NaiveDate::from_ymd_opt(next.year(), next.month(), 1).unwrap(),
                                );
                            }
                            aria-label="Next month"
                        >
                            <ChevronRight class=ICON_MD />
                        </button>
                    </div>
                    <div
                        class="cal-nav-month-grid"
                        role="grid"
                        aria-label="Date picker"
                        tabindex="-1"
                        on:keydown=move |ev: ev::KeyboardEvent| {
                            match ev.key().as_str() {
                                "ArrowLeft" => {
                                    ev.prevent_default();
                                    set_focused_day.update(|d| *d -= Duration::days(1));
                                }
                                "ArrowRight" => {
                                    ev.prevent_default();
                                    set_focused_day.update(|d| *d += Duration::days(1));
                                }
                                "ArrowUp" => {
                                    ev.prevent_default();
                                    set_focused_day.update(|d| *d -= Duration::days(7));
                                }
                                "ArrowDown" => {
                                    ev.prevent_default();
                                    set_focused_day.update(|d| *d += Duration::days(7));
                                }
                                "Enter" | " " => {
                                    ev.prevent_default();
                                    on_range_start.run(focused_day.get_untracked());
                                }
                                _ => {}
                            }
                        }
                    >
                        {move || {
                            let labels: [&str; 7] = if week_starts_monday.get() {
                                ["M", "T", "W", "T", "F", "S", "S"]
                            } else {
                                ["S", "M", "T", "W", "T", "F", "S"]
                            };
                            labels.into_iter().map(|d| view! {
                                <span class="cal-nav-dow" role="columnheader">{d}</span>
                            }).collect_view()
                        }}
                        {move || {
                            let month = view_month.get();
                            let selected = range_start.get();
                            let focused = focused_day.get();
                            let grid_start = month_grid_start(month, week_starts_monday.get());
                            (0..42).map(|i| {
                                let day = grid_start + Duration::days(i);
                                let in_month = day.month() == month.month();
                                let today = is_today(day);
                                let is_selected = day == selected;
                                let is_focused = day == focused;
                                let mut class = String::from("cal-nav-day");
                                if is_selected {
                                    class.push_str(" cal-nav-day--selected");
                                } else if today {
                                    class.push_str(" cal-nav-day--today");
                                } else if !in_month {
                                    class.push_str(" cal-nav-day--muted");
                                }
                                if is_focused && !is_selected {
                                    class.push_str(" cal-nav-day--focused");
                                }
                                view! {
                                    <button
                                        type="button"
                                        class=class
                                        role="gridcell"
                                        aria-label=format!("{}", day.format("%B %d, %Y"))
                                        aria-selected=is_selected
                                        tabindex=if is_focused { 0 } else { -1 }
                                        on:click=move |_| {
                                            set_focused_day.set(day);
                                            on_range_start.run(day);
                                        }
                                        on:focus=move |_| set_focused_day.set(day)
                                    >
                                        {day.day()}
                                    </button>
                                }
                            }).collect_view()
                        }}
                    </div>
                    <button
                        type="button"
                        class="cal-nav-today-link"
                        on:click=move |_| on_range_start.run(today_naive())
                    >
                        {move || translate("calendar.today")}
                    </button>
                </section>

                <section class="cal-nav-section">
                    <h3 class="cal-nav-section-title">{move || translate("calendar.sidebar.calendars")}</h3>
                    {move || {
                        let order = calendar_order.get();
                        let cals = calendars.get();
                        let visible = visible_calendars.get();
                        let evts = events.get();

                        let sorted: Vec<_> = order
                            .iter()
                            .filter_map(|id| cals.iter().find(|c| &c.id == id).cloned())
                            .chain(cals.iter().filter(|c| !order.contains(&c.id)).cloned())
                            .collect();

                        if sorted.is_empty() {
                            return view! {
                                <p class="cal-nav-empty">{translate("calendar.sidebar.no_calendars")}</p>
                            }.into_any();
                        }

                        sorted
                            .into_iter()
                            .enumerate()
                            .map(|(index, cal)| {
                                let checked = visible.iter().any(|v| v == &cal.id);
                                let today_count = events_today_for_calendar(&cal.id, &evts);
                                view! {
                                    <CalendarRow
                                        id=cal.id.clone()
                                        name=cal.name.clone()
                                        color=cal.color.clone()
                                        checked=checked
                                        today_count=today_count
                                        index=index
                                        drag_over=drag_over
                                        set_drag_over=set_drag_over
                                        on_toggle=on_toggle_calendar
                                        on_reorder=on_reorder_calendars
                                    />
                                }
                            })
                            .collect_view()
                            .into_any()
                    }}
                </section>
            </div>

            <div class="cal-popup-panel-foot">
                <button
                    type="button"
                    class="cal-nav-new-cal cal-nav-new-cal--white"
                    on:click=move |_| on_add_calendar.run(())
                >
                    <Plus class="cal-lucide cal-lucide--on-dark" />
                    <span>{move || translate("calendar.new_calendar")}</span>
                </button>
            </div>
        </aside>
    }
}
