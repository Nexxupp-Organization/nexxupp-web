//! Calendar UI widgets as framework-neutral web components.
//!
//! Each widget is a thin `#[web_component]` wrapper around the same
//! logic the calendar app uses (real `EventResponse` types, shared
//! time formatting from `nexxupp-core`). They render with inline
//! styles + the shared CSS custom properties (see multi-fw-crate's
//! CONTRACT.md §3), so they theme from any host page:
//!
//!   <lx-next-meeting events-json='[...]' />
//!   <lx-event-card event-json='{...}' />
//!
//! Build + expose to a host page:
//!   cargo build --release --target wasm32-unknown-unknown -p nexxupp-calendar-widgets
//!   wasm-bindgen --target web --out-dir <dir> target/.../nexxupp_calendar_widgets.wasm

use chrono::Utc;
use leptos::prelude::*;
use leptos_webcomponent::{EventEmitter, web_component};
use nexxupp_api::EventResponse;
use nexxupp_core::events::format_event_when;

// --- selection helpers -------------------------------------------------
// Ported from apps/web/calendar/src/pages/calendar/merge.rs (kept small;
// re-visit if the app's versions grow behaviors these need).

fn next_upcoming(events: &[EventResponse]) -> Option<EventResponse> {
    let now = Utc::now().naive_utc();
    events
        .iter()
        .filter(|e| {
            chrono::NaiveDateTime::parse_from_str(&e.end_at, "%Y-%m-%dT%H:%M:%S")
                .is_ok_and(|end| end > now)
        })
        .min_by_key(|e| {
            chrono::NaiveDateTime::parse_from_str(&e.start_at, "%Y-%m-%dT%H:%M:%S").unwrap_or(now)
        })
        .cloned()
}

fn detect_video_link(event: &EventResponse) -> Option<String> {
    let is_video = |url: &str| -> bool {
        let lower = url.to_lowercase();
        lower.starts_with("http")
            && (lower.contains("zoom.us")
                || lower.contains("meet.google.com")
                || lower.contains("teams.microsoft.com")
                || lower.contains("webex.com")
                || lower.contains("whereby.com"))
    };
    for text in [event.location.as_deref(), event.notes.as_deref()]
        .into_iter()
        .flatten()
    {
        for word in text.split_whitespace() {
            let trimmed = word
                .trim_matches(|c: char| !c.is_alphanumeric() && c != ':' && c != '/' && c != '.');
            if is_video(trimmed) {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

const KICKER: &str = "text-transform: uppercase; letter-spacing: 0.12em; font-size: 0.7rem; margin: 0 0 0.4rem; color: var(--wc-color-text, #fff); opacity: 0.65;";
const CARD: &str = "border: 1px solid var(--wc-color-text, #fff); border-radius: var(--wc-radius, 14px); padding: 1rem 1.2rem; background: var(--wc-surface, transparent); color: var(--wc-color-text, #fff); font-family: var(--wc-font, system-ui, sans-serif);";

// --- lx-next-meeting ----------------------------------------------------

#[web_component("lx-next-meeting")]
#[component]
pub fn NextMeeting(
    /// JSON array of calendar events (API `EventResponse` shape).
    #[attr(json)]
    events: Vec<EventResponse>,
    /// Fired when Join is clicked: detail `{ "title": "..." }`.
    #[event]
    meeting_opened: EventEmitter,
) -> impl IntoView {
    let upcoming = next_upcoming(&events);

    view! {
        <div style="display:block;">
            {match upcoming {
                None => view! {
                    <div style=CARD>
                        <p style=KICKER>"Up next"</p>
                        <p style="margin:0; font-size:0.95rem;">"No upcoming meetings"</p>
                    </div>
                }
                .into_any(),
                Some(event) => {
                    let starts_soon = chrono::NaiveDateTime::parse_from_str(
                        &event.start_at,
                        "%Y-%m-%dT%H:%M:%S",
                    )
                    .ok()
                    .is_some_and(|s| (s - Utc::now().naive_utc()).num_minutes() <= 15);
                    let accent = if starts_soon {
                        "var(--wc-color-accent, #4ade80)"
                    } else {
                        "var(--wc-color-text, #fff)"
                    };
                    let title = event.title.clone();
                    let when = format_event_when(&event.start_at, &event.end_at);
                    let join_url = detect_video_link(&event);
                    let emit_title = event.title.clone();
                    let on_join = move |_| {
                        meeting_opened.emit(&serde_json::json!({ "title": emit_title }));
                    };
                    view! {
                        <div style=format!("{CARD} border-color:{accent};")>
                            <p style=KICKER>"Up next"</p>
                            <div style="display:flex; align-items:center; gap:0.75rem;">
                                <div style="flex:1; min-width:0;">
                                    <p style="margin:0 0 0.35rem; font-size:1.15rem; line-height:1.25;">{title}</p>
                                    <p style="margin:0; font-size:0.9rem; opacity:0.8;">{when}</p>
                                </div>
                                {join_url.map(|url| view! {
                                    <a
                                        href=url
                                        on:click=on_join
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        style="cursor:pointer; border:1px solid currentColor; border-radius:999px; padding:0.35rem 0.9rem; font-size:0.8rem; text-transform:uppercase; letter-spacing:0.08em; text-decoration:none; color:inherit;"
                                    >"Join"</a>
                                })}
                            </div>
                        </div>
                    }
                    .into_any()
                }
            }}
        </div>
    }
}

// --- lx-event-card -------------------------------------------------------

#[web_component("lx-event-card")]
#[component]
pub fn EventCard(
    /// A single calendar event as JSON (API `EventResponse` shape).
    #[attr(json)]
    event: Option<EventResponse>,
    /// Fired when the card is clicked: detail `{ "title": "...", "id": "..." }`.
    #[event]
    card_clicked: EventEmitter,
) -> impl IntoView {
    view! {
        <div style="display:block;">
            {match event {
                None => view! { <p style="font-size:0.85rem;">"No event data"</p> }.into_any(),
                Some(event) => {
                    let title = event.title.clone();
                    let when = format_event_when(&event.start_at, &event.end_at);
                    let emit = move |_| {
                        card_clicked.emit(&serde_json::json!({ "id": event.id, "title": event.title }));
                    };
                    view! {
                        <article
                            on:click=emit
                            style=format!("{CARD} cursor:pointer;")
                        >
                            <h3 style="margin:0 0 0.3rem; font-size:1rem;">{title}</h3>
                            <p style="margin:0; font-size:0.85rem; opacity:0.8;">{when}</p>
                        </article>
                    }
                    .into_any()
                }
            }}
        </div>
    }
}

#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn init() {
    console_error_panic_hook::set_once();
}
