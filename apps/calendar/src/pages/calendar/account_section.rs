//! Account management — profile, avatar, password, MFA, sessions, export/delete.
//! Rendered inside the Account tab of the settings drawer (live sessions only).

use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use web_sys::File;

use super::toast_layer::ToastBus;
use crate::api::{
    ApiClient, ChangePasswordRequest, MfaEnableRequest, MfaSetupResponse, MfaStatusResponse,
    SessionResponse, UpdateProfileRequest, UserResponse,
};
use crate::auth_session::AuthSession;
use crate::i18n::translate;

#[component]
pub fn AccountSections(is_demo: Signal<bool>, on_sign_out: Callback<()>) -> impl IntoView {
    let api = expect_context::<ApiClient>();
    let session = AuthSession::use_ctx();
    let toast = ToastBus::use_ctx();

    let profile = RwSignal::new(None::<UserResponse>);
    let mfa = RwSignal::new(None::<MfaStatusResponse>);
    let sessions = RwSignal::new(Vec::<SessionResponse>::new());

    let load_api = api.clone();
    Effect::new(move |_| {
        if is_demo.get_untracked() || !session.logged_in.get_untracked() {
            return;
        }
        let api = load_api.clone();
        spawn_local(async move {
            match api.me().await {
                Ok(p) => profile.set(Some(p)),
                Err(e) => toast.error(format!(
                    "{}: {e}",
                    translate("calendar.account.load_failed")
                )),
            }
        });
        let api = load_api.clone();
        spawn_local(async move {
            if let Ok(m) = api.auth_mfa_status().await {
                mfa.set(Some(m));
            }
        });
        let api = load_api.clone();
        spawn_local(async move {
            if let Ok(s) = api.auth_sessions().await {
                sessions.set(s);
            }
        });
    });

    view! {
        <ProfileSection profile=profile api=api.clone() toast=toast />
        <SecuritySection api=api.clone() toast=toast on_sign_out=on_sign_out />
        <MfaSection mfa=mfa api=api.clone() toast=toast on_sign_out=on_sign_out />
        <SessionsSection sessions=sessions api=api.clone() toast=toast on_sign_out=on_sign_out />
        <DangerSection api=api.clone() toast=toast on_sign_out=on_sign_out />
    }
}

