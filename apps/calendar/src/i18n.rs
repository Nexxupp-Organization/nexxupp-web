//! i18n for the calendar app: shared catalogs/locale handling from `nexxupp-app`
//! plus a reactive `translate(key)` that re-renders on language change.

use leptos::prelude::{Get, GetUntracked, Set, use_context};

pub use nexxupp_app::i18n::*;

/// Translate `key` for the active locale (falls back to English, then the key).
///
/// Reactive: call from a closure (`move || translate(...)`) so the UI re-renders
/// when the user switches language — no reload needed.
pub fn translate(key: &str) -> String {
    let locale = if let Some(sig) = nexxupp_app::i18n::active_locale_signal() {
        sig.get()
    } else if let Some(i18n) = use_context::<I18n>() {
        i18n.locale.get()
    } else {
        Locale::En
    };
    translate_for(locale, key)
}

/// Update the active UI locale without a full page reload.
pub fn set_active_locale_code(code: &str) {
    let locale = Locale::from_code(code);
    if let Some(i18n) = use_context::<I18n>() {
        i18n.set_locale(locale);
        return;
    }
    if let Some(sig) = nexxupp_app::i18n::active_locale_signal()
        && sig.get_untracked() != locale
    {
        sig.set(locale);
        set_document_locale(locale);
        nexxupp_api::set_api_locale(locale.code());
    }
}
