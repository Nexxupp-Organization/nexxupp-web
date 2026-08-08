//! Shared Leptos frontend for the Nexxupp platform.
//!
//! Consumed by platform binaries: `apps/web/web` and `apps/web/calendar` (Trunk/WASM)
//! and `apps/tauri` (desktop/mobile webview).

pub mod app;
pub mod app_urls;
pub mod auth_session;
pub mod components;
pub mod i18n;
pub mod pages;
pub mod soft_load;
