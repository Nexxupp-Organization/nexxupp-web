use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, Timelike, Weekday};

pub const SLOT_MINUTES: i32 = 30;
pub const DAY_START_HOUR: i32 = 6;
pub const DAY_END_HOUR: i32 = 22;
pub const SLOTS_PER_DAY: i32 = ((DAY_END_HOUR - DAY_START_HOUR) * 60) / SLOT_MINUTES;

pub fn parse_naive(value: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M:%S")
        .ok()
        .or_else(|| NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M:%S%.f").ok())
}

pub fn format_naive(dt: NaiveDateTime) -> String {
    dt.format("%Y-%m-%dT%H:%M:%S").to_string()
}

pub fn today_naive() -> NaiveDate {
    js_today().unwrap_or_else(|| NaiveDate::from_ymd_opt(2026, 7, 10).unwrap())
}

fn js_today() -> Option<NaiveDate> {
    let date = js_sys::Date::new_0();
    NaiveDate::from_ymd_opt(
        date.get_full_year() as i32,
        date.get_month() as u32 + 1,
        date.get_date() as u32,
    )
}

pub fn monday_of(date: NaiveDate) -> NaiveDate {
    let weekday = date.weekday().num_days_from_monday();
    date - Duration::days(weekday as i64)
}

pub fn week_range(week_start: NaiveDate) -> (String, String) {
    let start = week_start.and_hms_opt(DAY_START_HOUR as u32, 0, 0).unwrap();
    let end = (week_start + Duration::days(6))
        .and_hms_opt(DAY_END_HOUR as u32, 0, 0)
        .unwrap();
    (format_naive(start), format_naive(end))
}

pub fn day_label(date: NaiveDate) -> String {
    date.format("%a %d").to_string()
}

pub fn week_title(week_start: NaiveDate) -> String {
    let end = week_start + Duration::days(6);
    format!(
        "{} – {}",
        week_start.format("%b %d"),
        end.format("%b %d, %Y")
    )
}

pub fn minutes_per_day() -> i32 {
    (DAY_END_HOUR - DAY_START_HOUR) * 60
}

pub fn day_index(week_start: NaiveDate, dt: NaiveDateTime) -> Option<i32> {
    let diff = (dt.date() - week_start).num_days();
    if (0..7).contains(&diff) {
        Some(diff as i32)
    } else {
        None
    }
}

pub fn minutes_within_day(dt: NaiveDateTime) -> i32 {
    (dt.hour() as i32 - DAY_START_HOUR) * 60 + dt.minute() as i32
}

pub fn snap_within_day(minutes: i32) -> i32 {
    let snapped = (minutes / SLOT_MINUTES) * SLOT_MINUTES;
    snapped.clamp(0, minutes_per_day() - SLOT_MINUTES)
}

/// Minutes from grid origin (Monday 06:00) for API reschedule math.
#[allow(dead_code)]
pub fn minutes_from_week_origin(week_start: NaiveDate, dt: NaiveDateTime) -> i32 {
    let day_index = day_index(week_start, dt).unwrap_or(0);
    day_index * minutes_per_day() + minutes_within_day(dt).max(0)
}

pub fn duration_minutes(start: NaiveDateTime, end: NaiveDateTime) -> i32 {
    (end - start).num_minutes().max(SLOT_MINUTES as i64) as i32
}

#[allow(dead_code)]
pub fn snap_slot(minutes: i32) -> i32 {
    let snapped = (minutes / SLOT_MINUTES) * SLOT_MINUTES;
    snapped.clamp(0, minutes_per_day() * 7 - SLOT_MINUTES)
}

pub fn slot_to_datetime(
    week_start: NaiveDate,
    total_minutes: i32,
) -> NaiveDateTime {
    let minutes_per_day = minutes_per_day();
    let day_index = (total_minutes / minutes_per_day).clamp(0, 6);
    let within_day = total_minutes % minutes_per_day;
    let hour = DAY_START_HOUR + within_day / 60;
    let minute = within_day % 60;
    let date = week_start + Duration::days(day_index as i64);
    date.and_hms_opt(hour as u32, minute as u32, 0)
        .unwrap_or_else(|| week_start.and_hms_opt(9, 0, 0).unwrap())
}

pub fn default_event_range(week_start: NaiveDate) -> (NaiveDateTime, NaiveDateTime) {
    let start = week_start.and_hms_opt(9, 0, 0).unwrap();
    let end = start + Duration::hours(1);
    (start, end)
}

#[allow(dead_code)]
pub fn is_weekday(date: NaiveDate) -> bool {
    !matches!(date.weekday(), Weekday::Sat | Weekday::Sun)
}