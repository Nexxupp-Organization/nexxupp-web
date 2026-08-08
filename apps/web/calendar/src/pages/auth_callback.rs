use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_query_map;

use crate::api::ApiClient;
use crate::auth_session::AuthSession;
use crate::components::{AuthFormHeading, AuthSplitShell};
use crate::oauth;

#[component]
pub fn OAuthCallbackPage() -> impl IntoView {
    let api = expect_context::<ApiClient>();
    let session = AuthSession::use_ctx();
    let query = use_query_map();
    let (message, set_message) = signal(crate::i18n::translate("calendar.oauth.callback"));
    let (failed, set_failed) = signal(false);
    let (started, set_started) = signal(false);

    Effect::new(move |_| {
        if started.get_untracked() {
            return;
        }

        let code = query.get().get("code");
        let state = query.get().get("state");
        let error = query.get().get("error");

        if let Some(err) = error {
            set_failed.set(true);
            set_message.set(format!(
                "{}: {err}",
                crate::i18n::translate("calendar.oauth.error")
            ));
            return;
        }

        let (Some(code), Some(state)) = (code.as_deref(), state.as_deref()) else {
            set_failed.set(true);
            set_message.set("Missing OAuth callback parameters.".to_string());
            return;
        };

        set_started.set(true);
        let api = api.clone();
        let code = code.to_string();
        let state = state.to_string();
        spawn_local(async move {
            // Server-side code exchange: sets the HttpOnly session cookie and keeps
            // the refresh token out of the browser. Only the access token comes back.
            match oauth::establish_session(&api, &code, &state).await {
                Ok(response) => {
                    let user = &response.user;
                    oauth::remember_account(
                        &user.email,
                        user.username.as_deref(),
                        user.avatar_url.as_deref(),
                    );
                    session.mark_logged_in_with_token(response.access_token.clone());
                    let _ = web_sys::window().and_then(|w| w.location().set_href("/").ok());
                }
                Err(err) => {
                    set_failed.set(true);
                    set_message.set(err.to_string());
                }
            }
        });
    });

    view! {
        <AuthSplitShell active_step=1>
            <AuthFormHeading
                title_key="calendar.gate.auth_title"
                body_key="calendar.gate.auth_body"
            />
            <Show when=move || !failed.get() fallback=move || view! { <span></span> }>
                <div class="mb-6 h-10 w-10 rounded-full border-2 border-hairline border-t-white animate-spin"></div>
            </Show>
            <p class="auth-form-body">{move || message.get()}</p>
            <Show when=move || failed.get()>
                <button
                    type="button"
                    class="auth-cta"
                    on:click=move |_| {
                        let _ = oauth::start_login();
                    }
                >
                    {crate::i18n::translate("calendar.gate.login")}
                    <span class="auth-cta-arrow">
                        <svg width="14" height="14" viewBox="0 0 16 16" fill="none" aria-hidden="true">
                            <path d="M3 8h10M9 4l4 4-4 4" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
                        </svg>
                    </span>
                </button>
            </Show>
        </AuthSplitShell>
    }
}
