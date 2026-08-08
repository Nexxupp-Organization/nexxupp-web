use std::cell::Cell;
use std::collections::HashMap;
use std::sync::OnceLock;

use leptos::prelude::*;
use serde::Deserialize;

const STORAGE_KEY: &str = "nexxupp_locale";
/// Legacy product-app settings blob (`{ "locale": "..." }`) kept for migration.
const LEGACY_SETTINGS_KEY: &str = "calendar-web-settings";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Locale {
    En,
    Es,
    Fr,
    De,
    PtBr,
    Hi,
    Ja,
    Ar,
    ZhCn,
    Ko,
}

impl Locale {
    pub const ALL: [Locale; 10] = [
        Locale::En,
        Locale::PtBr,
        Locale::ZhCn,
        Locale::Es,
        Locale::Fr,
        Locale::De,
        Locale::Hi,
        Locale::Ja,
        Locale::Ar,
        Locale::Ko,
    ];

    pub fn url_segment(self) -> &'static str {
        match self {
            Locale::En => "en",
            Locale::Es => "es",
            Locale::Fr => "fr",
            Locale::De => "de",
            Locale::PtBr => "pt-BR",
            Locale::Hi => "hi",
            Locale::Ja => "ja",
            Locale::Ar => "ar",
            Locale::ZhCn => "zh-CN",
            Locale::Ko => "ko",
        }
    }

    pub fn code(self) -> &'static str {
        self.url_segment()
    }

    pub fn html_lang(self) -> &'static str {
        self.url_segment()
    }

    pub fn lang_key(self) -> &'static str {
        match self {
            Locale::En => "lang.en",
            Locale::Es => "lang.es",
            Locale::Fr => "lang.fr",
            Locale::De => "lang.de",
            Locale::PtBr => "lang.pt-BR",
            Locale::Hi => "lang.hi",
            Locale::Ja => "lang.ja",
            Locale::Ar => "lang.ar",
            Locale::ZhCn => "lang.zh-CN",
            Locale::Ko => "lang.ko",
        }
    }

    pub fn short_code(self) -> &'static str {
        match self {
            Locale::En => "EN",
            Locale::Es => "ES",
            Locale::Fr => "FR",
            Locale::De => "DE",
            Locale::PtBr => "PT",
            Locale::Hi => "HI",
            Locale::Ja => "JA",
            Locale::Ar => "AR",
            Locale::ZhCn => "ZH",
            Locale::Ko => "KO",
        }
    }

    pub fn is_rtl(self) -> bool {
        matches!(self, Locale::Ar)
    }

    /// Locale code for backend `?locale=` query params.
    pub fn api_locale(self) -> &'static str {
        self.url_segment()
    }

    pub fn from_url_segment(segment: &str) -> Option<Self> {
        match segment {
            "es" => Some(Locale::Es),
            "fr" => Some(Locale::Fr),
            "de" => Some(Locale::De),
            "pt-BR" => Some(Locale::PtBr),
            "hi" => Some(Locale::Hi),
            "ja" => Some(Locale::Ja),
            "ar" => Some(Locale::Ar),
            "zh-CN" => Some(Locale::ZhCn),
            "ko" => Some(Locale::Ko),
            _ => None,
        }
    }

    pub fn from_storage(value: &str) -> Option<Self> {
        if value == "en" {
            return Some(Locale::En);
        }
        Self::from_url_segment(value)
    }

    /// Lenient code parse (backend / settings values) — defaults to English.
    pub fn from_code(code: &str) -> Self {
        match code.trim() {
            "es" => Locale::Es,
            "fr" => Locale::Fr,
            "de" => Locale::De,
            "pt-BR" | "pt_BR" | "pt" => Locale::PtBr,
            "hi" => Locale::Hi,
            "ja" => Locale::Ja,
            "ar" => Locale::Ar,
            "zh-CN" | "zh_CN" | "zh" => Locale::ZhCn,
            "ko" => Locale::Ko,
            _ => Locale::En,
        }
    }

    fn json_raw(self) -> &'static str {
        match self {
            Locale::En => include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locales/en.json")),
            Locale::Es => include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locales/es.json")),
            Locale::Fr => include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locales/fr.json")),
            Locale::De => include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locales/de.json")),
            Locale::PtBr => {
                include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locales/pt-BR.json"))
            }
            Locale::Hi => include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locales/hi.json")),
            Locale::Ja => include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locales/ja.json")),
            Locale::Ar => include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locales/ar.json")),
            Locale::ZhCn => {
                include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locales/zh-CN.json"))
            }
            Locale::Ko => include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locales/ko.json")),
        }
    }
}

