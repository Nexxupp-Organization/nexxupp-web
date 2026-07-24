pub mod api;
pub mod app;
pub mod app_urls;
pub mod auth_session;
pub mod components;
pub mod i18n;
pub mod pages;
pub mod soft_load;
pub mod url_util;

use app::App;
use leptos::prelude::*;

fn main() {
    mount_to_body(App);
}
