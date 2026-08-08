use std::sync::{Arc, OnceLock};

use futures::lock::Mutex;
use gloo_net::http::Request;
use serde::Serialize;
use serde::de::DeserializeOwned;
use web_sys::RequestCredentials;

use super::common::default_api_locale;
use super::config::api_base_url;
use super::error::ApiError;

#[derive(Serialize)]
struct EmptyBody {}

#[derive(Clone, Debug)]
pub struct ApiClient {
    base_url: String,
    device_id: Option<String>,
    bearer_token: Option<String>,
}

impl Default for ApiClient {
    fn default() -> Self {
        Self::new()
    }
}

impl ApiClient {
    pub fn new() -> Self {
        Self {
            base_url: api_base_url(),
            device_id: None,
            // Never freeze a token at construction — always read the latest from
            // storage in `apply_auth_header` so refresh + late login work.
            bearer_token: None,
        }
    }

    pub fn with_base_url(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            device_id: None,
            bearer_token: None,
        }
    }

    pub fn with_bearer_token(&self, bearer_token: impl Into<String>) -> Self {
        Self {
            base_url: self.base_url.clone(),
            device_id: self.device_id.clone(),
            bearer_token: Some(bearer_token.into()),
        }
    }

    /// Attach a stable `X-Device-Id` header on every request (backend session / risk tracking).
    pub fn with_device_id(&self, device_id: impl Into<String>) -> Self {
        Self {
            base_url: self.base_url.clone(),
            device_id: Some(device_id.into()),
            bearer_token: self.bearer_token.clone(),
        }
    }

    pub fn device_id(&self) -> Option<&str> {
        self.device_id.as_deref()
    }

    fn apply_device_header(
        &self,
        builder: gloo_net::http::RequestBuilder,
    ) -> gloo_net::http::RequestBuilder {
        if let Some(device_id) = self.device_id.as_deref() {
            builder.header("X-Device-Id", device_id)
        } else {
            builder
        }
    }

    fn apply_locale_header(
        &self,
        builder: gloo_net::http::RequestBuilder,
    ) -> gloo_net::http::RequestBuilder {
        let locale = default_api_locale();
        builder.header("Accept-Language", locale.as_str())
    }

    fn apply_standard_headers(
        &self,
        builder: gloo_net::http::RequestBuilder,
    ) -> gloo_net::http::RequestBuilder {
        self.apply_locale_header(self.apply_device_header(builder))
    }

    fn apply_auth_header(
        &self,
        builder: gloo_net::http::RequestBuilder,
    ) -> gloo_net::http::RequestBuilder {
        // Prefer storage so a post-refresh token wins over a stale `bearer_token`
        // baked into the client (critical for with_auth_retry retries).
        let token = crate::oauth_client::load_tokens()
            .map(|t| t.access_token)
            .or_else(|| self.bearer_token.clone());
        if let Some(token) = token.as_deref() {
            builder.header("Authorization", &format!("Bearer {token}"))
        } else {
            builder
        }
    }

    fn use_cookie_auth(&self) -> bool {
        self.bearer_token.is_none() && crate::oauth_client::load_tokens().is_none()
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    pub fn url(&self, path: &str) -> String {
        let path = path.trim_start_matches('/');
        format!("{}/{}", self.base_url.trim_end_matches('/'), path)
    }

    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, ApiError> {
        self.get_query(path, &[]).await
    }

    /// GET without automatic token refresh (for session probes).
    pub async fn get_no_retry<T: DeserializeOwned>(&self, path: &str) -> Result<T, ApiError> {
        self.get_no_retry_query(path, &[]).await
    }

    /// GET with query string, no auth refresh (public auth flows).
    pub async fn get_no_retry_query<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
    ) -> Result<T, ApiError> {
        let mut url = self.url(path);
        if !query.is_empty() {
            let qs: String = query
                .iter()
                .map(|(k, v)| format!("{}={}", urlencoding_encode(k), urlencoding_encode(v)))
                .collect::<Vec<_>>()
                .join("&");
            url = format!("{url}?{qs}");
        }
        let (status, body) = self.send_get(&url).await?;
        self.decode(status, &body).await
    }

    /// GET returning raw response text (e.g. ICS export).
    pub async fn get_text(&self, path: &str) -> Result<String, ApiError> {
        let url = self.url(path);
        let (status, body) = self.with_auth_retry(path, || self.send_get(&url)).await?;
        if !(200..300).contains(&status) {
            return Err(ApiError::from_response(status, &body));
        }
        Ok(body)
    }

    /// GET text without automatic token refresh (public endpoints).
    pub async fn get_no_retry_text(&self, path: &str) -> Result<String, ApiError> {
        let url = self.url(path);
        let (status, body) = self.send_get(&url).await?;
        if !(200..300).contains(&status) {
            return Err(ApiError::from_response(status, &body));
        }
        Ok(body)
    }

    pub async fn get_query<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
    ) -> Result<T, ApiError> {
        let mut url = self.url(path);
        if !query.is_empty() {
            let qs: String = query
                .iter()
                .map(|(k, v)| format!("{}={}", urlencoding_encode(k), urlencoding_encode(v)))
                .collect::<Vec<_>>()
                .join("&");
            url = format!("{url}?{qs}");
        }

        let (status, body) = self.with_auth_retry(path, || self.send_get(&url)).await?;

        self.decode(status, &body).await
    }

    pub async fn post<B: Serialize, T: DeserializeOwned>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, ApiError> {
        let url = self.url(path);
        let (status, response_body) = self
            .with_auth_retry(path, || self.send_post(&url, body))
            .await?;

        self.decode(status, &response_body).await
    }

    /// POST without automatic token refresh.
    pub async fn post_no_retry<B: Serialize, T: DeserializeOwned>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, ApiError> {
        let url = self.url(path);
        let (status, response_body) = self.send_post(&url, body).await?;
        self.decode(status, &response_body).await
    }

    pub async fn put<B: Serialize, T: DeserializeOwned>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, ApiError> {
        let url = self.url(path);
        let (status, response_body) = self
            .with_auth_retry(path, || self.send_put(&url, body))
            .await?;

        self.decode(status, &response_body).await
    }

    pub async fn patch<B: Serialize, T: DeserializeOwned>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, ApiError> {
        let url = self.url(path);
        let (status, response_body) = self
            .with_auth_retry(path, || self.send_patch(&url, body))
            .await?;

        self.decode(status, &response_body).await
    }

    /// Multipart upload (e.g. `POST /me/avatar` with field `file`).
    pub async fn post_multipart<T: DeserializeOwned>(
        &self,
        path: &str,
        form: web_sys::FormData,
    ) -> Result<T, ApiError> {
        let url = self.url(path);
        let (status, response_body) = self.send_post_multipart(&url, form).await?;
        self.decode(status, &response_body).await
    }

    /// Multipart upload with auth refresh retry (rebuilds form each attempt).
    pub async fn post_multipart_file<T: DeserializeOwned>(
        &self,
        path: &str,
        field_name: &'static str,
        file: web_sys::File,
    ) -> Result<T, ApiError> {
        let url = self.url(path);
        let client = self.clone();
        let (status, response_body) = self
            .with_auth_retry(path, move || {
                let client = client.clone();
                let url = url.clone();
                let file = file.clone();
                async move {
                    let form = web_sys::FormData::new()
                        .map_err(|e| ApiError::Network(format!("FormData init failed: {e:?}")))?;
                    form.append_with_blob(field_name, &file)
                        .map_err(|e| ApiError::Network(format!("FormData append failed: {e:?}")))?;
                    client.send_post_multipart(&url, form).await
                }
            })
            .await?;
        self.decode(status, &response_body).await
    }

    pub async fn delete<T: DeserializeOwned>(&self, path: &str) -> Result<T, ApiError> {
        let url = self.url(path);
        let (status, body) = self
            .with_auth_retry(path, || self.send_delete(&url))
            .await?;

        self.decode(status, &body).await
    }

    pub async fn delete_with_body<B: Serialize, T: DeserializeOwned>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, ApiError> {
        let url = self.url(path);
        let (status, response_body) = self
            .with_auth_retry(path, || self.send_delete_with_body(&url, body))
            .await?;

        self.decode(status, &response_body).await
    }

    /// Silently refresh the session (used by the background timer).
    pub async fn refresh_session(&self) -> Result<(), ApiError> {
        refresh_session_inner(self).await
    }

    async fn send_get(&self, url: &str) -> Result<(u16, String), ApiError> {
        let mut builder = self.apply_auth_header(self.apply_standard_headers(Request::get(url)));
        if self.use_cookie_auth() {
            builder = builder.credentials(RequestCredentials::Include);
        }
        let response = builder
            .send()
            .await
            .map_err(|e| ApiError::Network(e.to_string()))?;

        Ok((response.status(), response.text().await.unwrap_or_default()))
    }

    async fn send_post<B: Serialize>(
        &self,
        url: &str,
        body: &B,
    ) -> Result<(u16, String), ApiError> {
        let mut builder = self
            .apply_auth_header(self.apply_standard_headers(Request::post(url)))
            .header("Content-Type", "application/json");
        if self.use_cookie_auth() {
            builder = builder.credentials(RequestCredentials::Include);
        }
        let response = builder
            .json(body)
            .map_err(|e| ApiError::Network(e.to_string()))?
            .send()
            .await
            .map_err(|e| ApiError::Network(e.to_string()))?;

        Ok((response.status(), response.text().await.unwrap_or_default()))
    }

    async fn send_patch<B: Serialize>(
        &self,
        url: &str,
        body: &B,
    ) -> Result<(u16, String), ApiError> {
        let mut builder = self
            .apply_auth_header(self.apply_standard_headers(Request::patch(url)))
            .header("Content-Type", "application/json");
        if self.use_cookie_auth() {
            builder = builder.credentials(RequestCredentials::Include);
        }
        let response = builder
            .json(body)
            .map_err(|e| ApiError::Network(e.to_string()))?
            .send()
            .await
            .map_err(|e| ApiError::Network(e.to_string()))?;

        Ok((response.status(), response.text().await.unwrap_or_default()))
    }

    async fn send_post_multipart(
        &self,
        url: &str,
        form: web_sys::FormData,
    ) -> Result<(u16, String), ApiError> {
        let mut builder = self.apply_auth_header(self.apply_standard_headers(Request::post(url)));
        if self.use_cookie_auth() {
            builder = builder.credentials(RequestCredentials::Include);
        }
        let response = builder
            .body(form)
            .map_err(|e| ApiError::Network(e.to_string()))?
            .send()
            .await
            .map_err(|e| ApiError::Network(e.to_string()))?;

        Ok((response.status(), response.text().await.unwrap_or_default()))
    }

    async fn send_put<B: Serialize>(&self, url: &str, body: &B) -> Result<(u16, String), ApiError> {
        let mut builder = self
            .apply_auth_header(self.apply_standard_headers(Request::put(url)))
            .header("Content-Type", "application/json");
        if self.use_cookie_auth() {
            builder = builder.credentials(RequestCredentials::Include);
        }
        let response = builder
            .json(body)
            .map_err(|e| ApiError::Network(e.to_string()))?
            .send()
            .await
            .map_err(|e| ApiError::Network(e.to_string()))?;

        Ok((response.status(), response.text().await.unwrap_or_default()))
    }

    async fn send_delete(&self, url: &str) -> Result<(u16, String), ApiError> {
        let mut builder = self.apply_auth_header(self.apply_standard_headers(Request::delete(url)));
        if self.use_cookie_auth() {
            builder = builder.credentials(RequestCredentials::Include);
        }
        let response = builder
            .send()
            .await
            .map_err(|e| ApiError::Network(e.to_string()))?;

        Ok((response.status(), response.text().await.unwrap_or_default()))
    }

    async fn send_delete_with_body<B: Serialize>(
        &self,
        url: &str,
        body: &B,
    ) -> Result<(u16, String), ApiError> {
        let mut builder = self
            .apply_auth_header(self.apply_standard_headers(Request::delete(url)))
            .header("Content-Type", "application/json");
        if self.use_cookie_auth() {
            builder = builder.credentials(RequestCredentials::Include);
        }
        let response = builder
            .json(body)
            .map_err(|e| ApiError::Network(e.to_string()))?
            .send()
            .await
            .map_err(|e| ApiError::Network(e.to_string()))?;

        Ok((response.status(), response.text().await.unwrap_or_default()))
    }

    /// On 401, refresh access token once and retry (refresh token lasts ~30 days).
    async fn with_auth_retry<F, Fut>(&self, path: &str, send: F) -> Result<(u16, String), ApiError>
    where
        F: Fn() -> Fut,
        Fut: std::future::Future<Output = Result<(u16, String), ApiError>>,
    {
        let (status, body) = send().await?;

        if status == 401 && should_refresh_on_401(path) && refresh_session_inner(self).await.is_ok()
        {
            return send().await;
        }

        Ok((status, body))
    }

    async fn decode<T: DeserializeOwned>(&self, status: u16, body: &str) -> Result<T, ApiError> {
        if !(200..300).contains(&status) {
            return Err(ApiError::from_response(status, body));
        }

        if body.is_empty() {
            return Err(ApiError::Parse("Empty response body".to_string()));
        }

        serde_json::from_str(body).map_err(|e| ApiError::Parse(e.to_string()))
    }
}