// Process-wide locale signal so `translate()` calls outside a reactive context
// still re-run when language changes.
thread_local! {
    static ACTIVE_LOCALE: Cell<Option<RwSignal<Locale>>> = const { Cell::new(None) };
}

fn install_active_locale(signal: RwSignal<Locale>) {
    ACTIVE_LOCALE.with(|c| c.set(Some(signal)));
}

/// Current UI locale signal, if any `I18n` provider has installed one.
pub fn active_locale_signal() -> Option<RwSignal<Locale>> {
    ACTIVE_LOCALE.with(|c| c.get())
}

#[derive(Clone, Copy)]
pub struct I18n {
    pub locale: RwSignal<Locale>,
}

impl I18n {
    /// Provide with auto-detected locale (product apps).
    pub fn provide() -> Self {
        Self::provide_with_initial(detect_initial_locale())
    }

    /// Provide with an explicit initial locale (web: URL prefix / stored preference).
    pub fn provide_with_initial(initial: Locale) -> Self {
        let ctx = I18n {
            locale: RwSignal::new(initial),
        };
        provide_context(ctx);
        install_active_locale(ctx.locale);
        set_document_locale(initial);
        nexxupp_api::set_api_locale(initial.code());
        ctx
    }

    pub fn use_ctx() -> Self {
        expect_context::<I18n>()
    }

    pub fn set_locale(&self, locale: Locale) {
        if self.locale.get_untracked() == locale {
            return;
        }
        self.locale.set(locale);
        save_locale(locale);
        set_document_locale(locale);
        nexxupp_api::set_api_locale(locale.code());
    }

    pub fn set_locale_code(&self, code: &str) {
        self.set_locale(Locale::from_code(code));
    }

    pub fn t(&self, key: &'static str) -> String {
        translate_for(self.locale.get(), key)
    }

    pub fn localize(&self, path: &str) -> String {
        localize_path(path, self.locale.get())
    }
}

fn catalog() -> &'static HashMap<Locale, HashMap<String, String>> {
    static CACHE: OnceLock<HashMap<Locale, HashMap<String, String>>> = OnceLock::new();
    CACHE.get_or_init(|| {
        Locale::ALL
            .into_iter()
            .map(|locale| {
                let parsed: HashMap<String, String> =
                    serde_json::from_str(locale.json_raw()).expect("valid locale json");
                (locale, parsed)
            })
            .collect()
    })
}

fn en_catalog() -> &'static HashMap<String, String> {
    catalog().get(&Locale::En).expect("en catalog")
}

/// Translate for an explicit locale (web API).
pub fn translate(locale: Locale, key: &str) -> String {
    translate_for(locale, key)
}

/// Translate for a locale, falling back to English, then the raw key.
pub fn translate_for(locale: Locale, key: &str) -> String {
    catalog()
        .get(&locale)
        .and_then(|c| c.get(key))
        .cloned()
        .or_else(|| en_catalog().get(key).cloned())
        .unwrap_or_else(|| key.to_string())
}

pub fn localize_path(path: &str, locale: Locale) -> String {
    let path = if path.is_empty() { "/" } else { path };
    match locale {
        Locale::En => path.to_string(),
        _ if path == "/" => format!("/{}", locale.url_segment()),
        _ => format!("/{}{}", locale.url_segment(), path),
    }
}

pub fn strip_locale_prefix(path: &str) -> (String, Locale) {
    let normalized = {
        let trimmed = path.trim_end_matches('/');
        if trimmed.is_empty() {
            "/".to_string()
        } else {
            trimmed.to_string()
        }
    };

    for locale in Locale::ALL {
        if locale == Locale::En {
            continue;
        }
        let prefix = format!("/{}", locale.url_segment());
        if normalized == prefix {
            return ("/".to_string(), locale);
        }
        if let Some(rest) = normalized.strip_prefix(&format!("{prefix}/")) {
            return (format!("/{rest}"), locale);
        }
    }

    (normalized, Locale::En)
}