#[component]
fn ProfileSection(
    profile: RwSignal<Option<UserResponse>>,
    api: ApiClient,
    toast: ToastBus,
) -> impl IntoView {
    let username = RwSignal::new(String::new());
    let username_touched = RwSignal::new(false);
    let saving = RwSignal::new(false);
    let avatar_busy = RwSignal::new(false);
    let file_input = NodeRef::<leptos::html::Input>::new();

    // Seed the username field once the profile arrives (before the user edits).
    Effect::new(move |_| {
        if let Some(p) = profile.get()
            && !username_touched.get_untracked()
        {
            username.set(p.username.clone().unwrap_or_default());
        }
    });

    let save_username = Callback::new({
        let api = api.clone();
        move |_: ()| {
            let api = api.clone();
            let value = username.get_untracked().trim().to_string();
            spawn_local(async move {
                match api
                    .update_profile(&UpdateProfileRequest {
                        username: Some(value),
                        remove_avatar: false,
                    })
                    .await
                {
                    Ok(u) => {
                        profile.set(Some(u));
                        saving.set(false);
                        toast.success(translate("calendar.account.profile_saved"));
                    }
                    Err(e) => {
                        saving.set(false);
                        toast.error(format!(
                            "{}: {e}",
                            translate("calendar.account.save_failed")
                        ));
                    }
                }
            });
            saving.set(true);
        }
    });

    let upload = Callback::new({
        let api = api.clone();
        move |file: File| {
            let api = api.clone();
            avatar_busy.set(true);
            spawn_local(async move {
                match api.upload_avatar(file).await {
                    Ok(u) => {
                        profile.set(Some(u));
                        avatar_busy.set(false);
                        toast.success(translate("calendar.account.profile_saved"));
                    }
                    Err(e) => {
                        avatar_busy.set(false);
                        toast.error(format!(
                            "{}: {e}",
                            translate("calendar.account.save_failed")
                        ));
                    }
                }
            });
        }
    });

    let remove_avatar = Callback::new({
        let api = api.clone();
        move |_: ()| {
            let api = api.clone();
            avatar_busy.set(true);
            spawn_local(async move {
                match api
                    .update_profile(&UpdateProfileRequest {
                        username: None,
                        remove_avatar: true,
                    })
                    .await
                {
                    Ok(u) => {
                        profile.set(Some(u));
                        avatar_busy.set(false);
                        toast.success(translate("calendar.account.profile_saved"));
                    }
                    Err(e) => {
                        avatar_busy.set(false);
                        toast.error(format!(
                            "{}: {e}",
                            translate("calendar.account.save_failed")
                        ));
                    }
                }
            });
        }
    });

    view! {
        <section class="cal-settings-card">
            <h3 class="cal-settings-card-title">{move || translate("calendar.account.profile")}</h3>
            <div class="cal-settings-card-body">
                <div class="cal-settings-field">
                    <span class="cal-settings-label">{move || translate("calendar.account.avatar")}</span>
                    <div class="cal-account-avatar-row">
                        {move || {
                            let p = profile.get();
                            let url = p.as_ref().and_then(|u| u.avatar_url.clone());
                            let letter = p
                                .as_ref()
                                .and_then(|u| u.username.clone())
                                .or_else(|| p.as_ref().map(|u| u.email.clone()))
                                .unwrap_or_default()
                                .chars()
                                .next()
                                .unwrap_or('?')
                                .to_uppercase()
                                .to_string();
                            if let Some(u) = url.filter(|s| !s.is_empty()) {
                                view! {
                                    <img
                                        class="cal-account-avatar cal-account-avatar--img"
                                        src=u
                                        alt=""
                                    />
                                }.into_any()
                            } else {
                                view! {
                                    <span class="cal-account-avatar cal-account-avatar--fallback">
                                        {letter}
                                    </span>
                                }.into_any()
                            }
                        }}
                        <button
                            type="button"
                            class="cal-nc-btn cal-nc-btn--ghost"
                            disabled=move || avatar_busy.get()
                            on:click=move |_| {
                                if let Some(input) = file_input.get() {
                                    input.click();
                                }
                            }
                        >
                            {move || if avatar_busy.get() {
                                translate("calendar.account.working")
                            } else {
                                translate("calendar.account.upload_avatar")
                            }}
                        </button>
                        <Show when=move || {
                            profile
                                .get()
                                .and_then(|u| u.avatar_url.clone())
                                .map(|s| !s.is_empty())
                                .unwrap_or(false)
                        }>
                            <button
                                type="button"
                                class="cal-nc-btn cal-nc-btn--ghost cal-nc-btn--danger"
                                disabled=move || avatar_busy.get()
                                on:click=move |_| remove_avatar.run(())
                            >
                                {move || translate("calendar.account.remove_avatar")}
                            </button>
                        </Show>
                        <input
                            type="file"
                            accept="image/png,image/jpeg,image/webp"
                            style="display:none"
                            node_ref=file_input
                            on:change=move |ev| {
                                let input = event_target::<web_sys::HtmlInputElement>(&ev);
                                if let Some(files) = input.files()
                                    && let Some(file) = files.get(0)
                                {
                                    upload.run(file);
                                }
                                input.set_value("");
                            }
                        />
                    </div>
                </div>
                <div class="cal-settings-field">
                    <span class="cal-settings-label">{move || translate("calendar.account.email")}</span>
                    <span class="cal-account-email">
                        {move || profile.get().map(|u| u.email).unwrap_or_default()}
                        {move || {
                            let p = profile.get();
                            let show = p.as_ref().map(|u| u.is_verified).unwrap_or(false);
                            show.then(|| view! {
                                <span class="cal-account-verified">
                                    {translate("calendar.account.verified")}
                                </span>
                            })
                        }}
                    </span>
                </div>
                <div class="cal-settings-field">
                    <span class="cal-settings-label">{move || translate("calendar.account.username")}</span>
                    <input
                        type="text"
                        class="cal-settings-input"
                        autocomplete="username"
                        prop:value=move || username.get()
                        on:input=move |ev| {
                            username.set(event_target_value(&ev));
                            username_touched.set(true);
                        }
                    />
                    <p class="cal-settings-hint">{move || translate("calendar.account.username_hint")}</p>
                    <div class="cal-account-actions">
                        <button
                            type="button"
                            class="cal-nc-btn cal-nc-btn--primary"
                            disabled=move || saving.get()
                            on:click=move |_| save_username.run(())
                        >
                            {move || if saving.get() {
                                translate("calendar.account.working")
                            } else {
                                translate("calendar.settings.save")
                            }}
                        </button>
                    </div>
                </div>
            </div>
        </section>
    }
}

