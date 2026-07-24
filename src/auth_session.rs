use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::api::{ApiClient, ApiError, UserResponse};

#[derive(Clone, Copy)]
pub struct AuthSession {
    pub logged_in: RwSignal<bool>,
    pub checking: RwSignal<bool>,
}

impl AuthSession {
    pub fn provide(api: &ApiClient) -> Self {
        let logged_in = RwSignal::new(false);
        let checking = RwSignal::new(true);
        let session = Self {
            logged_in,
            checking,
        };
        provide_context(session);

        let api = api.clone();
        spawn_local(async move {
            session.sync_from_api(&api).await;
        });

        session
    }

    pub fn use_ctx() -> Self {
        expect_context::<Self>()
    }

    pub fn mark_logged_in(&self) {
        self.logged_in.set(true);
        self.checking.set(false);
    }

    pub fn mark_logged_out(&self) {
        self.logged_in.set(false);
        self.checking.set(false);
    }

    pub async fn sync_from_api(&self, api: &ApiClient) {
        self.checking.set(true);
        let mut result = api.get_no_retry::<UserResponse>("/me").await;

        // Login can finish while the startup /me probe is still in flight.
        // Never clear cookies over a session we just established.
        if self.logged_in.get_untracked()
            && matches!(&result, Err(ApiError::Api { status: 401, .. }))
        {
            self.checking.set(false);
            return;
        }

        // Access token may have expired while the refresh token is still valid.
        if matches!(&result, Err(ApiError::Api { status: 401, .. }))
            && api.refresh_session().await.is_ok()
        {
            result = api.get_no_retry::<UserResponse>("/me").await;
        }

        match result {
            Ok(_) => self.logged_in.set(true),
            Err(ApiError::Api { status: 401, .. }) => {
                let _ = api.auth_clear_session().await;
                self.mark_logged_out();
            }
            Err(_) => {
                if !self.logged_in.get_untracked() {
                    self.logged_in.set(false);
                }
            }
        }
        self.checking.set(false);
    }
}
