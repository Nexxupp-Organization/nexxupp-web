//! Pure event time formatting shared by the calendar app and the
//! calendar web-components crate. Ported from
//! `apps/web/calendar/src/pages/calendar/time.rs` — keep behavior in
//! sync (the app re-exports these so there is a single source of truth).

use chrono::{NaiveDateTime, Timelike};

/// Parses the API's naive timestamp format (`2026-08-24T09:00:00`,
/// optionally with fractional seconds).
pub fn parse_naive(value: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M:%S")
        .ok()
        .or_else(|| NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M:%S%.f").ok())
}

pub fn format_time(dt: NaiveDateTime) -> String {
    dt.format("%H:%M").to_string()
}

pub fn format_time_12h(dt: NaiveDateTime) -> String {
    let h24 = dt.hour();
    let minute = dt.minute();
    let (h12, suffix) = if h24 == 0 {
        (12, "AM")
    } else if h24 < 12 {
        (h24, "AM")
    } else if h24 == 12 {
        (12, "PM")
    } else {
        (h24 - 12, "PM")
    };
    format!("{h12}:{minute:02} {suffix}")
}

pub fn format_time_range_opts(start: NaiveDateTime, end: NaiveDateTime, use_12h: bool) -> String {
    let fmt = if use_12h {
        format_time_12h
    } else {
        format_time
    };
    format!("{} – {}", fmt(start), fmt(end))
}

pub fn format_event_when(start_at: &str, end_at: &str) -> String {
    format_event_when_opts(start_at, end_at, false)
}

pub fn format_event_when_opts(start_at: &str, end_at: &str, use_12h: bool) -> String {
    match (parse_naive(start_at), parse_naive(end_at)) {
        (Some(s), Some(e)) => format_time_range_opts(s, e, use_12h),
        _ => start_at.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_naive_timestamps() {
        assert!(parse_naive("2026-08-24T09:00:00").is_some());
        assert!(parse_naive("2026-08-24T09:00:00.123").is_some());
        assert!(parse_naive("not-a-date").is_none());
    }

    #[test]
    fn formats_ranges_24h_and_12h() {
        let s = parse_naive("2026-08-24T14:30:00").unwrap();
        let e = parse_naive("2026-08-24T15:45:00").unwrap();
        assert_eq!(format_time_range_opts(s, e, false), "14:30 – 15:45");
        assert_eq!(format_time_range_opts(s, e, true), "2:30 PM – 3:45 PM");
        assert_eq!(
            format_time_12h(parse_naive("2026-08-24T00:15:00").unwrap()),
            "12:15 AM"
        );
    }

    #[test]
    fn falls_back_to_raw_start_on_bad_input() {
        assert_eq!(format_event_when("raw", "junk"), "raw");
    }
}