#[component]
fn SecuritySection(api: ApiClient, toast: ToastBus, on_sign_out: Callback<()>) -> impl IntoView {
    let current = RwSignal::new(String::new());
    let new_pw = RwSignal::new(String::new());
    let confirm = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());
    let busy = RwSignal::new(false);

    let submit = Callback::new({
        let api = api.clone();
        move |_: ()| {
            let cur = current.get_untracked();
            let new = new_pw.get_untracked();
            let con = confirm.get_untracked();

            if cur.is_empty() || new.is_empty() || con.is_empty() {
                error.set(translate("calendar.account.password_required"));
                return;
            }
            if new != con {
                error.set(translate("calendar.account.password_mismatch"));
                return;
            }
            if new.chars().count() < 10 {
                error.set(translate("calendar.account.password_short"));
                return;
            }

            error.set(String::new());
            busy.set(true);
            let api = api.clone();
            spawn_local(async move {
                match api
                    .auth_change_password(&ChangePasswordRequest {
                        current_password: cur,
                        new_password: new,
                    })
                    .await
                {
                    Ok(_) => {
                        busy.set(false);
                        current.set(String::new());
                        new_pw.set(String::new());
                        confirm.set(String::new());
                        toast.success(translate("calendar.account.password_changed"));
                        on_sign_out.run(());
                    }
                    Err(e) => {
                        busy.set(false);
                        toast.error(format!(
                            "{}: {e}",
                            translate("calendar.account.password_error")
                        ));
                    }
                }
            });
        }
    });

    view! {
        <section class="cal-settings-card">
            <h3 class="cal-settings-card-title">{move || translate("calendar.account.security")}</h3>
            <div class="cal-settings-card-body">
                <div class="cal-settings-field">
                    <span class="cal-settings-label">{move || translate("calendar.account.change_password")}</span>
                    <input
                        type="password"
                        class="cal-settings-input"
                        autocomplete="current-password"
                        placeholder=move || translate("calendar.account.current_password")
                        prop:value=move || current.get()
                        on:input=move |ev| current.set(event_target_value(&ev))
                    />
                    <input
                        type="password"
                        class="cal-settings-input"
                        autocomplete="new-password"
                        placeholder=move || translate("calendar.account.new_password")
                        prop:value=move || new_pw.get()
                        on:input=move |ev| new_pw.set(event_target_value(&ev))
                    />
                    <input
                        type="password"
                        class="cal-settings-input"
                        autocomplete="new-password"
                        placeholder=move || translate("calendar.account.confirm_password")
                        prop:value=move || confirm.get()
                        on:input=move |ev| confirm.set(event_target_value(&ev))
                    />
                    <Show when=move || !error.get().is_empty()>
                        <p class="cal-account-error">{move || error.get()}</p>
                    </Show>
                    <div class="cal-account-actions">
                        <button
                            type="button"
                            class="cal-nc-btn cal-nc-btn--primary"
                            disabled=move || busy.get()
                            on:click=move |_| submit.run(())
                        >
                            {move || if busy.get() {
                                translate("calendar.account.working")
                            } else {
                                translate("calendar.account.change_password")
                            }}
                        </button>
                    </div>
                </div>
            </div>
        </section>
    }
}

