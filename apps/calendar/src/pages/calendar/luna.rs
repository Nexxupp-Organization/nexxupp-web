use chrono::{Datelike, Duration, Timelike, Utc};

use super::time::{DAY_START_HOUR, format_naive, parse_naive, today_naive};
use super::view_state::NlCommandPreview;
use crate::api::EventResponse;

/// Lightweight NL preview for the command palette (before AI round-trip).
pub fn parse_nl_command(input: &str, events: &[EventResponse]) -> Option<NlCommandPreview> {
    let lower = input.to_lowercase();
    if lower.contains("friday") && lower.contains("monday") {
        let ids: Vec<_> = events
            .iter()
            .filter(|e| {
                parse_naive(&e.start_at)
                    .map(|d| d.weekday().number_from_monday() == 5)
                    .unwrap_or(false)
            })
            .map(|e| e.id.clone())
            .collect();
        if ids.is_empty() {
            return None;
        }
        return Some(NlCommandPreview {
            summary: format!("Move {} Friday call(s) to Monday", ids.len()),
            event_ids: ids,
            ghost_label: "Monday 10:00".to_string(),
        });
    }
    if lower.contains("deep work") || lower.contains("block") {
        return Some(NlCommandPreview {
            summary: "Block 2h deep work before 3pm".to_string(),
            event_ids: vec![],
            ghost_label: "13:00 – 15:00".to_string(),
        });
    }
    if lower.contains("tomorrow") {
        return Some(NlCommandPreview {
            summary: "Move selection to tomorrow same time".to_string(),
            event_ids: events.iter().take(1).map(|e| e.id.clone()).collect(),
            ghost_label: "Tomorrow".to_string(),
        });
    }
    None
}

/// Per-hour density multiplier for adaptive row heights.
pub fn hour_density_multipliers(
    events: &[EventResponse],
    range_start: chrono::NaiveDate,
    num_days: i32,
) -> Vec<f64> {
    use super::time::{DAY_END_HOUR, DAY_START_HOUR};
    let hours = (DAY_END_HOUR - DAY_START_HOUR) as usize;
    let mut counts = vec![0usize; hours];
    for e in events {
        let Some(s) = parse_naive(&e.start_at) else {
            continue;
        };
        if (s.date() - range_start).num_days() < 0
            || (s.date() - range_start).num_days() >= num_days as i64
        {
            continue;
        }
        let h = s.hour() as i32;
        if (DAY_START_HOUR..DAY_END_HOUR).contains(&h) {
            counts[(h - DAY_START_HOUR) as usize] += 1;
        }
    }
    let max = counts.iter().copied().max().unwrap_or(1).max(1);
    counts
        .into_iter()
        .map(|c| {
            let ratio = c as f64 / max as f64;
            0.55 + ratio * 1.1
        })
        .collect()
}

pub fn next_free_slot(events: &[EventResponse]) -> Option<String> {
    let now = Utc::now().naive_utc();
    let mut probe = now.max(
        today_naive()
            .and_hms_opt(DAY_START_HOUR as u32, 0, 0)
            .unwrap(),
    );
    for _ in 0..48 {
        let end = probe + Duration::hours(1);
        let busy = events.iter().any(|e| {
            let (Some(s), Some(e_)) = (parse_naive(&e.start_at), parse_naive(&e.end_at)) else {
                return false;
            };
            probe < e_ && end > s
        });
        if !busy && probe > now {
            return Some(format_naive(probe));
        }
        probe += Duration::minutes(30);
    }
    None
}
