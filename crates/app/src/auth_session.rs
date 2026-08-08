use leptos::prelude::*;
use leptos::task::spawn_local;

use nexxupp_api::oauth_client;
use nexxupp_api::{ApiClient, ApiError, UserResponse};

#[derive(Clone, Copy)]
pub struct AuthSession {
    pub logged_in: RwSignal<bool>,
    pub checking: RwSignal<bool>,
    pub user: RwSignal<Option<UserResponse>>,
}

impl AuthSession {
    pub fn provide(api: &ApiClient) -> Self {
        let logged_in = RwSignal::new(oauth_client::load_tokens().is_some());
        let checking = RwSignal::new(true);
        let user = RwSignal::new(None);
        let session = Self {
            logged_in,
            checking,
            user,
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

    pub fn mark_logged_in_with_token(&self, _access_token: String) {
        self.mark_logged_in();
    }

    pub fn mark_logged_out(&self) {
        oauth_client::clear_tokens();
        oauth_client::forget_active_account();
        self.logged_in.set(false);
        self.checking.set(false);
        self.user.set(None);
    }

    pub async fn sync_from_api(&self, api: &ApiClient) {
        self.checking.set(true);

        if oauth_client::load_tokens().is_some() {
            self.sync_bearer(api).await;
        } else {
            self.sync_cookie(api).await;
        }

        self.checking.set(false);
    }

    async fn sync_bearer(&self, api: &ApiClient) {
        let mut result = api
            .with_bearer_token(bearer_token())
            .get_no_retry::<UserResponse>("/me")
            .await;

        if matches!(&result, Err(ApiError::Api { status: 401, .. }))
            && api.refresh_session().await.is_ok()
        {
            result = api
                .with_bearer_token(bearer_token())
                .get_no_retry::<UserResponse>("/me")
                .await;
        }

        match result {
            Ok(user) => {
                oauth_client::link_active_tokens_to_account(&user.email);
                self.logged_in.set(true);
                self.user.set(Some(user));
            }
            Err(ApiError::Api { status: 401, .. }) => self.mark_logged_out(),
            Err(_) => {
                if !self.logged_in.get_untracked() {
                    self.logged_in.set(false);
                }
            }
        }
    }

    async fn sync_cookie(&self, api: &ApiClient) {
        let mut result = api.get_no_retry::<UserResponse>("/me").await;

        if self.logged_in.get_untracked()
            && matches!(&result, Err(ApiError::Api { status: 401, .. }))
        {
            return;
        }

        if matches!(&result, Err(ApiError::Api { status: 401, .. }))
            && api.refresh_session().await.is_ok()
        {
            result = api.get_no_retry::<UserResponse>("/me").await;
        }

        match result {
            Ok(user) => {
                self.logged_in.set(true);
                self.user.set(Some(user));
            }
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
    }
}

fn bearer_token() -> String {
    oauth_client::load_tokens()
        .map(|t| t.access_token)
        .unwrap_or_default()
}
