use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, Timelike, Weekday};

// Timelike::hour/minute used by format_time_12h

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
        date.get_month() + 1,
        date.get_date(),
    )
}

pub fn monday_of(date: NaiveDate) -> NaiveDate {
    let weekday = date.weekday().num_days_from_monday();
    date - Duration::days(weekday as i64)
}

pub fn week_range(week_start: NaiveDate) -> (String, String) {
    range_for_days(week_start, 7)
}

pub fn range_for_days(range_start: NaiveDate, num_days: i32) -> (String, String) {
    let days = num_days.max(1) - 1;
    let start = range_start
        .and_hms_opt(DAY_START_HOUR as u32, 0, 0)
        .unwrap();
    let end = (range_start + Duration::days(days as i64))
        .and_hms_opt(DAY_END_HOUR as u32, 0, 0)
        .unwrap();
    (format_naive(start), format_naive(end))
}

pub fn day_index_in_range(range_start: NaiveDate, dt: NaiveDateTime, num_days: i32) -> Option<i32> {
    let diff = (dt.date() - range_start).num_days();
    if (0..num_days as i64).contains(&diff) {
        Some(diff as i32)
    } else {
        None
    }
}

pub fn days_in_month(view_month: NaiveDate) -> i32 {
    let first = NaiveDate::from_ymd_opt(view_month.year(), view_month.month(), 1).unwrap();
    let next = if view_month.month() == 12 {
        NaiveDate::from_ymd_opt(view_month.year() + 1, 1, 1).unwrap()
    } else {
        NaiveDate::from_ymd_opt(view_month.year(), view_month.month() + 1, 1).unwrap()
    };
    (next - first).num_days() as i32
}

pub fn month_title(view_month: NaiveDate) -> String {
    view_month.format("%B %Y").to_string()
}

/// Format a day using account date_format (`YYYY-MM-DD` | `DD/MM/YYYY` | `MM/DD/YYYY`).
pub fn format_display_date(date: NaiveDate, date_format: &str) -> String {
    match date_format {
        "DD/MM/YYYY" => date.format("%d/%m/%Y").to_string(),
        "MM/DD/YYYY" => date.format("%m/%d/%Y").to_string(),
        _ => date.format("%Y-%m-%d").to_string(),
    }
}

pub fn range_title_with_format(range_start: NaiveDate, num_days: i32, date_format: &str) -> String {
    if num_days <= 1 {
        // Keep weekday + month name for single day; append preferred numeric form.
        return format!(
            "{}, {}",
            range_start.format("%A, %b %d"),
            format_display_date(range_start, date_format)
        );
    }
    let end = range_start + Duration::days((num_days - 1) as i64);
    format!(
        "{} – {}",
        format_display_date(range_start, date_format),
        format_display_date(end, date_format)
    )
}

pub const MONTH_GRID_CELLS: i32 = 42;

pub fn month_grid_start(view_month: NaiveDate, week_starts_monday: bool) -> NaiveDate {
    let first = NaiveDate::from_ymd_opt(view_month.year(), view_month.month(), 1).unwrap();
    let offset = if week_starts_monday {
        first.weekday().num_days_from_monday()
    } else {
        first.weekday().num_days_from_sunday()
    };
    first - Duration::days(offset as i64)
}

/// API range covering the full 42-cell month grid (leading/trailing days included).
pub fn month_fetch_range(view_month: NaiveDate, week_starts_monday: bool) -> (String, String) {
    let grid_start = month_grid_start(view_month, week_starts_monday);
    let grid_end = grid_start + Duration::days((MONTH_GRID_CELLS - 1) as i64);
    let start = grid_start.and_hms_opt(0, 0, 0).unwrap();
    let end = grid_end.and_hms_opt(23, 59, 59).unwrap();
    (format_naive(start), format_naive(end))
}

