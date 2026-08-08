use chrono::NaiveDate;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::UserSettingsResponse;

const STORAGE_KEY: &str = "calendar-web-settings";

/// Keep in sync with nexxupp-backend `SUPPORTED_LOCALES`.
pub const SUPPORTED_LOCALES: &[(&str, &str)] = &[
    ("en", "English"),
    ("es", "Español"),
    ("fr", "Français"),
    ("de", "Deutsch"),
    ("pt-BR", "Português (Brasil)"),
    ("hi", "हिन्दी"),
    ("ja", "日本語"),
    ("ar", "العربية"),
    ("zh-CN", "中文（简体）"),
    ("ko", "한국어"),
];

pub const SUPPORTED_DATE_FORMATS: &[&str] = &["YYYY-MM-DD", "DD/MM/YYYY", "MM/DD/YYYY"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CalTheme {
    #[serde(rename = "system")]
    System,
    #[serde(rename = "light")]
    Light,
    #[serde(rename = "dark")]
    Dark,
}

/// `#[serde(default)]` so older localStorage blobs (missing new fields) still load.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CalendarSettings {
    /// BCP-47-ish code; synced with account `locale`.
    pub locale: String,
    pub timezone: String,
    pub week_starts_monday: bool,
    pub default_duration_mins: i32,
    pub time_zoom: f64,
    pub theme: CalTheme,
    pub animations: bool,
    pub show_weekends: bool,
    pub conflict_aware: bool,
    pub time_12h: bool,
    pub default_reminder_mins: i32,
    /// One of SUPPORTED_DATE_FORMATS; account-level display preference.
    pub date_format: String,
    /// Account email notifications (not per-calendar).
    pub email_notifications: bool,
}

impl Default for CalendarSettings {
    fn default() -> Self {
        Self {
            locale: "en".to_string(),
            timezone: "UTC".to_string(),
            week_starts_monday: true,
            default_duration_mins: 60,
            time_zoom: 1.0,
            theme: CalTheme::Dark,
            animations: true,
            show_weekends: true,
            conflict_aware: false,
            time_12h: false,
            default_reminder_mins: 15,
            date_format: "YYYY-MM-DD".to_string(),
            email_notifications: true,
        }
    }
}

#[derive(Clone, Copy)]
pub struct SettingsCtx {
    settings: RwSignal<CalendarSettings>,
}

impl SettingsCtx {
    pub fn provide() -> Self {
        let ctx = Self {
            settings: RwSignal::new(load_settings()),
        };
        provide_context(ctx);
        // Keep API Accept-Language + UI catalog aligned with stored preference.
        let locale = ctx.settings.get_untracked().locale.clone();
        crate::api::set_api_locale(&locale);
        if let Some(i18n) = use_context::<crate::i18n::I18n>() {
            i18n.set_locale_code(&locale);
        }
        ctx
    }

    pub fn use_ctx() -> Self {
        expect_context::<Self>()
    }

    /// Snapshot of settings **without** reactive tracking.
    ///
    /// Use this from event handlers, async tasks, and other non-tracking contexts.
    /// Inside `view!` / `Signal::derive` / `Memo`, prefer [`Self::read`] + `.get()` so
    /// the UI re-renders when settings change.
    pub fn get(&self) -> CalendarSettings {
        self.settings.get_untracked()
    }

    /// Reactive read handle — use `.get()` only inside a tracking context.
    pub fn read(&self) -> ReadSignal<CalendarSettings> {
        self.settings.read_only()
    }

    pub fn update<F>(&self, f: F)
    where
        F: FnOnce(&mut CalendarSettings),
    {
        self.settings.update(f);
        let snap = self.settings.get_untracked();
        save_settings(&snap);
        // Keep Accept-Language / UI catalog aligned when theme/tz/etc. change.
        crate::i18n::set_active_locale_code(&snap.locale);
    }

    /// Change UI language without notifying the full settings signal.
    ///
    /// Updating the shared `settings` signal re-renders the whole shell (theme
    /// class, date titles, etc.) and freezes the calendar. Locale is applied via
    /// the lightweight i18n signal so only translated strings re-render.
    pub fn set_locale_ui_only(&self, code: impl Into<String>) {
        let code = normalize_locale(&code.into());
        self.settings.update_untracked(|s| {
            s.locale = code.clone();
        });
        let snap = self.settings.get_untracked();
        save_settings(&snap);
        crate::i18n::set_active_locale_code(&snap.locale);
    }

