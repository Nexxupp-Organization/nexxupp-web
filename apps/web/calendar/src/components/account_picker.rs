use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::components::{AuthFormHeading, AuthSplitShell};
use crate::i18n::translate;
use crate::oauth::{self, RecentAccount};

fn account_initial(email: &str) -> String {
    email
        .chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "?".to_string())
}

#[component]
pub fn AccountPicker(
    accounts: Vec<RecentAccount>,
    #[prop(optional, into)] title_key: Option<&'static str>,
    #[prop(optional, into)] body_key: Option<&'static str>,
) -> impl IntoView {
    let title_key = title_key.unwrap_or("calendar.gate.choose_account_title");
    let body_key = body_key.unwrap_or("calendar.gate.choose_account_body");

    view! {
        <AuthSplitShell active_step=1>
            <AuthFormHeading title_key=title_key body_key=body_key />

            <div class="auth-accounts">
                {accounts.into_iter().map(|account| {
                    let email = account.email.clone();
                    let label = account.name.clone().unwrap_or_else(|| account.email.clone());
                    let initial = account_initial(&account.email);
                    view! {
                        <button
                            type="button"
                            class="auth-account"
                            on:click=move |_| {
                                let _ = oauth::start_login_for_account(&email);
                            }
                        >
                            <span class="auth-avatar">
                                <span class="auth-avatar-initial">{initial}</span>
                                {account.avatar_url.clone().map(|url| {
                                    view! {
                                        <img
                                            class="auth-avatar-img"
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
                            </span>
                            <span class="min-w-0 flex-1">
                                <span class="auth-account-name">{label}</span>
                                <span class="auth-account-email">{account.email}</span>
                            </span>
                            <span class="auth-account-chevron">
                                <svg width="14" height="14" viewBox="0 0 16 16" fill="none" aria-hidden="true">
                                    <path d="M6 4l4 4-4 4" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
                                </svg>
                            </span>
                        </button>
                    }
                }).collect_view()}
            </div>

            <div class="auth-or">
                <span>{move || translate("calendar.gate.or")}</span>
            </div>

            <button
                type="button"
                class="auth-cta"
                on:click=move |_| {
                    let _ = oauth::start_login_with_prompt(oauth::LoginPrompt::ChooseAccount);
                }
            >
                {move || translate("calendar.gate.choose_account")}
                <span class="auth-cta-arrow">
                    <svg width="14" height="14" viewBox="0 0 16 16" fill="none" aria-hidden="true">
                        <path d="M3 8h10M9 4l4 4-4 4" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>
                    </svg>
                </span>
            </button>

            <p class="auth-hint">{move || translate("calendar.gate.oauth_hint")}</p>
        </AuthSplitShell>
    }
}
