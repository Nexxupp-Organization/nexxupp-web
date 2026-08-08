#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CalViewMode {
    Day,
    Week,
    Month,
}

impl CalViewMode {
    pub const ALL: [Self; 3] = [Self::Day, Self::Week, Self::Month];

    pub fn label_key(self) -> &'static str {
        match self {
            Self::Day => "calendar.view.day",
            Self::Week => "calendar.view.week",
            Self::Month => "calendar.view.month",
        }
    }

    pub fn short_label_key(self) -> &'static str {
        match self {
            Self::Day => "calendar.view.day_short",
            Self::Week => "calendar.view.week_short",
            Self::Month => "calendar.view.month_short",
        }
    }
}

/// Continuous time zoom — 1.0 = default 30-min slots, higher = finer granularity.
#[derive(Clone, Copy, Debug)]
pub struct TimeZoom(pub f64);

impl Default for TimeZoom {
    fn default() -> Self {
        Self(1.0)
    }
}

impl TimeZoom {
    pub fn slot_scale(self) -> f64 {
        self.0.clamp(0.35, 3.0)
    }

    pub fn pinch_delta(self, delta: f64) -> Self {
        Self((self.0 + delta).clamp(0.35, 3.0))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NlCommandPreview {
    pub summary: String,
    pub event_ids: Vec<String>,
    pub ghost_label: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum GoPrefix {
    #[default]
    None,
    Active,
}

use chrono::{Duration, NaiveDate};

/// Per-event lifecycle — drives motion + visual treatment.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum EventLifecycleState {
    #[default]
    Confirmed,
    Draft,
    Moving,
    Conflict,
    Removed,
}

impl EventLifecycleState {
    pub fn css_modifier(self) -> &'static str {
        match self {
            Self::Confirmed => "",
            Self::Draft => "cal-nc-event--tentative",
            Self::Moving => "cal-nc-event--dragging",
            Self::Conflict => "cal-nc-event--conflict",
            Self::Removed => "cal-nc-event--dimmed",
        }
    }

    pub fn for_event(in_conflict: bool, dragging: bool) -> Self {
        if dragging {
            Self::Moving
        } else if in_conflict {
            Self::Conflict
        } else {
            Self::Confirmed
        }
    }

    pub fn for_draft() -> Self {
        Self::Draft
    }

    pub fn for_removed() -> Self {
        Self::Removed
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DateRangeFilter {
    pub start: NaiveDate,
    pub end: NaiveDate,
}

impl DateRangeFilter {
    pub fn from_view(range_start: NaiveDate, num_days: i32) -> Self {
        let span = num_days.max(1) - 1;
        Self {
            start: range_start,
            end: range_start + Duration::days(span as i64),
        }
    }
}

/// Unsaved new-event form opened from the toolbar or a canvas drag.
#[derive(Clone, Debug, PartialEq)]
pub struct EventComposeDraft {
    pub start_at: String,
    pub end_at: String,
    pub timezone: String,
    pub calendar_id: String,
    pub title: Option<String>,
}