#[component]
fn MfaSection(
    mfa: RwSignal<Option<MfaStatusResponse>>,
    api: ApiClient,
    toast: ToastBus,
    on_sign_out: Callback<()>,
) -> impl IntoView {
    let setup = RwSignal::new(None::<MfaSetupResponse>);
    let code = RwSignal::new(String::new());
    let stepup = RwSignal::new(String::new());
    let disable_open = RwSignal::new(false);
    let regen_open = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let backup_codes = RwSignal::new(Vec::<String>::new());
    let copied = RwSignal::new(false);

    let enabled = move || mfa.get().map(|m| m.mfa_enabled).unwrap_or(false);

    let start_setup = Callback::new({
        let api = api.clone();
        move |_: ()| {
            let api = api.clone();
            busy.set(true);
            spawn_local(async move {
                match api.auth_mfa_setup().await {
                    Ok(s) => {
                        setup.set(Some(s));
                        code.set(String::new());
                        busy.set(false);
                    }
                    Err(e) => {
                        busy.set(false);
                        toast.error(format!("{}: {e}", translate("calendar.account.mfa_error")));
                    }
                }
            });
        }
    });

    let enable = Callback::new({
        let api = api.clone();
        move |_: ()| {
            let value = code.get_untracked().trim().to_string();
            if value.is_empty() {
                return;
            }
            let api = api.clone();
            busy.set(true);
            spawn_local(async move {
                match api.auth_mfa_enable(&MfaEnableRequest { code: value }).await {
                    Ok(resp) => {
                        setup.set(None);
                        backup_codes.set(resp.backup_codes);
                        mfa.set(Some(MfaStatusResponse {
                            mfa_enabled: true,
                            backup_codes_remaining: 10,
                        }));
                        busy.set(false);
                        toast.success(translate("calendar.account.mfa_enabled_done"));
                    }
                    Err(e) => {
                        busy.set(false);
                        toast.error(format!("{}: {e}", translate("calendar.account.mfa_error")));
                    }
                }
            });
        }
    });

    let disable = Callback::new({
        let api = api.clone();
        move |_: ()| {
            let value = stepup.get_untracked().trim().to_string();
            if value.is_empty() {
                return;
            }
            let api = api.clone();
            busy.set(true);
            spawn_local(async move {
                match api.auth_mfa_disable(&value).await {
                    Ok(_) => {
                        busy.set(false);
                        stepup.set(String::new());
                        disable_open.set(false);
                        mfa.set(Some(MfaStatusResponse {
                            mfa_enabled: false,
                            backup_codes_remaining: 0,
                        }));
                        toast.success(translate("calendar.account.mfa_disabled_done"));
                        on_sign_out.run(());
                    }
                    Err(e) => {
                        busy.set(false);
                        toast.error(format!("{}: {e}", translate("calendar.account.mfa_error")));
                    }
                }
            });
        }
    });

    let regenerate = Callback::new({
        let api = api.clone();
        move |_: ()| {
            let value = stepup.get_untracked().trim().to_string();
            if value.is_empty() {
                return;
            }
            let api = api.clone();
            busy.set(true);
            spawn_local(async move {
                match api.auth_mfa_regenerate_backup_codes(&value).await {
                    Ok(resp) => {
                        backup_codes.set(resp.backup_codes);
                        stepup.set(String::new());
                        regen_open.set(false);
                        busy.set(false);
                        toast.success(translate("calendar.account.mfa_regenerated"));
                    }
                    Err(e) => {
                        busy.set(false);
                        toast.error(format!("{}: {e}", translate("calendar.account.mfa_error")));
                    }
                }
            });
        }
    });

    let copy_codes = Callback::new(move |_: ()| {
        let text = backup_codes.get_untracked().join("\n");
        if text.is_empty() {
            return;
        }
        if let Some(win) = web_sys::window() {
            let clipboard = win.navigator().clipboard();
            let promise = clipboard.write_text(&text);
            drop(wasm_bindgen_futures::JsFuture::from(promise));
        }
        copied.set(true);
    });

    view! {
        <section class="cal-settings-card">
            <h3 class="cal-settings-card-title">{move || translate("calendar.account.two_factor")}</h3>
            <div class="cal-settings-card-body">
                <Show when=move || !backup_codes.get().is_empty()>
                    <div class="cal-account-codes">
                        <p class="cal-settings-label">{move || translate("calendar.account.mfa_backup_codes")}</p>
                        <p class="cal-settings-hint">{move || translate("calendar.account.mfa_backup_codes_hint")}</p>
                        <div class="cal-account-codes-grid">
                            {move || {
                                backup_codes.get().into_iter().map(|c| {
                                    view! { <code>{c}</code> }
                                }).collect_view()
                            }}
                        </div>
                        <div class="cal-account-actions">
                            <button
                                type="button"
                                class="cal-nc-btn cal-nc-btn--ghost"
                                on:click=move |_| copy_codes.run(())
                            >
                                {move || if copied.get() {
                                    translate("calendar.account.mfa_copied")
                                } else {
                                    translate("calendar.account.mfa_copy")
                                }}
                            </button>
                            <button
                                type="button"
                                class="cal-nc-btn cal-nc-btn--ghost"
                                on:click=move |_| backup_codes.set(Vec::new())
                            >
                                {move || translate("calendar.compose.cancel")}
                            </button>
                        </div>
                    </div>
                </Show>

                <Show
                    when=enabled
                    fallback=move || view! {
                        <p class="cal-settings-hint">{move || translate("calendar.account.mfa_off_hint")}</p>
                        <Show when=move || setup.get().is_none()>
                            <div class="cal-account-actions">
                                <button
                                    type="button"
                                    class="cal-nc-btn cal-nc-btn--primary"
                                    disabled=move || busy.get()
                                    on:click=move |_| start_setup.run(())
                                >
                                    {move || if busy.get() {
                                        translate("calendar.account.working")
                                    } else {
                                        translate("calendar.account.mfa_setup")
                                    }}
                                </button>
                            </div>
                        </Show>
                        <Show when=move || setup.get().is_some()>
                            <div class="cal-settings-field">
                                <Show when=move || {
                                    setup.get().and_then(|x| x.qr_code.clone()).is_some()
                                }>
                                    {move || {
                                        let qr = setup
                                            .get()
                                            .and_then(|x| x.qr_code.clone())
                                            .unwrap_or_default();
                                        view! {
                                            <img
                                                class="cal-account-qr"
                                                src=format!("data:image/png;base64,{qr}")
                                                alt=translate("calendar.account.mfa_scan")
                                            />
                                        }
                                    }}
                                </Show>
                                <p class="cal-settings-hint">{move || translate("calendar.account.mfa_scan")}</p>
                                <div class="cal-settings-field">
                                    <span class="cal-settings-label">{move || translate("calendar.account.mfa_secret")}</span>
                                    <code class="cal-account-secret">
                                        {move || setup.get().map(|x| x.secret).unwrap_or_default()}
                                    </code>
                                </div>
                                <span class="cal-settings-label">{move || translate("calendar.account.mfa_code")}</span>
                                <input
                                    type="text"
                                    inputmode="numeric"
                                    autocomplete="one-time-code"
                                    class="cal-settings-input"
                                    placeholder=move || translate("calendar.account.mfa_code_hint")
                                    prop:value=move || code.get()
                                    on:input=move |ev| code.set(event_target_value(&ev))
                                />
                                <div class="cal-account-actions">
                                    <button
                                        type="button"
                                        class="cal-nc-btn cal-nc-btn--primary"
                                        disabled=move || busy.get()
                                        on:click=move |_| enable.run(())
                                    >
                                        {move || if busy.get() {
                                            translate("calendar.account.working")
                                        } else {
                                            translate("calendar.account.mfa_enable")
                                        }}
                                    </button>
                                    <button
                                        type="button"
                                        class="cal-nc-btn cal-nc-btn--ghost"
                                        on:click=move |_| setup.set(None)
                                    >
                                        {move || translate("calendar.compose.cancel")}
                                    </button>
                                </div>
                            </div>
                        </Show>
                    }
                >
                    <p class="cal-settings-hint">{move || translate("calendar.account.mfa_on_hint")}</p>
                    <div class="cal-settings-field">
                        <span class="cal-settings-label">{move || translate("calendar.account.mfa_on")}</span>
                        <span class="cal-settings-hint">
                            {move || {
                                let n = mfa.get().map(|m| m.backup_codes_remaining).unwrap_or(0);
                                format!("{}: {n}", translate("calendar.account.backup_remaining"))
                            }}
                        </span>
                    </div>

                    <Show when=move || regen_open.get()>
                        <div class="cal-settings-field">
                            <input
                                type="password"
                                class="cal-settings-input"
                                prop:value=move || stepup.get()
                                placeholder=move || translate("calendar.account.mfa_stepup_label")
                                on:input=move |ev| stepup.set(event_target_value(&ev))
                            />
                            <p class="cal-settings-hint">{move || translate("calendar.account.mfa_stepup_hint")}</p>
                            <div class="cal-account-actions">
                                <button
                                    type="button"
                                    class="cal-nc-btn cal-nc-btn--primary"
                                    disabled=move || busy.get()
                                    on:click=move |_| regenerate.run(())
                                >
                                    {move || if busy.get() {
                                        translate("calendar.account.working")
                                    } else {
                                        translate("calendar.account.mfa_confirm")
                                    }}
                                </button>
                                <button
                                    type="button"
                                    class="cal-nc-btn cal-nc-btn--ghost"
                                    on:click=move |_| {
                                        stepup.set(String::new());
                                        regen_open.set(false);
                                    }
                                >
                                    {move || translate("calendar.compose.cancel")}
                                </button>
                            </div>
                        </div>
                    </Show>
                    <Show when=move || !regen_open.get()>
                        <button
                            type="button"
                            class="cal-nc-btn cal-nc-btn--ghost"
                            on:click=move |_| {
                                stepup.set(String::new());
                                disable_open.set(false);
                                regen_open.set(true);
                            }
                        >
                            {move || translate("calendar.account.mfa_regenerate")}
                        </button>
                    </Show>

                    <Show when=move || disable_open.get()>
                        <div class="cal-settings-field">
                            <input
                                type="password"
                                class="cal-settings-input"
                                prop:value=move || stepup.get()
                                placeholder=move || translate("calendar.account.mfa_stepup_label")
                                on:input=move |ev| stepup.set(event_target_value(&ev))
                            />
                            <p class="cal-settings-hint">{move || translate("calendar.account.mfa_stepup_hint")}</p>
                            <div class="cal-account-actions">
                                <button
                                    type="button"
                                    class="cal-nc-btn cal-nc-btn--danger"
                                    disabled=move || busy.get()
                                    on:click=move |_| disable.run(())
                                >
                                    {move || if busy.get() {
                                        translate("calendar.account.working")
                                    } else {
                                        translate("calendar.account.mfa_confirm")
                                    }}
                                </button>
                                <button
                                    type="button"
                                    class="cal-nc-btn cal-nc-btn--ghost"
                                    on:click=move |_| {
                                        stepup.set(String::new());
                                        disable_open.set(false);
                                    }
                                >
                                    {move || translate("calendar.compose.cancel")}
                                </button>
                            </div>
                        </div>
                    </Show>
                    <Show when=move || !disable_open.get()>
                        <button
                            type="button"
                            class="cal-nc-btn cal-nc-btn--ghost cal-nc-btn--danger"
                            on:click=move |_| {
                                stepup.set(String::new());
                                regen_open.set(false);
                                disable_open.set(true);
                            }
                        >
                            {move || translate("calendar.account.mfa_disable")}
                        </button>
                    </Show>
                </Show>
            </div>
        </section>
    }
}