    /// Merge account-level preferences from `GET /me` / `/me/settings`.
    /// Calendar-only prefs (zoom, duration, animations, …) stay local.
    pub fn apply_server_settings(&self, server: &UserSettingsResponse) {
        self.settings.update(|s| {
            if !server.locale.trim().is_empty() {
                s.locale = normalize_locale(&server.locale);
            }
            if !server.timezone.trim().is_empty() {
                s.timezone = server.timezone.clone();
            }
            s.week_starts_monday = server.week_starts_on != 0;
            s.time_12h = server.time_format.eq_ignore_ascii_case("12h");
            if SUPPORTED_DATE_FORMATS.contains(&server.date_format.as_str()) {
                s.date_format = server.date_format.clone();
            }
            s.email_notifications = server.email_notifications;
            match server.theme.to_ascii_lowercase().as_str() {
                "light" => s.theme = CalTheme::Light,
                "dark" => s.theme = CalTheme::Dark,
                "system" => s.theme = CalTheme::System,
                _ => {}
            }
        });
        let snap = self.settings.get_untracked();
        save_settings(&snap);
        crate::i18n::set_active_locale_code(&snap.locale);
    }

    /// Build a partial PATCH for account settings when the user saves calendar prefs
    /// that map onto server fields.
    #[allow(clippy::wrong_self_convention)]
    pub fn to_server_patch(&self) -> crate::api::UpdateUserSettingsRequest {
        let s = self.settings.get_untracked();
        crate::api::UpdateUserSettingsRequest {
            locale: Some(s.locale.clone()),
            theme: Some(
                match s.theme {
                    CalTheme::Light => "light",
                    CalTheme::Dark => "dark",
                    CalTheme::System => "system",
                }
                .to_string(),
            ),
            timezone: Some(s.timezone.clone()),
            week_starts_on: Some(if s.week_starts_monday { 1 } else { 0 }),
            date_format: Some(s.date_format.clone()),
            time_format: Some(if s.time_12h {
                "12h".to_string()
            } else {
                "24h".to_string()
            }),
            email_notifications: Some(s.email_notifications),
            default_product_slug: None,
        }
    }

    pub fn theme_class(&self) -> &'static str {
        // Caller must already track settings (e.g. shell_class reads `read().get()`).
        // Default product chrome matches ezroutes dark monochrome; light is opt-in.
        match self.settings.get_untracked().theme {
            CalTheme::Light => "cal-nc--light",
            CalTheme::Dark => "cal-nc--dark",
            CalTheme::System => {
                if system_prefers_light() {
                    "cal-nc--light"
                } else {
                    "cal-nc--dark"
                }
            }
        }
    }

    pub fn motion_class(&self) -> &'static str {
        if self.settings.get_untracked().animations {
            ""
        } else {
            "cal-nc--no-motion"
        }
    }
}

pub fn normalize_locale(input: &str) -> String {
    let trimmed = input.trim();
    if SUPPORTED_LOCALES.iter().any(|(code, _)| *code == trimmed) {
        trimmed.to_string()
    } else {
        "en".to_string()
    }
}

fn system_prefers_light() -> bool {
    // Avoid web-sys MediaQueryList feature; use a tiny JS probe.
    js_sys::eval("window.matchMedia && window.matchMedia('(prefers-color-scheme: light)').matches")
        .ok()
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

fn load_settings() -> CalendarSettings {
    let Some(window) = web_sys::window() else {
        return CalendarSettings::default();
    };
    let Ok(Some(storage)) = window.local_storage() else {
        return CalendarSettings::default();
    };
    let Ok(Some(raw)) = storage.get_item(STORAGE_KEY) else {
        return CalendarSettings::default();
    };
    let mut s: CalendarSettings = serde_json::from_str(&raw).unwrap_or_default();
    s.locale = normalize_locale(&s.locale);
    if !SUPPORTED_DATE_FORMATS.contains(&s.date_format.as_str()) {
        s.date_format = "YYYY-MM-DD".to_string();
    }
    s
}

fn save_settings(settings: &CalendarSettings) {
    let Ok(json) = serde_json::to_string(settings) else {
        return;
    };
    if let Some(window) = web_sys::window()
        && let Ok(Some(storage)) = window.local_storage()
    {
        let _ = storage.set_item(STORAGE_KEY, &json);
    }
}

pub fn week_start_of(date: NaiveDate, monday: bool) -> NaiveDate {
    use chrono::{Datelike, Duration, Weekday};
    if monday {
        let weekday = date.weekday().num_days_from_monday();
        date - Duration::days(weekday as i64)
    } else {
        let days_since_sunday = match date.weekday() {
            Weekday::Sun => 0,
            d => d.num_days_from_monday() as i64 + 1,
        };
        date - Duration::days(days_since_sunday)
    }
}
