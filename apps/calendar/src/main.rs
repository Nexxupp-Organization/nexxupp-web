pub mod api;
pub mod app;
pub mod auth_session;
pub mod components;
pub mod i18n;
pub mod oauth;
pub mod pages;
pub mod soft_load;

use app::App;
use leptos::prelude::*;

fn main() {
    mount_to_body(App);
}