#[component]
fn SessionsSection(
    sessions: RwSignal<Vec<SessionResponse>>,
    api: ApiClient,
    toast: ToastBus,
    on_sign_out: Callback<()>,
) -> impl IntoView {
    let revoke_for = RwSignal::new(None::<String>);
    let password = RwSignal::new(String::new());
    let confirm_all = RwSignal::new(false);
    let busy = RwSignal::new(false);

    let reload = Callback::new({
        let api = api.clone();
        move |_: ()| {
            let api = api.clone();
            spawn_local(async move {
                if let Ok(s) = api.auth_sessions().await {
                    sessions.set(s);
                }
            });
        }
    });

    let revoke = Callback::new({
        let api = api.clone();
        move |_: ()| {
            let Some(id) = revoke_for.get_untracked() else {
                return;
            };
            let pw = password.get_untracked().trim().to_string();
            if pw.is_empty() {
                return;
            }
            let api = api.clone();
            busy.set(true);
            spawn_local(async move {
                match api.auth_logout_session(&id, &pw).await {
                    Ok(_) => {
                        busy.set(false);
                        password.set(String::new());
                        revoke_for.set(None);
                        toast.success(translate("calendar.account.session_revoked"));
                        reload.run(());
                    }
                    Err(e) => {
                        busy.set(false);
                        toast.error(format!(
                            "{}: {e}",
                            translate("calendar.account.session_error")
                        ));
                    }
                }
            });
        }
    });

    let logout_all = Callback::new({
        let api = api.clone();
        move |_: ()| {
            let pw = password.get_untracked().trim().to_string();
            if pw.is_empty() {
                return;
            }
            let api = api.clone();
            busy.set(true);
            spawn_local(async move {
                match api.auth_logout_all(&pw).await {
                    Ok(_) => {
                        busy.set(false);
                        password.set(String::new());
                        confirm_all.set(false);
                        toast.success(translate("calendar.account.sessions_all_done"));
                        on_sign_out.run(());
                    }
                    Err(e) => {
                        busy.set(false);
                        toast.error(format!(
                            "{}: {e}",
                            translate("calendar.account.session_error")
                        ));
                    }
                }
            });
        }
    });

    view! {
        <section class="cal-settings-card">
            <h3 class="cal-settings-card-title">{move || translate("calendar.account.sessions")}</h3>
            <div class="cal-settings-card-body">
                <p class="cal-settings-hint">{move || translate("calendar.account.sessions_hint")}</p>
                {move || {
                    sessions.get().into_iter().map(|s| {
                        let sid = s.id.clone();
                        let sid_show = sid.clone();
                        let sid_revoke = sid.clone();
                        let is_current = s.is_current;
                        let show_confirm =
                            move || revoke_for.get().as_deref() == Some(sid_show.as_str());
                        view! {
                            <div class="cal-account-session">
                                <div class="cal-account-session-meta">
                                    <span class="cal-settings-label">
                                        {s.device.clone().filter(|d| !d.is_empty()).unwrap_or_else(|| translate("calendar.account.session_unknown"))}
                                        {is_current.then(|| view! {
                                            <span class="cal-account-verified">
                                                {translate("calendar.account.session_current")}
                                            </span>
                                        })}
                                    </span>
                                    <span class="cal-settings-hint">
                                        {s.ip.clone().filter(|i| !i.is_empty()).unwrap_or_default()}
                                        {if !is_current { format!(" · {}", format_session_date(&s.created_at)) } else { String::new() }}
                                    </span>
                                </div>
                                <Show
                                    when=show_confirm
                                    fallback=move || {
                                        if is_current {
                                            ().into_any()
                                        } else {
                                            let sid2 = sid_revoke.clone();
                                            view! {
                                                <button
                                                    type="button"
                                                    class="cal-nc-btn cal-nc-btn--ghost cal-nc-btn--danger"
                                                    on:click=move |_| {
                                                        password.set(String::new());
                                                        revoke_for.set(Some(sid2.clone()));
                                                    }
                                                >
                                                    {move || translate("calendar.account.session_revoke")}
                                                </button>
                                            }.into_any()
                                        }
                                    }
                                >
                                    <div class="cal-account-session-confirm">
                                        <input
                                            type="password"
                                            class="cal-settings-input"
                                            autocomplete="current-password"
                                            placeholder=move || translate("calendar.account.stepup_password")
                                            prop:value=move || password.get()
                                            on:input=move |ev| password.set(event_target_value(&ev))
                                        />
                                        <div class="cal-account-actions">
                                            <button
                                                type="button"
                                                class="cal-nc-btn cal-nc-btn--primary"
                                                disabled=move || busy.get()
                                                on:click=move |_| revoke.run(())
                                            >
                                                {move || if busy.get() {
                                                    translate("calendar.account.working")
                                                } else {
                                                    translate("calendar.account.mfa_confirm")
                                                }}
                                            </button>
                                            <button
                                                type="button"
                                                class="cal-nc-btn cal-nc-btn--ghost"
                                                on:click=move |_| revoke_for.set(None)
                                            >
                                                {move || translate("calendar.compose.cancel")}
                                            </button>
                                        </div>
                                    </div>
                                </Show>
                            </div>
                        }
                    }).collect_view()
                }}
                <Show
                    when=move || confirm_all.get()
                    fallback=move || view! {
                        <button
                            type="button"
                            class="cal-nc-btn cal-nc-btn--ghost cal-nc-btn--danger"
                            on:click=move |_| {
                                password.set(String::new());
                                confirm_all.set(true);
                            }
                        >
                            {move || translate("calendar.account.sessions_logout_all")}
                        </button>
                    }
                >
                    <div class="cal-settings-field">
                        <p class="cal-settings-hint">{move || translate("calendar.account.sessions_logout_all_hint")}</p>
                        <input
                            type="password"
                            class="cal-settings-input"
                            autocomplete="current-password"
                            placeholder=move || translate("calendar.account.stepup_password")
                            prop:value=move || password.get()
                            on:input=move |ev| password.set(event_target_value(&ev))
                        />
                        <div class="cal-account-actions">
                            <button
                                type="button"
                                class="cal-nc-btn cal-nc-btn--danger"
                                disabled=move || busy.get()
                                on:click=move |_| logout_all.run(())
                            >
                                {move || if busy.get() {
                                    translate("calendar.account.working")
                                } else {
                                    translate("calendar.account.mfa_confirm")
                                }}
                            </button>
                            <button
                                type="button"
                                class="cal-nc-btn cal-nc-btn--ghost"
                                on:click=move |_| confirm_all.set(false)
                            >
                                {move || translate("calendar.compose.cancel")}
                            </button>
                        </div>
                    </div>
                </Show>
            </div>
        </section>
    }
}

