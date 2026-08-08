use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::{use_location, use_query_map};

use crate::auth_session::AuthSession;
use crate::i18n::{I18n, translate};
use nexxupp_api::{ApiClient, OAuthConsentRequest};
use nexxupp_core::url_util::{path_with_search, strip_query_param};

const FIRST_PARTY_CLIENTS: &[&str] = &["calendar-web"];

#[component]
pub fn OAuthAuthorizePage() -> impl IntoView {
    let i18n = I18n::use_ctx();
    let api = expect_context::<ApiClient>();
    let session = AuthSession::use_ctx();
    let query = use_query_map();
    let location = use_location();

    let (status, set_status) = signal("".to_string());
    let (client_name, set_client_name) = signal("Nexxupp app".to_string());
    let (working, set_working) = signal(false);

    let params = Memo::new(move |_| {
        let q = query.get();
        OAuthParams {
            client_id: q.get("client_id").unwrap_or_default(),
            redirect_uri: q.get("redirect_uri").unwrap_or_default(),
            scope: q
                .get("scope")
                .unwrap_or_else(|| "openid profile email".to_string()),
            state: q.get("state").unwrap_or_default(),
            code_challenge: q.get("code_challenge").unwrap_or_default(),
            code_challenge_method: q
                .get("code_challenge_method")
                .unwrap_or_else(|| "S256".to_string()),
            response_type: q.get("response_type").unwrap_or_default(),
        }
    });

    Effect::new(move |_| {
        let p = params.get();
        let search = location.search.get();

        // Leptos hydrates query params after first paint — don't latch a false error.
        if search.is_empty() && p.client_id.is_empty() {
            return;
        }

        if p.response_type != "code" {
            set_status.set("Invalid OAuth request: response_type must be code.".to_string());
            return;
        }
        if p.client_id.is_empty()
            || p.redirect_uri.is_empty()
            || p.code_challenge.is_empty()
            || p.state.is_empty()
        {
            set_status.set("Invalid OAuth request: missing required parameters.".to_string());
            return;
        }

        set_status.set(String::new());
        set_client_name.set(human_client_name(&p.client_id));
    });

    // After auth, land back on authorize without `prompt=login` (otherwise we logout-loop).
    let return_to = Memo::new(move |_| {
        strip_query_param(
            &path_with_search(&location.pathname.get(), &location.search.get()),
            "prompt",
        )
    });

    let force_login = Memo::new(move |_| query.get().get("prompt").as_deref() == Some("login"));

    Effect::new({
        let api = api.clone();
        move |_| {
            if session.checking.get() {
                return;
            }

            if force_login.get() && session.logged_in.get() {
                let target = return_to.get_untracked();
                let login_hint = query.get_untracked().get("login_hint").unwrap_or_default();
                set_working.set(true);
                let api = api.clone();
                spawn_local(async move {
                    let _ = api.auth_logout().await;
                    session.mark_logged_out();
                    let mut auth_url =
                        format!("/auth?return_to={}", js_sys::encode_uri_component(&target));
                    if !login_hint.is_empty() {
                        auth_url.push_str("&login_hint=");
                        auth_url.push_str(
                            &js_sys::encode_uri_component(&login_hint)
                                .as_string()
                                .unwrap_or_default(),
                        );
                    }
                    let _ = web_sys::window().and_then(|w| w.location().set_href(&auth_url).ok());
                });
                return;
            }

            if !session.logged_in.get() {
                let target = return_to.get_untracked();
                let login_hint = query.get_untracked().get("login_hint").unwrap_or_default();
                let mut auth_url =
                    format!("/auth?return_to={}", js_sys::encode_uri_component(&target));
                if !login_hint.is_empty() {
                    auth_url.push_str("&login_hint=");
                    auth_url.push_str(
                        &js_sys::encode_uri_component(&login_hint)
                            .as_string()
                            .unwrap_or_default(),
                    );
                }
                let _ = web_sys::window().and_then(|w| w.location().set_href(&auth_url).ok());
                return;
            }

            let p = params.get_untracked();
            if !status.get_untracked().is_empty() || working.get_untracked() {
                return;
            }

            if FIRST_PARTY_CLIENTS.contains(&p.client_id.as_str()) {
                set_working.set(true);
                submit_consent(api.clone(), p, true, set_status, set_working, move |url| {
                    let _ = web_sys::window().and_then(|w| w.location().set_href(&url).ok());
                });
            }
        }
    });

    let on_allow = Callback::new({
        let api = api.clone();
        let p = params;
        move |_: ()| {
            submit_consent(
                api.clone(),
                p.get_untracked(),
                true,
                set_status,
                set_working,
                |url| {
                    let _ = web_sys::window().and_then(|w| w.location().set_href(&url).ok());
                },
            );
        }
    });

    let on_deny = Callback::new({
        let api = api.clone();
        let p = params;
        move |_: ()| {
            submit_consent(
                api.clone(),
                p.get_untracked(),
                false,
                set_status,
                set_working,
                |url| {
                    let _ = web_sys::window().and_then(|w| w.location().set_href(&url).ok());
                },
            );
        }
    });

    view! {
        <section class="w-full max-w-lg mx-auto px-6 py-20 sm:py-24 space-y-6">
            <p class="text-xs font-semibold uppercase tracking-[0.12em] text-sage-light">
                "Nexxupp"
            </p>
            <h1 class="text-2xl sm:text-3xl font-semibold text-hero tracking-[-0.02em]">
                {move || translate(i18n.locale.get(), "oauth.authorize.title")}
            </h1>
            <p class="text-sage leading-relaxed">
                {move || translate(i18n.locale.get(), "oauth.authorize.body")}
                " "
                <strong class="text-hero">{move || client_name.get()}</strong>
            </p>
            <div class="rounded-xl border border-line bg-canvas-muted px-4 py-3">
                <p class="text-xs font-semibold uppercase tracking-[0.08em] text-sage-light mb-1">
                    {move || translate(i18n.locale.get(), "oauth.authorize.scopes")}
                </p>
                <p class="text-sm text-sage font-mono break-all">
                    {move || params.get().scope}
                </p>
            </div>

            {move || {
                let msg = status.get();
                (!msg.is_empty()).then(|| view! {
                    <p class="text-sm text-red-600">{msg}</p>
                })
            }}

            <Show when=move || {
                working.get() || FIRST_PARTY_CLIENTS.contains(&params.get().client_id.as_str())
            }>
                <p class="text-sage-light animate-pulse">
                    {move || translate(i18n.locale.get(), "oauth.authorize.redirecting")}
                </p>
            </Show>
            <Show when=move || {
                !working.get() && !FIRST_PARTY_CLIENTS.contains(&params.get().client_id.as_str())
            }>
                <div class="flex flex-wrap gap-3 pt-2">
                    <button
                        type="button"
                        class="inline-flex items-center justify-center min-h-10 px-5 rounded-[0.65rem] text-sm font-medium bg-brand text-canvas border border-brand"
                        on:click=move |_| on_allow.run(())
                    >
                        {move || translate(i18n.locale.get(), "oauth.authorize.allow")}
                    </button>
                    <button
                        type="button"
                        class="inline-flex items-center justify-center min-h-10 px-5 rounded-[0.65rem] text-sm font-medium bg-transparent text-sage-dark border border-line"
                        on:click=move |_| on_deny.run(())
                    >
                        {move || translate(i18n.locale.get(), "oauth.authorize.deny")}
                    </button>
                </div>
            </Show>
        </section>
    }
}

