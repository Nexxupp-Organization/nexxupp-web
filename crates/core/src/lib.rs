//! Shared pure Rust logic for the Nexxupp frontend workspace.
//!
//! This crate must stay free of `web-sys`/`gloo-*`/Leptos so it can be reused
//! from the web, desktop (Tauri), and future platform crates.

pub mod events;
pub mod url_util;
