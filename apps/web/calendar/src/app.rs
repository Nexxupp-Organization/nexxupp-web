use futures::StreamExt;
use gloo_timers::future::IntervalStream;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;

use crate::api::ApiClient;
use crate::auth_session::AuthSession;
use crate::components::CalendarShell;
use crate::i18n::I18n;
use crate::oauth;
use crate::pages::{CalendarPage, OAuthCallbackPage, api_with_device};

#[component]
pub fn App() -> impl IntoView {
    console_error_panic_hook::set_once();

    view! {
        <Router>
            <AppShell />
        </Router>
    }
}

#[component]
fn AppShell() -> impl IntoView {
    let i18n = I18n::provide();
    let api = api_with_device(&ApiClient::new());
    provide_context(api.clone());
    let session = AuthSession::provide(&api);

    Effect::new(move |_| {
        let api = api.clone();
        let session = session;
        spawn_local(async move {
            let mut ticker = IntervalStream::new(12 * 60 * 1000);
            while ticker.next().await.is_some() {
                if !session.logged_in.get_untracked() || oauth::load_tokens().is_none() {
                    continue;
                }
                let api = api.with_bearer_token(
                    oauth::load_tokens()
                        .map(|t| t.access_token)
                        .unwrap_or_default(),
                );
                if api.refresh_session().await.is_err() {
                    session.mark_logged_out();
                }
            }
        });
    });

    view! {
        <CalendarShell>
            <Routes fallback=|| view! { <CalendarPage /> }>
                <Route path=path!("/") view=CalendarPage />
                <Route path=path!("/calendar") view=CalendarPage />
                <Route path=path!("/auth/callback") view=OAuthCallbackPage />
            </Routes>
        </CalendarShell>
        <span class="sr-only">{move || i18n.t("calendar.title")}</span>
    }
}
