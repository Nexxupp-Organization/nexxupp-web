//! OAuth PKCE client (product apps) + calendar BFF session.
//!
//! The long-lived refresh token never reaches the browser. Login exchanges the
//! authorization code server-side; the backend stores the refresh token and sets
//! an HttpOnly cookie (`nxc_sess`). The client only ever holds a short-lived
//! access token **in memory** and re-mints it from the cookie as needed.

use std::sync::{Mutex, OnceLock};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{ApiClient, ApiError};

const CLIENT_ID: &str = "calendar-web";
const PKCE_KEY: &str = "nexxupp_oauth_pkce";
const STATE_KEY: &str = "nexxupp_oauth_state";
const RECENT_ACCOUNTS_KEY: &str = "nexxupp_recent_accounts";
const MAX_RECENT_ACCOUNTS: usize = 5;
const REDIRECT_PATH: &str = "/auth/callback";

// ---------------------------------------------------------------------------
// In-memory access token (never persisted; the refresh token lives server-side
// in an HttpOnly cookie, so XSS cannot exfiltrate a long-lived credential).
// ---------------------------------------------------------------------------

static ACCESS_TOKEN: OnceLock<Mutex<Option<String>>> = OnceLock::new();

fn access_token_slot() -> &'static Mutex<Option<String>> {
    ACCESS_TOKEN.get_or_init(|| Mutex::new(None))
}

fn set_active_access_token(token: Option<String>) {
    *access_token_slot().lock().unwrap() = token;
}

/// The current in-memory access token, if any.
pub fn load_tokens() -> Option<String> {
    access_token_slot().lock().unwrap().clone()
}

pub fn clear_tokens() {
    set_active_access_token(None);
}

/// Re-mint a fresh short-lived access token from the server-side session
/// (the `nxc_sess` cookie is sent automatically). 401 means the session is gone.
pub async fn refresh_tokens(api: &ApiClient) -> Result<(), ApiError> {
    let response: CalendarTokenResponse = api
        .post_no_retry("/oauth/calendar/token", &serde_json::json!({}))
        .await?;
    set_active_access_token(Some(response.access_token));
    Ok(())
}