/// Whether an event overlaps a calendar day (any time on that day).
pub fn event_on_day(day: NaiveDate, start: NaiveDateTime, end: NaiveDateTime) -> bool {
    let day_begin = day.and_hms_opt(0, 0, 0).unwrap();
    let day_finish = day.and_hms_opt(23, 59, 59).unwrap();
    start <= day_finish && end >= day_begin
}

/// Visible portion of an event within a day column's time grid (offset mins, duration mins).
pub fn event_visible_segment(
    day: NaiveDate,
    start: NaiveDateTime,
    end: NaiveDateTime,
) -> Option<(i32, i32)> {
    if end <= start || !event_on_day(day, start, end) {
        return None;
    }

    let mpd = minutes_per_day();
    let grid_start = day.and_hms_opt(DAY_START_HOUR as u32, 0, 0).unwrap();
    let grid_end = day.and_hms_opt(DAY_END_HOUR as u32, 0, 0).unwrap();

    if start.date() < day && end.date() > day {
        return Some((0, mpd));
    }

    let mut vis_start = if start.date() < day || start < grid_start {
        0
    } else if start >= grid_end {
        mpd - SLOT_MINUTES
    } else {
        minutes_within_day(start)
    };

    let mut vis_end = if end.date() > day || end > grid_end {
        mpd
    } else if end <= grid_start {
        SLOT_MINUTES
    } else {
        minutes_within_day(end)
    };

    vis_start = vis_start.clamp(0, mpd - SLOT_MINUTES);
    vis_end = vis_end.clamp(vis_start + SLOT_MINUTES, mpd);

    Some((vis_start, vis_end - vis_start))
}

pub fn month_label(date: NaiveDate) -> String {
    date.format("%B %Y").to_string()
}

pub fn day_head_label(date: NaiveDate) -> (String, String) {
    (date.format("%a").to_string(), date.format("%d").to_string())
}