#[derive(Clone, PartialEq)]
struct OAuthParams {
    client_id: String,
    redirect_uri: String,
    scope: String,
    state: String,
    code_challenge: String,
    code_challenge_method: String,
    response_type: String,
}

fn human_client_name(client_id: &str) -> String {
    match client_id {
        "calendar-web" => "Nexxupp Calendar".to_string(),
        other => other.replace('-', " "),
    }
}

fn submit_consent(
    api: ApiClient,
    params: OAuthParams,
    approved: bool,
    set_status: WriteSignal<String>,
    set_working: WriteSignal<bool>,
    on_redirect: impl Fn(String) + 'static,
) {
    set_working.set(true);
    spawn_local(async move {
        let body = OAuthConsentRequest {
            client_id: params.client_id,
            redirect_uri: params.redirect_uri,
            scope: params.scope,
            state: params.state,
            code_challenge: params.code_challenge,
            code_challenge_method: params.code_challenge_method,
            approved,
        };

        match api.oauth_consent(&body).await {
            Ok(resp) => on_redirect(resp.redirect_url),
            Err(err) => {
                let hint = if err.to_string().contains("404") {
                    " Restart the Nexxupp backend (cargo run) so OAuth routes are available."
                } else {
                    ""
                };
                set_status.set(format!("{err}{hint}"));
                set_working.set(false);
            }
        }
    });
}
