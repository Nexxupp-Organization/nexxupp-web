use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{ApiClient, ApiError};

const CLIENT_ID: &str = "calendar-web";
const ACCESS_KEY: &str = "nexxupp_oauth_access";
const REFRESH_KEY: &str = "nexxupp_oauth_refresh";
const EXPIRES_KEY: &str = "nexxupp_oauth_expires";
const PKCE_KEY: &str = "nexxupp_oauth_pkce";
const STATE_KEY: &str = "nexxupp_oauth_state";
const RECENT_ACCOUNTS_KEY: &str = "nexxupp_recent_accounts";
const STORED_ACCOUNTS_KEY: &str = "nexxupp_oauth_stored_accounts";
const ACTIVE_ACCOUNT_KEY: &str = "nexxupp_oauth_active_email";
const MAX_RECENT_ACCOUNTS: usize = 5;
const REDIRECT_PATH: &str = "/auth/callback";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentAccount {
    pub email: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OAuthTokenResponse {
    pub access_token: String,
    pub token_type: String,
    pub expires_in: i64,
    pub refresh_token: String,
    pub scope: String,
    pub id_token: String,
}

#[derive(Debug, Clone)]
pub struct OAuthTokens {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at_ms: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredAccountTokens {
    email: String,
    access_token: String,
    refresh_token: String,
    expires_at_ms: f64,
}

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

/// Persist the currently-active tokens under `email` so the account can be
/// switched back to in one click. Also records the account as active.
pub fn link_active_tokens_to_account(email: &str) {
    let email = email.trim();
    if email.is_empty() || !email.contains('@') {
        return;
    }
    let Some(tokens) = load_tokens() else {
        return;
    };

    let mut accounts = load_stored_accounts();
    let entry = StoredAccountTokens {
        email: email.to_string(),
        access_token: tokens.access_token,
        refresh_token: tokens.refresh_token,
        expires_at_ms: tokens.expires_at_ms,
    };
    if let Some(existing) = accounts.iter_mut().find(|a| a.email == email) {
        *existing = entry;
    } else {
        accounts.push(entry);
    }
    save_stored_accounts(&accounts);
    let _ = set_local(ACTIVE_ACCOUNT_KEY, email);
}

/// Swap the given account's stored tokens into the active slot.
/// Returns false when no tokens are stored for that account.
pub fn activate_account(email: &str) -> bool {
    let email = email.trim();
    let Some(account) = load_stored_accounts()
        .into_iter()
        .find(|a| a.email == email)
    else {
        return false;
    };
    if set_local(ACCESS_KEY, &account.access_token).is_err()
        || set_local(REFRESH_KEY, &account.refresh_token).is_err()
        || set_local(EXPIRES_KEY, &account.expires_at_ms.to_string()).is_err()
    {
        return false;
    }
    let _ = set_local(ACTIVE_ACCOUNT_KEY, email);
    true
}

pub fn active_account_email() -> Option<String> {
    get_local(ACTIVE_ACCOUNT_KEY).filter(|s| !s.is_empty())
}

/// Remove the active account's stored tokens (used on sign-out). The account
/// stays in the recent-accounts list so it can be signed back into.
pub fn forget_active_account() {
    let Some(email) = active_account_email() else {
        return;
    };
    let accounts: Vec<StoredAccountTokens> = load_stored_accounts()
        .into_iter()
        .filter(|a| a.email != email)
        .collect();
    save_stored_accounts(&accounts);
    let _ = clear_local(ACTIVE_ACCOUNT_KEY);
}

/// Accounts with locally stored tokens (one-click switchable), enriched with
/// name/avatar metadata from the recent-accounts list.
pub fn available_accounts() -> Vec<RecentAccount> {
    let recent = load_recent_accounts();
    load_stored_accounts()
        .into_iter()
        .map(|a| {
            let meta = recent.iter().find(|r| r.email == a.email);
            RecentAccount {
                email: a.email,
                name: meta.and_then(|m| m.name.clone()),
                avatar_url: meta.and_then(|m| m.avatar_url.clone()),
            }
        })
        .collect()
}

fn load_stored_accounts() -> Vec<StoredAccountTokens> {
    let raw = get_local(STORED_ACCOUNTS_KEY).unwrap_or_default();
    if raw.is_empty() {
        return Vec::new();
    }
    serde_json::from_str(&raw).unwrap_or_default()
}

fn save_stored_accounts(accounts: &[StoredAccountTokens]) {
    if let Ok(json) = serde_json::to_string(accounts) {
        let _ = set_local(STORED_ACCOUNTS_KEY, &json);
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

pub async fn handle_callback(
    api: &ApiClient,
    code: &str,
    state: &str,
) -> Result<OAuthTokens, ApiError> {
    let expected_state = get_local(STATE_KEY).unwrap_or_default();
    if expected_state.is_empty() || expected_state != state {
        return Err(ApiError::Network("Invalid OAuth state".to_string()));
    }

    let verifier = get_local(PKCE_KEY).unwrap_or_default();
    if verifier.is_empty() {
        return Err(ApiError::Network("Missing PKCE verifier".to_string()));
    }

    let body = serde_json::json!({
        "grant_type": "authorization_code",
        "client_id": CLIENT_ID,
        "code": code,
        "redirect_uri": redirect_uri(),
        "code_verifier": verifier,
    });

    let tokens: OAuthTokenResponse = api.post_no_retry("/oauth/token", &body).await?;
    store_tokens(&tokens)?;
    let _ = clear_local(PKCE_KEY);
    let _ = clear_local(STATE_KEY);
    Ok(load_tokens().unwrap_or(OAuthTokens {
        access_token: tokens.access_token,
        refresh_token: tokens.refresh_token,
        expires_at_ms: js_sys::Date::now() + (tokens.expires_in as f64 * 1000.0),
    }))
}

pub fn load_tokens() -> Option<OAuthTokens> {
    let access = get_local(ACCESS_KEY)?;
    let refresh = get_local(REFRESH_KEY)?;
    let expires = get_local(EXPIRES_KEY)
        .and_then(|v| v.parse::<f64>().ok())
        .unwrap_or(0.0);
    if access.is_empty() || refresh.is_empty() {
        return None;
    }
    Some(OAuthTokens {
        access_token: access,
        refresh_token: refresh,
        expires_at_ms: expires,
    })
}

pub fn clear_tokens() {
    let _ = clear_local(ACCESS_KEY);
    let _ = clear_local(REFRESH_KEY);
    let _ = clear_local(EXPIRES_KEY);
}

pub async fn refresh_tokens(api: &ApiClient) -> Result<OAuthTokens, ApiError> {
    let Some(current) = load_tokens() else {
        return Err(ApiError::Api {
            status: 401,
            message: "Not signed in".to_string(),
        });
    };

    let body = serde_json::json!({
        "grant_type": "refresh_token",
        "client_id": CLIENT_ID,
        "refresh_token": current.refresh_token,
    });

    let tokens: OAuthTokenResponse = api.post_no_retry("/oauth/token", &body).await?;
    store_tokens(&tokens)?;
    // Keep the per-account copy in sync for the account we refreshed.
    if let Some(email) = active_account_email() {
        link_active_tokens_to_account(&email);
    }
    load_tokens().ok_or_else(|| ApiError::Network("Failed to persist OAuth tokens".to_string()))
}

fn store_tokens(tokens: &OAuthTokenResponse) -> Result<(), ApiError> {
    let expires_at = js_sys::Date::now() + (tokens.expires_in as f64 * 1000.0);
    set_local(ACCESS_KEY, &tokens.access_token)?;
    set_local(REFRESH_KEY, &tokens.refresh_token)?;
    set_local(EXPIRES_KEY, &expires_at.to_string())?;
    Ok(())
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