#[component]
fn DangerSection(api: ApiClient, toast: ToastBus, on_sign_out: Callback<()>) -> impl IntoView {
    let busy = RwSignal::new(false);
    let deleting = RwSignal::new(false);
    let password = RwSignal::new(String::new());

    let export_data = Callback::new({
        let api = api.clone();
        move |_: ()| {
            let api = api.clone();
            busy.set(true);
            spawn_local(async move {
                match api.get_text("/me/export").await {
                    Ok(json) => {
                        busy.set(false);
                        download_text(&json, "nexxxupp-account-export.json");
                        toast.success(translate("calendar.account.export_done"));
                    }
                    Err(e) => {
                        busy.set(false);
                        toast.error(format!(
                            "{}: {e}",
                            translate("calendar.account.export_failed")
                        ));
                    }
                }
            });
        }
    });

    let delete = Callback::new({
        let api = api.clone();
        move |_: ()| {
            let pw = password.get_untracked().trim().to_string();
            if pw.is_empty() {
                return;
            }
            let api = api.clone();
            deleting.set(true);
            spawn_local(async move {
                match api.delete_account(&pw).await {
                    Ok(_) => {
                        deleting.set(false);
                        password.set(String::new());
                        toast.success(translate("calendar.account.delete_done"));
                        on_sign_out.run(());
                    }
                    Err(e) => {
                        deleting.set(false);
                        toast.error(format!(
                            "{}: {e}",
                            translate("calendar.account.delete_failed")
                        ));
                    }
                }
            });
        }
    });

    view! {
        <section class="cal-settings-card cal-settings-card--danger">
            <h3 class="cal-settings-card-title">{move || translate("calendar.account.danger")}</h3>
            <div class="cal-settings-card-body">
                <div class="cal-settings-field">
                    <span class="cal-settings-label">{move || translate("calendar.account.export")}</span>
                    <p class="cal-settings-hint">{move || translate("calendar.account.export_hint")}</p>
                    <div class="cal-account-actions">
                        <button
                            type="button"
                            class="cal-nc-btn cal-nc-btn--ghost"
                            disabled=move || busy.get()
                            on:click=move |_| export_data.run(())
                        >
                            {move || if busy.get() {
                                translate("calendar.account.working")
                            } else {
                                translate("calendar.account.export")
                            }}
                        </button>
                    </div>
                </div>
                <div class="cal-settings-field">
                    <span class="cal-settings-label">{move || translate("calendar.account.delete")}</span>
                    <p class="cal-settings-hint">{move || translate("calendar.account.delete_hint")}</p>
                    <Show
                        when=move || !password.get().is_empty()
                        fallback=move || view! {
                            <div class="cal-account-actions">
                                <button
                                    type="button"
                                    class="cal-nc-btn cal-nc-btn--danger"
                                    on:click=move |_| password.set(" ".to_string())
                                >
                                    {move || translate("calendar.account.delete")}
                                </button>
                            </div>
                        }
                    >
                        <input
                            type="password"
                            class="cal-settings-input"
                            autocomplete="current-password"
                            placeholder=move || translate("calendar.account.stepup_password")
                            prop:value=move || password.get()
                            on:input=move |ev| password.set(event_target_value(&ev))
                        />
                        <p class="cal-account-error">{move || translate("calendar.account.delete_confirm")}</p>
                        <div class="cal-account-actions">
                            <button
                                type="button"
                                class="cal-nc-btn cal-nc-btn--danger"
                                disabled=move || deleting.get()
                                on:click=move |_| delete.run(())
                            >
                                {move || if deleting.get() {
                                    translate("calendar.account.working")
                                } else {
                                    translate("calendar.account.mfa_confirm")
                                }}
                            </button>
                            <button
                                type="button"
                                class="cal-nc-btn cal-nc-btn--ghost"
                                on:click=move |_| password.set(String::new())
                            >
                                {move || translate("calendar.compose.cancel")}
                            </button>
                        </div>
                    </Show>
                </div>
            </div>
        </section>
    }
}

fn format_session_date(value: &str) -> String {
    super::time::parse_naive(value)
        .map(|d| d.format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_else(|| value.to_string())
}

fn download_text(text: &str, filename: &str) {
    let Some(win) = web_sys::window() else { return };
    let parts = js_sys::Array::new();
    parts.push(&JsValue::from_str(text));
    let options = web_sys::BlobPropertyBag::new();
    options.set_type("application/json");
    let Ok(blob) = web_sys::Blob::new_with_str_sequence_and_options(&parts, &options) else {
        return;
    };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
        return;
    };
    let Some(doc) = win.document() else { return };
    let Ok(el) = doc.create_element("a") else {
        return;
    };
    let Ok(a) = el.dyn_into::<web_sys::HtmlAnchorElement>() else {
        return;
    };
    a.set_href(&url);
    a.set_download(filename);
    a.click();
}