pub fn is_today(date: NaiveDate) -> bool {
    date == today_naive()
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

pub fn format_time_range(start: NaiveDateTime, end: NaiveDateTime) -> String {
    format_time_range_opts(start, end, false)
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

/// Human-readable schedule line for the new-event compose panel.
pub fn format_compose_schedule(start_at: &str, end_at: &str, use_12h: bool) -> String {
    match (parse_naive(start_at), parse_naive(end_at)) {
        (Some(s), Some(e)) => {
            let fmt = if use_12h {
                format_time_12h
            } else {
                format_time
            };
            if s.date() == e.date() {
                format!(
                    "{} · {}",
                    s.format("%a, %b %d"),
                    format_time_range_opts(s, e, use_12h)
                )
            } else {
                format!(
                    "{} {} → {} {}",
                    s.format("%a, %b %d"),
                    fmt(s),
                    e.format("%a, %b %d"),
                    fmt(e)
                )
            }
        }
        _ => start_at.to_string(),
    }
}

pub fn compose_duration_mins(start_at: &str, end_at: &str) -> Option<i32> {
    match (parse_naive(start_at), parse_naive(end_at)) {
        (Some(s), Some(e)) => Some((e - s).num_minutes().max(1) as i32),
        _ => None,
    }
}

/// Friendly duration label for the compose summary (e.g. "45 min", "1 hr", "2 hr 30 min").
pub fn format_compose_duration_label(mins: i32) -> String {
    if mins < 60 {
        return format!("{mins} min");
    }
    let hours = mins / 60;
    let rem = mins % 60;
    if rem == 0 {
        if hours == 1 {
            "1 hr".to_string()
        } else {
            format!("{hours} hr")
        }
    } else if hours == 1 {
        format!("1 hr {rem} min")
    } else {
        format!("{hours} hr {rem} min")
    }
}

/// Calendar days spanned (inclusive) between start and end.
pub fn compose_day_span(start_at: &str, end_at: &str) -> Option<i32> {
    match (parse_naive(start_at), parse_naive(end_at)) {
        (Some(s), Some(e)) => {
            let days = (e.date() - s.date()).num_days() + 1;
            Some(days.max(1) as i32)
        }
        _ => None,
    }
}

pub fn to_datetime_local_value(dt: NaiveDateTime) -> String {
    dt.format("%Y-%m-%dT%H:%M").to_string()
}

pub fn from_datetime_local_value(value: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M").ok()
}

pub fn end_at_with_duration(start_at: &str, duration_mins: i32) -> Option<String> {
    parse_naive(start_at).map(|s| format_naive(s + Duration::minutes(duration_mins as i64)))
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

/// Inclusive drag selection on the week grid (start inclusive, end exclusive in minute offsets).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GridRange {
    pub start_total: i32,
    pub end_total: i32,
}

impl GridRange {
    pub fn from_points(
        anchor_day: i32,
        anchor_min: i32,
        cur_day: i32,
        cur_min: i32,
        num_days: i32,
    ) -> Self {
        let mpd = minutes_per_day();
        let max_day = (num_days.max(1) - 1).max(0);
        let anchor_day = anchor_day.clamp(0, max_day);
        let cur_day = cur_day.clamp(0, max_day);
        let anchor_min = snap_within_day(anchor_min);
        let cur_min = snap_within_day(cur_min);
        let anchor_total = anchor_day * mpd + anchor_min;
        let cur_total = cur_day * mpd + cur_min;
        let (start_total, end_total) = if anchor_total <= cur_total {
            (anchor_total, cur_total + SLOT_MINUTES)
        } else {
            (cur_total, anchor_total + SLOT_MINUTES)
        };
        Self {
            start_total,
            end_total: end_total.max(start_total + SLOT_MINUTES),
        }
    }

    pub fn single_slot(day: i32, minutes: i32, num_days: i32) -> Self {
        Self::from_points(day, minutes, day, minutes, num_days)
    }

    pub fn duration_minutes(self) -> i32 {
        (self.end_total - self.start_total).max(SLOT_MINUTES)
    }

    pub fn segment_on_day(self, day: i32) -> Option<(i32, i32)> {
        let mpd = minutes_per_day();
        let day_start = day * mpd;
        let day_end = day_start + mpd;
        let seg_start = self.start_total.max(day_start);
        let seg_end = self.end_total.min(day_end);
        if seg_start >= seg_end {
            return None;
        }
        Some((seg_start - day_start, seg_end - seg_start))
    }

    pub fn to_datetimes(
        self,
        range_start: NaiveDate,
        num_days: i32,
    ) -> (NaiveDateTime, NaiveDateTime) {
        let start = slot_to_datetime(range_start, self.start_total, num_days);
        let end = slot_to_datetime(range_start, self.end_total, num_days);
        if end <= start {
            (start, start + Duration::minutes(SLOT_MINUTES as i64))
        } else {
            (start, end)
        }
    }
}

pub fn grid_point_from_client(
    rect_left: f64,
    rect_top: f64,
    rect_width: f64,
    num_days: i32,
    slot_h: f64,
    client_x: f64,
    client_y: f64,
) -> (i32, i32) {
    let day_w = rect_width / num_days.max(1) as f64;
    let day = (((client_x - rect_left) / day_w).floor() as i32).clamp(0, num_days.max(1) - 1);
    let minutes = ((client_y - rect_top) / slot_h * SLOT_MINUTES as f64) as i32;
    (day, snap_within_day(minutes))
}

pub fn slot_to_datetime(
    range_start: NaiveDate,
    total_minutes: i32,
    num_days: i32,
) -> NaiveDateTime {
    let mpd = minutes_per_day();
    let max_day = (num_days.max(1) - 1) as i64;
    let day_index = (total_minutes / mpd).clamp(0, max_day as i32);
    let within_day = total_minutes % mpd;
    let hour = DAY_START_HOUR + within_day / 60;
    let minute = within_day % 60;
    let date = range_start + Duration::days(day_index as i64);
    date.and_hms_opt(hour as u32, minute as u32, 0)
        .unwrap_or_else(|| range_start.and_hms_opt(9, 0, 0).unwrap())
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
