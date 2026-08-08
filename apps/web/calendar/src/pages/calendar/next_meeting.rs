use leptos::prelude::*;

use super::merge::{detect_video_link, next_upcoming};
use super::time::{format_event_when, parse_naive};
use crate::api::EventResponse;
use crate::i18n::translate;

#[component]
pub fn NextMeetingWidget(events: ReadSignal<Vec<EventResponse>>) -> impl IntoView {
    let upcoming = Memo::new(move |_| next_upcoming(&events.get()));

    view! {
        {move || upcoming.get().map(|event| {
            let title = event.title.clone();
            let when = format_event_when(&event.start_at, &event.end_at);
            let join_url = detect_video_link(&event);
            let starts_soon = parse_naive(&event.start_at)
                .map(|s| {
                    let now = chrono::Utc::now().naive_utc();
                    (s - now).num_minutes() <= 15
                })
                .unwrap_or(false);

            view! {
                <div
                    class="cal-dash-card cal-dash-hero"
                    class:cal-dash-hero--soon=starts_soon
                >
                    <div class="cal-dash-hero-row">
                        <div class="cal-dash-hero-body">
                            <p class="cal-dash-kicker">{move || translate("calendar.widget.next")}</p>
                            <p class="cal-dash-hero-title">{title}</p>
                            <p class="cal-dash-hero-meta">{when}</p>
                        </div>
                        {join_url.map(|url| view! {
                            <a
                                class="cal-dash-join"
                                href=url
                                target="_blank"
                                rel="noopener noreferrer"
                            >
                                {move || translate("calendar.context.join")}
                            </a>
                        })}
                    </div>
                </div>
            }
        })}
    }
}