#[derive(Debug, Clone, Deserialize)]
pub struct CalendarTokenResponse {
    pub access_token: String,
    pub token_type: String,
    pub expires_in: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CalendarSessionResponse {
    pub access_token: String,
    pub token_type: String,
    pub expires_in: i64,
    pub user: CalendarSessionUser,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CalendarSessionUser {
    pub id: String,
    pub email: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,
    pub is_verified: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CalendarAccount {
    pub email: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CalendarAccountsResponse {
    pub active_email: String,
    pub accounts: Vec<CalendarAccount>,
}

/// Exchange the OAuth authorization code server-side. The backend stores the
/// refresh token, sets the HttpOnly session cookie, and returns a short-lived
/// access token + the signed-in user. On success the access token is kept in
/// memory for subsequent API calls.
pub async fn establish_session(
    api: &ApiClient,
    code: &str,
    state: &str,
) -> Result<CalendarSessionResponse, ApiError> {
    let expected_state = get_local(STATE_KEY).unwrap_or_default();
    if expected_state.is_empty() || expected_state != state {
        return Err(ApiError::Network("Invalid OAuth state".to_string()));
    }

    let verifier = get_local(PKCE_KEY).unwrap_or_default();
    if verifier.is_empty() {
        return Err(ApiError::Network("Missing PKCE verifier".to_string()));
    }

    let body = serde_json::json!({
        "code": code,
        "code_verifier": verifier,
        "redirect_uri": redirect_uri(),
    });

    let response: CalendarSessionResponse =
        api.post_no_retry("/oauth/calendar/session", &body).await?;
    let _ = clear_local(PKCE_KEY);
    let _ = clear_local(STATE_KEY);

    set_active_access_token(Some(response.access_token.clone()));
    Ok(response)
}

/// All accounts that currently have a valid calendar session.
pub async fn fetch_accounts(api: &ApiClient) -> Result<Vec<CalendarAccount>, ApiError> {
    let response: CalendarAccountsResponse = api.get_no_retry("/oauth/calendar/accounts").await?;
    Ok(response.accounts)
}

/// Email of the currently-active session account.
pub async fn fetch_active_account(api: &ApiClient) -> Result<String, ApiError> {
    let response: CalendarAccountsResponse = api.get_no_retry("/oauth/calendar/accounts").await?;
    Ok(response.active_email)
}

/// Switch the active account (repoints the server-side session cookie).
pub async fn switch_account(api: &ApiClient, email: &str) -> Result<(), ApiError> {
    let _: serde_json::Value = api
        .post_no_retry(
            "/oauth/calendar/switch",
            &serde_json::json!({ "email": email }),
        )
        .await?;
    Ok(())
}

/// Revoke the current account's server-side session (sign-out of this account).
pub async fn logout_session(api: &ApiClient) -> Result<(), ApiError> {
    let _: serde_json::Value = api
        .post_no_retry("/oauth/calendar/logout", &serde_json::json!({}))
        .await?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Login redirects (PKCE + state persisted briefly in localStorage; they are
// single-use handshake values, not long-lived credentials).
// ---------------------------------------------------------------------------

pub fn redirect_uri() -> String {
    web_sys::window()
        .and_then(|w| w.location().origin().ok())
        .map(|origin| format!("{origin}{REDIRECT_PATH}"))
        .unwrap_or_else(|| format!("http://localhost:3001{REDIRECT_PATH}"))
}

pub fn main_app_url() -> String {
    web_sys::window()
        .and_then(|w| js_sys::Reflect::get(&w, &"NEXXUPP_MAIN_URL".into()).ok())
        .and_then(|v| v.as_string())
        .unwrap_or_else(|| "http://localhost:4000".to_string())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginPrompt {
    /// Use the active Nexxupp session on the main site if one exists.
    Default,
    /// Force a fresh sign-in so the user can pick a different parent account.
    ChooseAccount,
}

#[derive(Debug, Clone)]
pub struct LoginOptions {
    pub prompt: LoginPrompt,
    pub login_hint: Option<String>,
}

impl Default for LoginOptions {
    fn default() -> Self {
        Self {
            prompt: LoginPrompt::Default,
            login_hint: None,
        }
    }
}

/// Emails/names/avatars of accounts the user has signed in with before
/// (cosmetic hints for the sign-in gate — no tokens stored).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentAccount {
    pub email: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,
}

pub fn load_recent_accounts() -> Vec<RecentAccount> {
    let raw = get_local(RECENT_ACCOUNTS_KEY).unwrap_or_default();
    if raw.is_empty() {
        return Vec::new();
    }
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn remember_account(email: &str, name: Option<&str>, avatar_url: Option<&str>) {
    let email = email.trim();
    if email.is_empty() || !email.contains('@') {
        return;
    }

    let mut accounts: Vec<RecentAccount> = load_recent_accounts()
        .into_iter()
        .filter(|a| a.email != email)
        .collect();

    accounts.insert(
        0,
        RecentAccount {
            email: email.to_string(),
            name: name.map(str::to_string),
            avatar_url: avatar_url.map(str::to_string),
        },
    );
    accounts.truncate(MAX_RECENT_ACCOUNTS);

    if let Ok(json) = serde_json::to_string(&accounts) {
        let _ = set_local(RECENT_ACCOUNTS_KEY, &json);
    }
}

pub fn start_login() -> Result<(), String> {
    start_login_with_options(LoginOptions::default())
}

pub fn start_login_with_prompt(prompt: LoginPrompt) -> Result<(), String> {
    let options = LoginOptions {
        prompt,
        login_hint: None,
    };
    if prompt == LoginPrompt::ChooseAccount {
        let return_to = prepare_authorize_path(&options)?;
        return redirect_to_main_auth(&return_to, None);
    }
    start_login_with_options(options)
}

pub fn start_login_for_account(email: &str) -> Result<(), String> {
    let email = email.trim().to_string();
    let return_to = prepare_authorize_path(&LoginOptions {
        prompt: LoginPrompt::Default,
        login_hint: Some(email.clone()),
    })?;
    redirect_to_main_auth(&return_to, Some(&email))
}

/// Sign in on the main site first, then continue OAuth (avoids logout loop on /oauth/authorize).
fn redirect_to_main_auth(return_to: &str, login_hint: Option<&str>) -> Result<(), String> {
    let mut url = format!(
        "{}/auth?return_to={}",
        main_app_url().trim_end_matches('/'),
        urlencoding(return_to),
    );
    if let Some(hint) = login_hint.filter(|h| !h.is_empty()) {
        url.push_str("&login_hint=");
        url.push_str(&urlencoding(hint));
    }
    web_sys::window()
        .and_then(|w| w.location().set_href(&url).ok())
        .ok_or_else(|| "Could not redirect to Nexxupp login".to_string())
}

pub fn start_login_with_options(options: LoginOptions) -> Result<(), String> {
    let path = prepare_authorize_path(&options)?;
    let url = format!("{}{}", main_app_url().trim_end_matches('/'), path);
    web_sys::window()
        .and_then(|w| w.location().set_href(&url).ok())
        .ok_or_else(|| "Could not redirect to Nexxupp login".to_string())
}

/// Build `/oauth/authorize?...` and persist PKCE + state in calendar-web localStorage.
fn prepare_authorize_path(options: &LoginOptions) -> Result<String, String> {
    let verifier = random_verifier();
    let challenge = pkce_challenge(&verifier);
    let state = random_verifier();

    set_local(PKCE_KEY, &verifier).map_err(|e| e.to_string())?;
    set_local(STATE_KEY, &state).map_err(|e| e.to_string())?;

    let redirect = redirect_uri();
    let mut path = format!(
        "/oauth/authorize?response_type=code&client_id={}&redirect_uri={}&scope={}&state={}&code_challenge={}&code_challenge_method=S256",
        urlencoding(CLIENT_ID),
        urlencoding(&redirect),
        urlencoding("openid profile email calendar"),
        urlencoding(&state),
        urlencoding(&challenge),
    );
    if options.prompt == LoginPrompt::ChooseAccount {
        path.push_str("&prompt=login");
    }
    if let Some(hint) = options.login_hint.as_deref().filter(|h| !h.is_empty()) {
        path.push_str("&login_hint=");
        path.push_str(&urlencoding(hint));
    }
    Ok(path)
}

fn random_verifier() -> String {
    let mut bytes = [0u8; 32];
    getrandom::getrandom(&mut bytes).expect("random bytes");
    URL_SAFE_NO_PAD.encode(bytes)
}

fn pkce_challenge(verifier: &str) -> String {
    let digest = Sha256::digest(verifier.as_bytes());
    URL_SAFE_NO_PAD.encode(digest)
}

fn urlencoding(value: &str) -> String {
    js_sys::encode_uri_component(value).into()
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

fn set_local(key: &str, value: &str) -> Result<(), ApiError> {
    storage()
        .and_then(|s| s.set_item(key, value).ok())
        .ok_or_else(|| ApiError::Network("localStorage unavailable".to_string()))
}

fn get_local(key: &str) -> Option<String> {
    storage()?.get_item(key).ok().flatten()
}

fn clear_local(key: &str) -> Result<(), ApiError> {
    storage()
        .and_then(|s| s.remove_item(key).ok())
        .ok_or_else(|| ApiError::Network("localStorage unavailable".to_string()))
}