fn refresh_lock() -> Arc<Mutex<()>> {
    static LOCK: OnceLock<Arc<Mutex<()>>> = OnceLock::new();
    LOCK.get_or_init(|| Arc::new(Mutex::new(()))).clone()
}

async fn refresh_session_inner(client: &ApiClient) -> Result<(), ApiError> {
    let lock = refresh_lock();
    let _guard = lock.lock().await;

    if crate::oauth_client::load_tokens().is_some() {
        crate::oauth_client::refresh_tokens(client).await?;
        return Ok(());
    }

    let url = client.url("/auth/refresh");
    let response = client
        .apply_standard_headers(Request::post(&url))
        .header("Content-Type", "application/json")
        .credentials(RequestCredentials::Include)
        .json(&EmptyBody {})
        .map_err(|e| ApiError::Network(e.to_string()))?
        .send()
        .await
        .map_err(|e| ApiError::Network(e.to_string()))?;

    let status = response.status();
    let body = response.text().await.unwrap_or_default();

    if (200..300).contains(&status) {
        Ok(())
    } else {
        let _ = clear_session_inner(client).await;
        Err(ApiError::from_response(status, &body))
    }
}

async fn clear_session_inner(client: &ApiClient) -> Result<(), ApiError> {
    crate::oauth_client::clear_tokens();

    let url = client.url("/auth/clear-session");
    let response = client
        .apply_standard_headers(Request::post(&url))
        .header("Content-Type", "application/json")
        .credentials(RequestCredentials::Include)
        .json(&EmptyBody {})
        .map_err(|e| ApiError::Network(e.to_string()))?
        .send()
        .await
        .map_err(|e| ApiError::Network(e.to_string()))?;

    if (200..300).contains(&response.status()) {
        Ok(())
    } else {
        Err(ApiError::from_response(
            response.status(),
            &response.text().await.unwrap_or_default(),
        ))
    }
}

/// Paths where 401 means invalid credentials, not an expired access token.
fn should_refresh_on_401(path: &str) -> bool {
    let path = path.trim_start_matches('/');
    let path = path.split('?').next().unwrap_or(path);

    !matches!(
        path,
        "auth/login"
            | "auth/register"
            | "auth/refresh"
            | "auth/logout"
            | "auth/mfa/verify"
            | "auth/forgot-password"
            | "auth/reset-password"
            | "auth/verify"
            | "auth/captcha-config"
            | "auth/clear-session"
            | "oauth/token"
    )
}

fn urlencoding_encode(value: &str) -> String {
    js_sys::encode_uri_component(value).into()
}

/// Encode a single URL path segment (slug, tag, etc.).
pub fn encode_path_segment(segment: &str) -> String {
    urlencoding_encode(segment)
}
