use leptos::ev;
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;

use crate::api::ApiClient;
use crate::auth_session::AuthSession;
use crate::components::lucide::{LogOut, Plus};
use crate::i18n::translate;
use crate::oauth::{self, CalendarAccount};

fn account_initial(email: &str) -> String {
    email
        .chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "?".to_string())
}

#[component]
pub fn AccountMenu(
    session: AuthSession,
    #[prop(into)] overlay_open: Signal<bool>,
) -> impl IntoView {
    let api = expect_context::<ApiClient>();
    let (open, set_open) = signal(false);
    let (others, set_others) = signal::<Vec<CalendarAccount>>(Vec::new());

    Effect::new(move |_| {
        if overlay_open.get() {
            set_open.set(false);
        }
    });

    // Load the multi-account list from the server each time the menu opens.
    Effect::new({
        let api = api.clone();
        move |_| {
            if !open.get() {
                return;
            }
            let api = api.clone();
            spawn_local(async move {
                if let Ok(accounts) = oauth::fetch_accounts(&api).await {
                    set_others.set(accounts);
                }
            });
        }
    });

    let current_email = Signal::derive(move || {
        session
            .user
            .get()
            .map(|u| u.email.clone())
            .unwrap_or_default()
    });
    let current_name = Signal::derive(move || {
        session
            .user
            .get()
            .and_then(|u| u.username.clone())
            .unwrap_or_default()
    });
    let current_avatar = Signal::derive(move || {
        session
            .user
            .get()
            .and_then(|u| u.avatar_url.clone())
            .unwrap_or_default()
    });

    let switch_to = Callback::new({
        let api = api.clone();
        move |email: String| {
            set_open.set(false);
            let api = api.clone();
            spawn_local(async move {
                if oauth::switch_account(&api, &email).await.is_ok() {
                    let _ = web_sys::window().and_then(|w| w.location().set_href("/").ok());
                } else {
                    // No valid session yet — fall back to a normal login for that account.
                    let _ = oauth::start_login_for_account(&email);
                }
            });
        }
    });

    let sign_out = Callback::new({
        let api = api.clone();
        move |_: ()| {
            set_open.set(false);
            session.sign_out(&api);
        }
    });

    view! {
        <div class="cal-account-menu-root">
            <button
                type="button"
                class="cal-account-menu-trigger"
                class:cal-account-menu-trigger--open=move || open.get()
                aria-haspopup="menu"
                aria-expanded=move || open.get()
                aria-label=move || translate("calendar.account.switch")
                title=move || translate("calendar.account.switch")
                on:click=move |_| set_open.set(!open.get_untracked())
            >
                <Show
                    when=move || !current_avatar.get().is_empty()
                    fallback=move || {
                        let initial = account_initial(&current_email.get());
                        view! { <span class="cal-account-menu-trigger-initial">{initial}</span> }
                    }
                >
                    <img class="cal-account-menu-trigger-img" src=current_avatar alt="" draggable="false" />
                </Show>
            </button>

            <Show when=move || open.get()>
                <button
                    type="button"
                    class="cal-account-menu-dismiss"
                    aria-hidden="true"
                    tabindex="-1"
                    on:click=move |_| set_open.set(false)
                />
                <div
                    class="cal-account-menu-panel"
                    role="menu"
                    aria-label=move || translate("calendar.account.switch")
                    on:keydown=move |ev: ev::KeyboardEvent| {
                        if ev.key() == "Escape" {
                            set_open.set(false);
                        }
                    }
                >
                    <div class="cal-account-menu-head">
                        <Show
                            when=move || !current_avatar.get().is_empty()
                            fallback=move || {
                                let initial = account_initial(&current_email.get());
                                view! {
                                    <span class="cal-account-menu-avatar cal-account-menu-avatar--initial">
                                        {initial}
                                    </span>
                                }
                            }
                        >
                            <img class="cal-account-menu-avatar" src=current_avatar alt="" draggable="false" />
                        </Show>
                        <span class="cal-account-menu-head-text">
                            <span class="cal-account-menu-name">
                                {move || {
                                    let name = current_name.get();
                                    if name.is_empty() {
                                        current_email.get()
                                    } else {
                                        name
                                    }
                                }}
                            </span>
                            <span class="cal-account-menu-email">{move || current_email.get()}</span>
                        </span>
                    </div>

                    {move || {
                        let current = current_email.get_untracked();
                        let accounts: Vec<_> = others
                            .get()
                            .into_iter()
                            .filter(|a| a.email != current)
                            .collect();
                        (!accounts.is_empty()).then(|| {
                            view! {
                                <>
                                    <div class="cal-account-menu-divider"></div>
                                    <p class="cal-account-menu-label">
                                        {move || translate("calendar.account.switch_to")}
                                    </p>
                                    {accounts.into_iter().map(|account| {
                                        let email = account.email.clone();
                                        let label = account
                                            .username
                                            .clone()
                                            .unwrap_or_else(|| account.email.clone());
                                        let initial = account_initial(&account.email);
                                        let avatar_url = account.avatar_url.clone();
                                        view! {
                                            <button
                                                type="button"
                                                role="menuitem"
                                                class="cal-account-menu-row"
                                                on:click=move |_| switch_to.run(email.clone())
                                            >
                                                <span class="cal-account-menu-avatar cal-account-menu-avatar--sm">
                                                    {avatar_url.clone().map(|url| {
                                                        view! {
                                                            <img
                                                                class="cal-account-menu-avatar-img"
                                                                src=url
                                                                alt=""
                                                                draggable="false"
                                                                on:error=move |ev| {
                                                                    let el: Option<web_sys::HtmlImageElement> = ev
                                                                        .target()
                                                                        .and_then(|t| {
                                                                            t.dyn_into::<web_sys::HtmlImageElement>()
                                                                                .ok()
                                                                        });
                                                                    if let Some(el) = el {
                                                                        let _ = el.set_attribute(
                                                                            "src",
                                                                            "data:image/gif;base64,R0lGODlhAQABAAD/ACwAAAAAAQABAAACADs=",
                                                                        );
                                                                    }
                                                                }
                                                            />
                                                        }
                                                    })}
                                                    <span class="cal-account-menu-avatar-initial">{initial}</span>
                                                </span>
                                                <span class="cal-account-menu-row-text">
                                                    <span class="cal-account-menu-row-name">{label}</span>
                                                    <span class="cal-account-menu-row-email">{account.email}</span>
                                                </span>
                                            </button>
                                        }
                                    }).collect_view()}
                                </>
                            }
                        })
                    }}

                    <div class="cal-account-menu-divider"></div>
                    <button
                        type="button"
                        role="menuitem"
                        class="cal-account-menu-action"
                        on:click=move |_| {
                            set_open.set(false);
                            let _ = oauth::start_login_with_prompt(oauth::LoginPrompt::ChooseAccount);
                        }
                    >
                        <Plus class="cal-account-menu-action-icon" />
                        <span>{move || translate("calendar.account.add")}</span>
                    </button>
                    <button
                        type="button"
                        role="menuitem"
                        class="cal-account-menu-action cal-account-menu-action--danger"
                        on:click=move |_| sign_out.run(())
                    >
                        <LogOut class="cal-account-menu-action-icon" />
                        <span>{move || translate("calendar.shell.sign_out")}</span>
                    </button>
                </div>
            </Show>
        </div>
    }
}