pub fn is_known_route(path: &str) -> bool {
    let (stripped, _) = strip_locale_prefix(path);
    matches!(
        stripped.as_str(),
        "/" | "/company"
            | "/contact"
            | "/news"
            | "/products"
            | "/enable"
            | "/oauth/authorize"
            | "/auth"
            | "/auth/reset-password"
            | "/auth/verify"
            | "/login"
            | "/signup"
            | "/account"
            | "/reset-password"
            | "/verify"
    ) || stripped.starts_with("/news/")
        || stripped.starts_with("/products/")
        || stripped.starts_with("/legal/")
}

pub fn save_locale(locale: Locale) {
    if let Some(window) = web_sys::window()
        && let Ok(Some(storage)) = window.local_storage()
    {
        let _ = storage.set_item(STORAGE_KEY, locale.url_segment());
    }
}

pub fn load_stored_locale() -> Option<Locale> {
    if let Some(window) = web_sys::window()
        && let Ok(Some(storage)) = window.local_storage()
    {
        if let Some(value) = storage.get_item(STORAGE_KEY).ok().flatten()
            && let Some(locale) = Locale::from_storage(&value)
        {
            return Some(locale);
        }
        // Legacy product-app settings blob.
        if let Some(raw) = storage.get_item(LEGACY_SETTINGS_KEY).ok().flatten()
            && let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw)
            && let Some(code) = v.get("locale").and_then(|x| x.as_str())
        {
            return Some(Locale::from_code(code));
        }
    }
    None
}

pub fn locale_from_pathname(path: &str) -> Locale {
    let (_, locale) = strip_locale_prefix(path);
    locale
}

/// User preference: localStorage first, then URL prefix on first visit.
pub fn resolve_initial_locale(pathname: &str) -> Locale {
    if let Some(stored) = load_stored_locale() {
        return stored;
    }
    let locale = locale_from_pathname(pathname);
    save_locale(locale);
    locale
}

/// Preferred locale while navigating: stored choice wins over URL prefix.
pub fn preferred_locale(pathname: &str) -> Locale {
    load_stored_locale().unwrap_or_else(|| locale_from_pathname(pathname))
}

pub fn switch_locale_path(current_path: &str, new_locale: Locale) -> String {
    let (stripped, _) = strip_locale_prefix(current_path);
    localize_path(&stripped, new_locale)
}

pub fn set_document_locale(locale: Locale) {
    if let Some(window) = web_sys::window()
        && let Some(document) = window.document()
        && let Some(html) = document.document_element()
    {
        let _ = html.set_attribute("lang", locale.html_lang());
        let _ = html.set_attribute("dir", if locale.is_rtl() { "rtl" } else { "ltr" });
    }
}

/// Update the browser tab title (e.g. news article SEO title).
pub fn set_document_title(title: &str) {
    if let Some(window) = web_sys::window()
        && let Some(document) = window.document()
    {
        document.set_title(title);
    }
}

/// Absolutize a path against the main Nexxupp site origin (product apps).
pub fn main_app_href(path: &str) -> String {
    let base = web_sys::window()
        .and_then(|w| js_sys::Reflect::get(&w, &"NEXXUPP_MAIN_URL".into()).ok())
        .and_then(|v| v.as_string())
        .unwrap_or_else(|| "http://localhost:4000".to_string());
    let path = if path.starts_with('/') { path } else { "/" };
    format!("{}{}", base.trim_end_matches('/'), path)
}

/// Product-app locale detection: stored preference → browser language → English.
fn detect_initial_locale() -> Locale {
    if let Some(window) = web_sys::window() {
        if let Some(locale) = load_stored_locale() {
            return locale;
        }
        if let Some(nav) = window.navigator().language() {
            let lower = nav.to_ascii_lowercase();
            if lower.starts_with("es") {
                return Locale::Es;
            }
            if lower.starts_with("fr") {
                return Locale::Fr;
            }
            if lower.starts_with("de") {
                return Locale::De;
            }
            if lower.starts_with("pt") {
                return Locale::PtBr;
            }
            if lower.starts_with("hi") {
                return Locale::Hi;
            }
            if lower.starts_with("ja") {
                return Locale::Ja;
            }
            if lower.starts_with("ar") {
                return Locale::Ar;
            }
            if lower.starts_with("zh") {
                return Locale::ZhCn;
            }
            if lower.starts_with("ko") {
                return Locale::Ko;
            }
        }
    }
    Locale::En
}

#[allow(dead_code)]
#[derive(Deserialize)]
struct LocaleFile {
    #[serde(flatten)]
    entries: HashMap<String, String>,
}
