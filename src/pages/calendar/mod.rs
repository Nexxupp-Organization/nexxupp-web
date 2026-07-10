mod forms;
mod panels;
mod time;
mod week_view;

use chrono::Duration;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;

use self::time::{default_event_range, format_naive, monday_of, today_naive, week_range, week_title};
use self::panels::CalendarToolsPanel;
use self::week_view::WeekView;
use crate::api::{
    ApiClient, CalendarResponse, CreateCalendarRequest, CreateEventRequest, EventResponse,
    ProductUserStatus, UserProductsResponse,
};
use crate::auth_session::AuthSession;
use crate::components::{Draggable, DraggableItem, DraggableZone};
use crate::i18n::{set_document_title, I18n, translate};
use crate::soft_load::{await_min_skeleton, loading_started};

const CALENDAR_SHELL: &str = "w-full max-w-[1400px] mx-auto px-4 sm:px-6 md:px-8 lg:px-[22px]";
const CALENDAR_STYLES: &str = r#"
.cal-editorial {
  --cal-mono: "IBM Plex Mono", ui-monospace, monospace;
}
.cal-sidebar {
  width: 100%;
  max-width: 16rem;
  flex-shrink: 0;
}
.cal-sidebar-item {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  font-size: 0.875rem;
  font-weight: 500;
  color: var(--color-sage-dark);
}
.cal-sidebar-item--active {
  border-color: color-mix(in srgb, var(--color-brand) 45%, var(--color-line));
  background: color-mix(in srgb, var(--color-brand) 6%, var(--color-canvas));
}
.cal-color-dot {
  width: 0.65rem;
  height: 0.65rem;
  border-radius: 999px;
  flex-shrink: 0;
}
.cal-toolbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem 1rem;
  margin-bottom: 1rem;
}
.cal-toolbar-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
}
.cal-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 2.5rem;
  padding: 0.45rem 0.9rem;
  border-radius: 0.65rem;
  border: 1px solid var(--color-line);
  background: var(--color-canvas);
  font-size: 0.8125rem;
  font-weight: 500;
  color: var(--color-sage-dark);
  transition: border-color 150ms ease, background 150ms ease;
}
.cal-btn:hover {
  border-color: color-mix(in srgb, var(--color-brand) 35%, var(--color-line));
}
.cal-btn--primary {
  background: var(--color-brand);
  border-color: var(--color-brand);
  color: var(--color-canvas-muted);
}
.cal-week-grid {
  border: 1px solid var(--color-line);
  border-radius: 1rem;
  background: var(--color-canvas-muted);
  overflow: hidden;
}
.cal-week-head {
  display: grid;
  grid-template-columns: 3.5rem repeat(7, minmax(0, 1fr));
  border-bottom: 1px solid var(--color-line);
  background: var(--color-canvas);
}
.cal-week-gutter {
  border-right: 1px solid var(--color-line);
}
.cal-week-day-head {
  padding: 0.65rem 0.5rem;
  font-family: var(--cal-mono);
  font-size: 0.6875rem;
  font-weight: 600;
  letter-spacing: 0.04em;
  text-transform: uppercase;
  color: var(--color-sage-light);
  border-right: 1px solid var(--color-line);
  text-align: center;
}
.cal-week-day-head:last-child {
  border-right: none;
}
.cal-week-body {
  display: grid;
  grid-template-columns: 3.5rem 1fr;
  min-height: 32rem;
  max-height: calc(100vh - 14rem);
  overflow: auto;
}
.cal-week-times {
  border-right: 1px solid var(--color-line);
  background: var(--color-canvas);
}
.cal-week-time-label {
  padding: 0 0.35rem;
  font-family: var(--cal-mono);
  font-size: 0.625rem;
  color: var(--color-sage-faint);
  text-align: right;
  border-bottom: 1px solid color-mix(in srgb, var(--color-line) 55%, transparent);
}
.cal-week-columns {
  display: grid;
  grid-template-columns: repeat(7, minmax(0, 1fr));
  position: relative;
}
.cal-week-column {
  border-right: 1px solid color-mix(in srgb, var(--color-line) 55%, transparent);
}
.cal-week-column:last-child {
  border-right: none;
}
.cal-week-slot {
  border-bottom: 1px solid color-mix(in srgb, var(--color-line) 35%, transparent);
}
.cal-week-events {
  position: absolute;
  inset: 0;
  pointer-events: none;
}
.cal-event-block {
  position: absolute;
  left: 0.2rem;
  right: 0.2rem;
  border-radius: 0.45rem;
  padding: 0.2rem 0.45rem;
  background: color-mix(in srgb, var(--event-color) 88%, white);
  border: 1px solid color-mix(in srgb, var(--event-color) 70%, black);
  color: var(--color-canvas-muted);
  font-size: 0.6875rem;
  font-weight: 600;
  line-height: 1.25;
  overflow: hidden;
  pointer-events: auto;
  cursor: grab;
  z-index: 1;
}
.cal-event-block--dragging {
  opacity: 0.85;
  cursor: grabbing;
  z-index: 5;
  box-shadow: 0 8px 24px color-mix(in srgb, var(--color-brand) 18%, transparent);
}
.cal-event-title {
  display: block;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.cal-event-block--selected {
  outline: 2px solid color-mix(in srgb, var(--color-brand) 70%, white);
  outline-offset: 1px;
  z-index: 2;
}
.cal-test-panel {
  margin-top: 2rem;
  padding: 1.25rem;
  border: 1px solid var(--color-line);
  border-radius: 1rem;
  background: var(--color-canvas);
}
.cal-test-heading {
  font-size: 1.125rem;
  font-weight: 600;
  color: var(--color-hero);
  margin-bottom: 0.35rem;
}
.cal-test-lead {
  font-size: 0.8125rem;
  color: var(--color-sage-light);
  margin-bottom: 1rem;
  line-height: 1.5;
}
.cal-test-section {
  border-top: 1px solid color-mix(in srgb, var(--color-line) 60%, transparent);
  padding: 0.75rem 0;
}
.cal-test-section:first-of-type {
  border-top: none;
}
.cal-test-summary {
  cursor: pointer;
  font-size: 0.875rem;
  font-weight: 600;
  color: var(--color-sage-dark);
  list-style: none;
}
.cal-test-summary::-webkit-details-marker {
  display: none;
}
.cal-test-body {
  margin-top: 0.75rem;
  display: flex;
  flex-direction: column;
  gap: 0.65rem;
}
.cal-test-field {
  display: flex;
  flex-direction: column;
  gap: 0.3rem;
}
.cal-test-label {
  font-family: var(--cal-mono);
  font-size: 0.625rem;
  font-weight: 600;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  color: var(--color-sage-faint);
}
.cal-test-input {
  width: 100%;
  min-height: 2.25rem;
  padding: 0.4rem 0.6rem;
  border-radius: 0.5rem;
  border: 1px solid var(--color-line);
  background: var(--color-canvas-muted);
  font-size: 0.8125rem;
  color: var(--color-sage-dark);
}
.cal-test-textarea {
  min-height: 4.5rem;
  resize: vertical;
}
.cal-test-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 0.45rem;
}
.cal-test-feedback {
  font-size: 0.8125rem;
  color: var(--color-brand);
  background: color-mix(in srgb, var(--color-brand) 8%, var(--color-canvas));
  border: 1px solid color-mix(in srgb, var(--color-brand) 20%, var(--color-line));
  border-radius: 0.5rem;
  padding: 0.5rem 0.65rem;
  white-space: pre-wrap;
}
.cal-test-feedback--error {
  color: #9b2c2c;
  background: color-mix(in srgb, #c53030 8%, var(--color-canvas));
  border-color: color-mix(in srgb, #c53030 25%, var(--color-line));
}
.cal-test-list {
  list-style: none;
  padding: 0;
  margin: 0;
  display: flex;
  flex-direction: column;
  gap: 0.35rem;
}
.cal-test-list-item,
.cal-test-list-empty {
  font-size: 0.8125rem;
  color: var(--color-sage);
  padding: 0.35rem 0.5rem;
  border-radius: 0.4rem;
  background: var(--color-canvas-muted);
}
.cal-test-link {
  font-size: 0.75rem;
  color: var(--color-brand);
  text-decoration: underline;
  cursor: pointer;
  background: none;
  border: none;
  padding: 0;
}
.cal-test-check {
  display: flex;
  align-items: center;
  gap: 0.4rem;
  font-size: 0.8125rem;
  color: var(--color-sage);
}
.cal-test-file {
  font-size: 0.8125rem;
  color: var(--color-sage-light);
}
"#;

#[component]
fn CalendarStyles() -> impl IntoView {
    view! { <style>{CALENDAR_STYLES}</style> }
}

#[component]
pub fn CalendarPage() -> impl IntoView {
    let i18n = I18n::use_ctx();
    let api = expect_context::<ApiClient>();
    let session = AuthSession::use_ctx();

    let (gate_loading, set_gate_loading) = signal(true);
    let (product_enabled, set_product_enabled) = signal(false);
    let (calendars, set_calendars) = signal::<Vec<CalendarResponse>>(Vec::new());
    let (selected_id, set_selected_id) = signal::<Option<String>>(None);
    let (events, set_events) = signal::<Vec<EventResponse>>(Vec::new());
    let (page_loading, set_page_loading) = signal(true);
    let (page_error, set_page_error) = signal(false);
    let (week_start, set_week_start) = signal(monday_of(today_naive()));
    let (reload, set_reload) = signal(0u32);
    let (selected_event_id, set_selected_event_id) = signal::<Option<String>>(None);

    // Product + auth gate
    Effect::new({
        let api = api.clone();
        move |_| {
            if session.checking.get() {
                return;
            }
            if !session.logged_in.get() {
                set_gate_loading.set(false);
                set_product_enabled.set(false);
                return;
            }
            let api = api.clone();
            set_gate_loading.set(true);
            spawn_local(async move {
                let enabled = api
                    .my_products()
                    .await
                    .ok()
                    .map(|r| product_calendar_enabled(&r))
                    .unwrap_or(false);
                set_product_enabled.set(enabled);
                set_gate_loading.set(false);
            });
        }
    });

    // Load calendars + events
    Effect::new({
        let api = api.clone();
        move |_| {
            let _ = reload.get();
            if !session.logged_in.get() || !product_enabled.get() {
                set_page_loading.set(false);
                return;
            }
            let api = api.clone();
            let week = week_start.get();
            set_page_loading.set(true);
            set_page_error.set(false);
            let started = loading_started();
            spawn_local(async move {
                match api.calendar_list(None).await {
                    Ok(list) => {
                        let active = selected_id.get_untracked().or_else(|| {
                            list.first().map(|c| c.id.clone())
                        });
                        if let Some(id) = active.clone() {
                            set_selected_id.set(Some(id.clone()));
                            let (start, end) = week_range(week);
                            if let Ok(evts) = api.calendar_events(&id, &start, &end, None).await
                            {
                                set_events.set(evts);
                            } else {
                                set_events.set(Vec::new());
                            }
                        }
                        set_calendars.set(list);
                    }
                    Err(_) => set_page_error.set(true),
                }
                await_min_skeleton(started).await;
                set_page_loading.set(false);
            });
        }
    });

    // Reload events when week or selection changes
    Effect::new({
        let api = api.clone();
        move |_| {
            let week = week_start.get();
            let cal_id = selected_id.get();
            if cal_id.is_none() || !product_enabled.get() || !session.logged_in.get() {
                return;
            }
            let api = api.clone();
            let id = cal_id.unwrap();
            spawn_local(async move {
                let (start, end) = week_range(week);
                if let Ok(evts) = api.calendar_events(&id, &start, &end, None).await {
                    set_events.set(evts);
                }
            });
        }
    });

    let create_calendar = Callback::new({
        let api = api.clone();
        move |_: ()| {
            let api = api.clone();
            spawn_local(async move {
                let body = CreateCalendarRequest {
                    name: "My calendar".to_string(),
                    color: Some("#2B3C21".to_string()),
                    description: None,
                };
                if api.calendar_create(&body).await.is_ok() {
                    set_reload.update(|n| *n += 1);
                }
            });
        }
    });

    Effect::new(move |_| {
        let page_title = translate(i18n.locale.get(), "calendar.title");
        set_document_title(&format!("{page_title} | Nexxupp"));
    });

    let create_event = Callback::new({
        let api = api.clone();
        move |_: ()| {
            let Some(cal_id) = selected_id.get_untracked() else {
                return;
            };
            let week = week_start.get_untracked();
            let (start, end) = default_event_range(week);
            let api = api.clone();
            spawn_local(async move {
                let body = CreateEventRequest {
                    title: "New event".to_string(),
                    description: None,
                    location: None,
                    color: None,
                    notes: None,
                    start_at: format_naive(start),
                    end_at: format_naive(end),
                    is_all_day: false,
                    timezone: "UTC".to_string(),
                    recurrence: None,
                };
                if api.calendar_create_event(&cal_id, &body).await.is_ok() {
                    set_reload.update(|n| *n += 1);
                }
            });
        }
    });

    view! {
        <section class="cal-editorial w-full overflow-x-hidden">
            <CalendarStyles />
            <div class=format!("{CALENDAR_SHELL} pt-16 sm:pt-20 pb-10 md:pb-14")>
                {move || if session.checking.get() || gate_loading.get() {
                    view! {
                        <div class="animate-pulse space-y-4 max-w-lg">
                            <div class="h-8 w-48 bg-line/40 rounded-lg"></div>
                            <div class="h-4 w-full bg-line/30 rounded"></div>
                        </div>
                    }.into_any()
                } else if !session.logged_in.get() {
                    view! {
                        <GatePanel
                            title_key="calendar.gate.auth_title"
                            body_key="calendar.gate.auth_body"
                            action_key="calendar.gate.login"
                            action_href=move || i18n.localize("/auth")
                        />
                    }.into_any()
                } else if !product_enabled.get() {
                    view! {
                        <GatePanel
                            title_key="calendar.gate.product_title"
                            body_key="calendar.gate.product_body"
                            action_key="calendar.gate.enable"
                            action_href=move || i18n.localize("/enable")
                        />
                    }.into_any()
                } else if page_loading.get() {
                    view! {
                        <div class="animate-pulse h-96 rounded-2xl bg-line/25"></div>
                    }.into_any()
                } else if page_error.get() {
                    view! {
                        <GatePanelRetry on_retry=Callback::new(move |_: ()| set_reload.update(|n| *n += 1)) />
                    }.into_any()
                } else {
                    view! {
                        <div class="flex flex-col lg:flex-row gap-6 lg:gap-8">
                            <aside class="cal-sidebar space-y-4">
                                <div>
                                    <h1 class="text-2xl sm:text-3xl font-semibold text-hero">
                                        {move || translate(i18n.locale.get(), "calendar.title")}
                                    </h1>
                                    <p class="text-sm text-sage-light mt-1">
                                        {move || translate(i18n.locale.get(), "calendar.subtitle")}
                                    </p>
                                </div>

                                <button type="button" class="cal-btn cal-btn--primary w-full" on:click=move |_| create_calendar.run(())>
                                    {move || translate(i18n.locale.get(), "calendar.new_calendar")}
                                </button>

                                <Draggable>
                                    <DraggableZone>
                                        <CalendarSidebar
                                            calendars=calendars
                                            selected_id=selected_id
                                            on_select=Callback::new(move |id| set_selected_id.set(Some(id)))
                                        />
                                    </DraggableZone>
                                </Draggable>
                            </aside>

                            <div class="flex-1 min-w-0">
                                <div class="cal-toolbar">
                                    <h2 class="text-lg font-semibold text-hero tabular-nums">
                                        {move || week_title(week_start.get())}
                                    </h2>
                                    <div class="cal-toolbar-actions">
                                        <button
                                            type="button"
                                            class="cal-btn"
                                            on:click=move |_| set_week_start.update(|d| *d -= Duration::weeks(1))
                                        >
                                            {move || translate(i18n.locale.get(), "calendar.prev_week")}
                                        </button>
                                        <button
                                            type="button"
                                            class="cal-btn"
                                            on:click=move |_| set_week_start.set(monday_of(today_naive()))
                                        >
                                            {move || translate(i18n.locale.get(), "calendar.today")}
                                        </button>
                                        <button
                                            type="button"
                                            class="cal-btn"
                                            on:click=move |_| set_week_start.update(|d| *d += Duration::weeks(1))
                                        >
                                            {move || translate(i18n.locale.get(), "calendar.next_week")}
                                        </button>
                                        <button type="button" class="cal-btn cal-btn--primary" on:click=move |_| create_event.run(())>
                                            {move || translate(i18n.locale.get(), "calendar.new_event")}
                                        </button>
                                    </div>
                                </div>

                                {move || if selected_id.get().is_some() {
                                    view! {
                                        <WeekView
                                            week_start=week_start
                                            events=events
                                            selected_event_id=selected_event_id
                                            on_events_change=Callback::new(move |evts| set_events.set(evts))
                                            on_event_select=Callback::new(move |id| set_selected_event_id.set(Some(id)))
                                        />
                                        <CalendarToolsPanel
                                            calendar_id=selected_id
                                            selected_event_id=selected_event_id
                                            week_start=week_start
                                            on_calendars=Callback::new(move |list| set_calendars.set(list))
                                            on_events=Callback::new(move |list| set_events.set(list))
                                            on_reload=Callback::new(move |_: ()| set_reload.update(|n| *n += 1))
                                        />
                                    }.into_any()
                                } else {
                                    view! {
                                        <p class="text-sage-light text-sm">
                                            {translate(i18n.locale.get(), "calendar.empty")}
                                        </p>
                                    }.into_any()
                                }}
                            </div>
                        </div>
                    }.into_any()
                }}
            </div>
        </section>
    }
}

#[component]
fn CalendarSidebar(
    calendars: ReadSignal<Vec<CalendarResponse>>,
    selected_id: ReadSignal<Option<String>>,
    on_select: Callback<String>,
) -> impl IntoView {
    view! {
        {move || calendars.get().into_iter().map(|cal| {
            let id = cal.id.clone();
            let id_for_active = id.clone();
            let is_active =
                move || selected_id.get().as_deref() == Some(id_for_active.as_str());
            let color = cal.color.clone();
            let name = cal.name.clone();
            let unread = cal.unread_count;
            let item_class = if is_active() {
                "cal-sidebar-item cal-sidebar-item--active"
            } else {
                "cal-sidebar-item"
            };
            view! {
                <DraggableItem drag_id=id.clone() class=item_class>
                    <button
                        type="button"
                        class="flex items-center gap-2 w-full text-left"
                        on:click=move |_| on_select.run(id.clone())
                    >
                        <span class="cal-color-dot" style=format!("background: {color}")></span>
                        <span class="truncate flex-1">{name}</span>
                        {(unread > 0).then(|| view! {
                            <span class="text-[0.625rem] font-mono text-sage-faint">{unread}</span>
                        })}
                    </button>
                </DraggableItem>
            }
        }).collect_view()}
    }
}

#[component]
fn GatePanel(
    title_key: &'static str,
    body_key: &'static str,
    action_key: &'static str,
    action_href: impl Fn() -> String + Send + Sync + 'static,
) -> impl IntoView {
    let i18n = I18n::use_ctx();
    view! {
        <div class="max-w-lg space-y-4 py-8">
            <h1 class="text-2xl font-semibold text-hero">
                {move || translate(i18n.locale.get(), title_key)}
            </h1>
            <p class="text-sage-light leading-relaxed">
                {move || translate(i18n.locale.get(), body_key)}
            </p>
            <A href=action_href attr:class="cal-btn cal-btn--primary inline-flex">
                {move || translate(i18n.locale.get(), action_key)}
            </A>
        </div>
    }
}

#[component]
fn GatePanelRetry(on_retry: Callback<()>) -> impl IntoView {
    let i18n = I18n::use_ctx();
    view! {
        <div class="max-w-lg space-y-4 py-8">
            <h1 class="text-2xl font-semibold text-hero">
                {move || translate(i18n.locale.get(), "calendar.error")}
            </h1>
            <p class="text-sage-light leading-relaxed">
                {move || translate(i18n.locale.get(), "calendar.error_hint")}
            </p>
            <button type="button" class="cal-btn cal-btn--primary" on:click=move |_| on_retry.run(())>
                {move || translate(i18n.locale.get(), "calendar.action.retry")}
            </button>
        </div>
    }
}

fn product_calendar_enabled(products: &UserProductsResponse) -> bool {
    products.products.iter().any(|p| {
        p.slug == "calendar" && matches!(p.status, ProductUserStatus::Enabled)
    })
}