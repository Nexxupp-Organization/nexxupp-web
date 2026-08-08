use leptos::ev;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::auth_session::AuthSession;
use crate::components::lucide::{LogOut, Plus};
use crate::i18n::translate;
use crate::oauth;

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
    let (open, set_open) = signal(false);

    Effect::new(move |_| {
        if overlay_open.get() {
            set_open.set(false);
        }
    });

    let current_email = Signal::derive(move || {
        session
            .user
            .get()
            .map(|u| u.email.clone())
            .or_else(oauth::active_account_email)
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

    let current = current_email.get_untracked();
    let others: Vec<_> = oauth::available_accounts()
        .into_iter()
        .filter(|a| a.email != current)
        .collect();

    let switch_to = move |email: String| {
        if oauth::activate_account(&email) {
            let _ = web_sys::window().and_then(|w| w.location().set_href("/").ok());
        } else {
            let _ = oauth::start_login_for_account(&email);
        }
    };

    let sign_out = move |_| {
        set_open.set(false);
        session.mark_logged_out();
    };

    let others_view = (!others.is_empty()).then(|| {
        let rows: Vec<_> = others
            .into_iter()
            .map(|account| {
                let email = account.email.clone();
                let label = account.name.clone().unwrap_or_else(|| account.email.clone());
                let initial = account_initial(&account.email);
                let avatar_url = account.avatar_url.clone();
                view! {
                    <button
                        type="button"
                        role="menuitem"
                        class="cal-account-menu-row"
                        on:click=move |_| {
                            set_open.set(false);
                            switch_to(email.clone());
                        }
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
            })
            .collect();
        view! {
            <>
                <div class="cal-account-menu-divider"></div>
                <p class="cal-account-menu-label">
                    {move || translate("calendar.account.switch_to")}
                </p>
                {rows}
            </>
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

                    {others_view.clone()}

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
                        on:click=move |_| sign_out(())
                    >
                        <LogOut class="cal-account-menu-action-icon" />
                        <span>{move || translate("calendar.shell.sign_out")}</span>
                    </button>
                </div>
            </Show>
        </div>
    }
}
