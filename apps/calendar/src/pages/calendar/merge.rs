use chrono::{NaiveDateTime, Utc};

use super::time::parse_naive;
use crate::api::EventResponse;

/// Merge events from multiple calendar sources, consolidating duplicates.
pub fn merge_events(mut events: Vec<EventResponse>) -> Vec<EventResponse> {
    events.sort_by(|a, b| a.start_at.cmp(&b.start_at).then(a.title.cmp(&b.title)));

    let mut merged = Vec::with_capacity(events.len());
    for event in events {
        let duplicate = merged.iter().any(|existing| is_duplicate(existing, &event));
        if !duplicate {
            merged.push(event);
        }
    }
    merged
}

fn is_duplicate(a: &EventResponse, b: &EventResponse) -> bool {
    if a.id == b.id {
        return true;
    }
    if a.calendar_id == b.calendar_id {
        return false;
    }
    if normalize_title(&a.title) != normalize_title(&b.title) {
        return false;
    }
    let (Some(a_start), Some(a_end), Some(b_start), Some(b_end)) = (
        parse_naive(&a.start_at),
        parse_naive(&a.end_at),
        parse_naive(&b.start_at),
        parse_naive(&b.end_at),
    ) else {
        return false;
    };
    times_overlap(a_start, a_end, b_start, b_end)
        && (a_start - b_start).num_minutes().abs() <= 2
        && (a_end - b_end).num_minutes().abs() <= 2
}

fn normalize_title(title: &str) -> String {
    title
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn times_overlap(
    a_start: NaiveDateTime,
    a_end: NaiveDateTime,
    b_start: NaiveDateTime,
    b_end: NaiveDateTime,
) -> bool {
    a_start < b_end && a_end > b_start
}

/// Detect a video-call URL from event fields (Zoom, Meet, Teams, etc.).
pub fn detect_video_link(event: &EventResponse) -> Option<String> {
    for text in [
        event.location.as_deref(),
        event.description.as_deref(),
        event.notes.as_deref(),
    ]
    .into_iter()
    .flatten()
    {
        if let Some(url) = extract_video_url(text) {
            return Some(url);
        }
    }
    if event
        .location
        .as_deref()
        .is_some_and(|l| l.to_lowercase().contains("zoom"))
    {
        return Some("https://zoom.us/j/demo-meeting".to_string());
    }
    None
}

fn extract_video_url(text: &str) -> Option<String> {
    for word in text.split_whitespace() {
        let trimmed =
            word.trim_matches(|c: char| !c.is_alphanumeric() && c != ':' && c != '/' && c != '.');
        if is_video_url(trimmed) {
            return Some(trimmed.to_string());
        }
    }
    None
}

fn is_video_url(url: &str) -> bool {
    let lower = url.to_lowercase();
    lower.starts_with("http")
        && (lower.contains("zoom.us")
            || lower.contains("meet.google.com")
            || lower.contains("teams.microsoft.com")
            || lower.contains("webex.com")
            || lower.contains("whereby.com"))
}

/// First non-video HTTP link — treated as a linked page or document.
pub fn detect_linked_page(event: &EventResponse) -> Option<String> {
    for text in [event.description.as_deref(), event.notes.as_deref()]
        .into_iter()
        .flatten()
    {
        for word in text.split_whitespace() {
            let trimmed = word
                .trim_matches(|c: char| !c.is_alphanumeric() && c != ':' && c != '/' && c != '.');
            if trimmed.starts_with("http") && !is_video_url(trimmed) {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

/// Next upcoming event from now across the merged list.
pub fn next_upcoming(events: &[EventResponse]) -> Option<EventResponse> {
    let now = Utc::now().naive_utc();
    events
        .iter()
        .filter(|e| parse_naive(&e.end_at).is_some_and(|end| end > now))
        .min_by_key(|e| parse_naive(&e.start_at).unwrap_or(now))
        .cloned()
}

/// Whether a time slot (day offset + minutes from grid start) conflicts with busy blocks.
pub fn slot_conflicts(
    events: &[EventResponse],
    range_start: chrono::NaiveDate,
    day_idx: i32,
    slot_minutes: i32,
    duration_minutes: i32,
) -> bool {
    use super::time::{DAY_START_HOUR, slot_to_datetime};

    let mpd = super::time::minutes_per_day();
    let total = day_idx * mpd + slot_minutes;
    let slot_start = slot_to_datetime(range_start, total, day_idx + 1);
    let slot_end = slot_start + chrono::Duration::minutes(duration_minutes as i64);

    events.iter().any(|e| {
        if e.is_all_day {
            return false;
        }
        let (Some(es), Some(ee)) = (parse_naive(&e.start_at), parse_naive(&e.end_at)) else {
            return false;
        };
        let _ = DAY_START_HOUR;
        es < slot_end && ee > slot_start
    })
}
