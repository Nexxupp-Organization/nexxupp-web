//! Account settings sync — debounced `PATCH /me/settings` with clear status.

use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::settings::SettingsCtx;
use super::toast_layer::ToastBus;
use crate::api::ApiClient;
use crate::auth_session::AuthSession;
use crate::i18n::translate;
use crate::oauth;

const DEBOUNCE_MS: u32 = 450;

#[derive(Clone, Copy)]
pub struct SettingsSync {
    dirty: RwSignal<bool>,
    syncing: RwSignal<bool>,
    status: RwSignal<String>,
    /// Monotonic id so only the latest debounce / response wins.
    seq: RwSignal<u64>,
}

impl SettingsSync {
    pub fn new() -> Self {
        Self {
            dirty: RwSignal::new(false),
            syncing: RwSignal::new(false),
            status: RwSignal::new(String::new()),
            seq: RwSignal::new(0),
        }
    }

    pub fn status(&self) -> ReadSignal<String> {
        self.status.read_only()
    }

    pub fn syncing(&self) -> ReadSignal<bool> {
        self.syncing.read_only()
    }

    pub fn dirty(&self) -> ReadSignal<bool> {
        self.dirty.read_only()
    }

    /// Local-only prefs (density, animations, …).
    pub fn mark_local_saved(&self) {
        self.dirty.set(false);
        self.status.set(translate("calendar.settings.saved_local"));
    }

    /// Account field changed in the UI; wait for explicit Save (no network).
    #[allow(dead_code)]
    pub fn mark_pending_account_change(&self) {
        self.dirty.set(true);
        // Clear transient status so footer can show "unsaved".
        self.status.set(String::new());
    }

    /// Account prefs changed — schedule debounced server sync.
    pub fn schedule_account_sync(
        &self,
        ctx: SettingsCtx,
        is_demo: bool,
        session: AuthSession,
        toast: ToastBus,
        api: ApiClient,
    ) {
        self.dirty.set(true);
        let id = self.seq.get_untracked().wrapping_add(1);
        self.seq.set(id);

        if is_demo {
            self.dirty.set(false);
            self.status
                .set(translate("calendar.settings.saved_local_demo"));
            return;
        }

        if !session.logged_in.get_untracked() {
            self.dirty.set(false);
            self.status.set(translate("calendar.settings.saved_local"));
            return;
        }

        if oauth::load_tokens().is_none() {
            self.status.set(translate("calendar.settings.no_token"));
            toast.error(translate("calendar.settings.no_token"));
            return;
        }

        self.status.set(translate("calendar.settings.syncing"));
        let this = *self;
        spawn_local(async move {
            TimeoutFuture::new(DEBOUNCE_MS).await;
            // A newer schedule superseded this one.
            if this.seq.get_untracked() != id {
                return;
            }
            this.flush_now(ctx, session, toast, api).await;
        });
    }

    /// Immediate save (footer button). Cancels pending debounce by bumping seq first.
    pub fn save_now(
        &self,
        ctx: SettingsCtx,
        is_demo: bool,
        session: AuthSession,
        toast: ToastBus,
        api: ApiClient,
    ) {
        let id = self.seq.get_untracked().wrapping_add(1);
        self.seq.set(id);
        self.dirty.set(true);

        if is_demo {
            self.dirty.set(false);
            self.status
                .set(translate("calendar.settings.saved_local_demo"));
            toast.show(translate("calendar.settings.saved_local_demo"));
            return;
        }
        if !session.logged_in.get_untracked() || oauth::load_tokens().is_none() {
            self.dirty.set(false);
            let msg = translate("calendar.settings.no_token");
            self.status.set(msg.clone());
            toast.error(msg);
            return;
        }

        let this = *self;
        spawn_local(async move {
            this.flush_now(ctx, session, toast, api).await;
        });
    }

    async fn flush_now(
        &self,
        ctx: SettingsCtx,
        _session: AuthSession,
        toast: ToastBus,
        api: ApiClient,
    ) {
        self.syncing.set(true);
        self.status.set(translate("calendar.settings.syncing"));

        let patch = ctx.to_server_patch();
        let body = serde_json::to_string(&patch).unwrap_or_default();
        leptos::logging::log!("[settings] PATCH /me/settings body={body}");

        match api.update_me_settings(&patch).await {
            Ok(server) => {
                leptos::logging::log!(
                    "[settings] PATCH ok locale={} theme={} tz={}",
                    server.locale,
                    server.theme,
                    server.timezone
                );
                ctx.apply_server_settings(&server);
                self.dirty.set(false);
                self.syncing.set(false);
                self.status.set(translate("calendar.settings.saved"));
                toast.success(translate("calendar.settings.saved"));
            }
            Err(e) => {
                leptos::logging::error!("[settings] PATCH failed: {e}");
                self.syncing.set(false);
                // Keep dirty so user can retry Save.
                let msg = format!("{}: {e}", translate("calendar.settings.sync_failed"));
                self.status.set(msg.clone());
                toast.error(msg);
            }
        }
    }
}
