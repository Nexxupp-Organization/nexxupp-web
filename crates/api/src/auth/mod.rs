use serde::{Deserialize, Serialize};

use super::client::{ApiClient, encode_path_segment};
use super::common::{EmptyBody, MessageResponse};
use super::error::ApiError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaptchaConfigResponse {
    pub enable_captcha: bool,
    pub captcha_provider: String,
    pub captcha_site_key: String,
    pub trigger_after_failed_attempts: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginResponse {
    pub message: String,
    #[serde(default)]
    pub mfa_required: Option<bool>,
    #[serde(default)]
    pub challenge_token: Option<String>,
}

/// Parent-account preferences (`GET/PATCH /me/settings`, also nested on `/me`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UserSettings {
    #[serde(default = "default_locale")]
    pub locale: String,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_timezone")]
    pub timezone: String,
    #[serde(default = "default_week_starts_on")]
    pub week_starts_on: i8,
    #[serde(default = "default_date_format")]
    pub date_format: String,
    #[serde(default = "default_time_format")]
    pub time_format: String,
    #[serde(default = "default_email_notifications")]
    pub email_notifications: bool,
    #[serde(default)]
    pub default_product_slug: Option<String>,
}

impl Default for UserSettings {
    fn default() -> Self {
        Self {
            locale: default_locale(),
            theme: default_theme(),
            timezone: default_timezone(),
            week_starts_on: default_week_starts_on(),
            date_format: default_date_format(),
            time_format: default_time_format(),
            email_notifications: default_email_notifications(),
            default_product_slug: None,
        }
    }
}

fn default_locale() -> String {
    "en".into()
}
fn default_theme() -> String {
    "system".into()
}
fn default_timezone() -> String {
    "UTC".into()
}
fn default_week_starts_on() -> i8 {
    1
}
fn default_date_format() -> String {
    "YYYY-MM-DD".into()
}
fn default_time_format() -> String {
    "24h".into()
}
fn default_email_notifications() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateUserSettingsRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub week_starts_on: Option<i8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_format: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_format: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_notifications: Option<bool>,
    /// Empty string clears default product landing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_product_slug: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserResponse {
    pub id: String,
    pub email: String,
    pub is_verified: bool,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub avatar_url: Option<String>,
    #[serde(default)]
    pub settings: UserSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateProfileRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(default)]
    pub remove_avatar: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct DeleteAccountRequest {
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountExportResponse {
    pub profile: UserResponse,
    #[serde(default)]
    pub products: serde_json::Value,
    pub session_count: i64,
    pub exported_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForgotPasswordRequest {
    pub email: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResetPasswordRequest {
    pub token: String,
    pub new_password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionActionRequest {
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionResponse {
    pub id: String,
    pub device_id: Option<String>,
    pub device: Option<String>,
    pub ip: Option<String>,
    pub created_at: String,
    pub is_current: bool,
}

/// Parent-account settings alias used by product apps (same wire shape as [`UserSettings`]).
pub type UserSettingsResponse = UserSettings;

/// Response from `POST /me/ws-ticket` (backend short-lived WebSocket auth).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WsTicketResponse {
    pub ticket: String,
    pub expires_in: i64,
    #[serde(default)]
    pub token_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MfaSetupResponse {
    pub secret: String,
    pub otpauth_url: String,
    #[serde(default)]
    pub qr_code: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MfaEnableRequest {
    pub code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MfaVerifyRequest {
    pub challenge_token: String,
    pub code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasswordOrCodeRequest {
    pub password_or_code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MfaStatusResponse {
    pub mfa_enabled: bool,
    pub backup_codes_remaining: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MfaBackupCodesResponse {
    pub message: String,
    pub backup_codes: Vec<String>,
}

/// Matches backend `LoginRequest` — `login` is email or username.
#[derive(Debug, Clone, Serialize)]
pub struct LoginRequest {
    pub login: String,
    pub password: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub captcha_token: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
}

/// Used when `/auth/captcha-config` is unreachable so login is not blocked in dev.
pub fn captcha_config_disabled() -> CaptchaConfigResponse {
    CaptchaConfigResponse {
        enable_captcha: false,
        captcha_provider: String::new(),
        captcha_site_key: String::new(),
        trigger_after_failed_attempts: 0,
    }
}

impl ApiClient {
    pub async fn auth_captcha_config(&self) -> Result<CaptchaConfigResponse, ApiError> {
        self.get_no_retry("/auth/captcha-config").await
    }

    pub async fn auth_register(&self, body: &RegisterRequest) -> Result<MessageResponse, ApiError> {
        self.post_no_retry("/auth/register", body).await
    }

    pub async fn auth_verify_email(&self, token: &str) -> Result<MessageResponse, ApiError> {
        self.get_no_retry_query("/auth/verify", &[("token", token)])
            .await
    }

    pub async fn auth_login(&self, body: &LoginRequest) -> Result<LoginResponse, ApiError> {
        self.post_no_retry("/auth/login", body).await
    }

    pub async fn auth_clear_session(&self) -> Result<(), ApiError> {
        self.post_no_retry::<_, MessageResponse>("/auth/clear-session", &EmptyBody {})
            .await
            .map(|_| ())
    }

    pub async fn auth_mfa_verify(
        &self,
        body: &MfaVerifyRequest,
    ) -> Result<LoginResponse, ApiError> {
        self.post_no_retry("/auth/mfa/verify", body).await
    }

    pub async fn auth_refresh(&self) -> Result<MessageResponse, ApiError> {
        self.post("/auth/refresh", &EmptyBody {}).await
    }

    pub async fn auth_logout(&self) -> Result<MessageResponse, ApiError> {
        self.post("/auth/logout", &EmptyBody {}).await
    }

    pub async fn auth_forgot_password(
        &self,
        body: &ForgotPasswordRequest,
    ) -> Result<MessageResponse, ApiError> {
        self.post("/auth/forgot-password", body).await
    }

    pub async fn auth_validate_reset_token(
        &self,
        token: &str,
    ) -> Result<MessageResponse, ApiError> {
        self.get_no_retry_query("/auth/reset-password", &[("token", token)])
            .await
    }

    pub async fn auth_reset_password(
        &self,
        body: &ResetPasswordRequest,
    ) -> Result<MessageResponse, ApiError> {
        self.post("/auth/reset-password", body).await
    }

    pub async fn auth_change_password(
        &self,
        body: &ChangePasswordRequest,
    ) -> Result<MessageResponse, ApiError> {
        self.post("/auth/change-password", body).await
    }

    pub async fn me(&self) -> Result<UserResponse, ApiError> {
        self.get("/me").await
    }

    pub async fn update_profile(
        &self,
        body: &UpdateProfileRequest,
    ) -> Result<UserResponse, ApiError> {
        self.patch("/me", body).await
    }

    /// `POST /me/avatar` — multipart field name must be `file`.
    pub async fn upload_avatar(&self, file: web_sys::File) -> Result<UserResponse, ApiError> {
        let form = web_sys::FormData::new()
            .map_err(|e| ApiError::Network(format!("FormData init failed: {e:?}")))?;
        form.append_with_blob("file", &file)
            .map_err(|e| ApiError::Network(format!("FormData append failed: {e:?}")))?;
        self.post_multipart("/me/avatar", form).await
    }

    pub async fn get_settings(&self) -> Result<UserSettings, ApiError> {
        self.get("/me/settings").await
    }

    pub async fn update_settings(
        &self,
        body: &UpdateUserSettingsRequest,
    ) -> Result<UserSettings, ApiError> {
        self.patch("/me/settings", body).await
    }

    /// Alias of [`Self::get_settings`] used by product apps.
    pub async fn me_settings(&self) -> Result<UserSettings, ApiError> {
        self.get_settings().await
    }

    /// Alias of [`Self::update_settings`] used by product apps.
    pub async fn update_me_settings(
        &self,
        body: &UpdateUserSettingsRequest,
    ) -> Result<UserSettings, ApiError> {
        self.update_settings(body).await
    }

    /// `POST /me/ws-ticket` — short-lived, single-use ticket for browser WebSocket auth.
    /// Prefer `?ticket=` on WS upgrade over putting the access JWT in the query string.
    pub async fn me_ws_ticket(&self) -> Result<WsTicketResponse, ApiError> {
        self.post("/me/ws-ticket", &EmptyBody {}).await
    }

    pub async fn export_account(&self) -> Result<AccountExportResponse, ApiError> {
        self.get("/me/export").await
    }

    pub async fn delete_account(&self, password: &str) -> Result<MessageResponse, ApiError> {
        self.delete_with_body(
            "/me",
            &DeleteAccountRequest {
                password: password.to_string(),
            },
        )
        .await
    }

    pub async fn auth_sessions(&self) -> Result<Vec<SessionResponse>, ApiError> {
        self.get("/auth/sessions").await
    }

    pub async fn auth_logout_session(
        &self,
        session_id: &str,
        password: &str,
    ) -> Result<MessageResponse, ApiError> {
        let session_id = encode_path_segment(session_id);
        self.delete_with_body(
            &format!("/auth/sessions/{session_id}"),
            &SessionActionRequest {
                password: password.to_string(),
            },
        )
        .await
    }

    pub async fn auth_logout_all(&self, password: &str) -> Result<MessageResponse, ApiError> {
        self.delete_with_body(
            "/auth/sessions",
            &SessionActionRequest {
                password: password.to_string(),
            },
        )
        .await
    }

    pub async fn auth_mfa_setup(&self) -> Result<MfaSetupResponse, ApiError> {
        self.post("/auth/mfa/setup", &EmptyBody {}).await
    }

    pub async fn auth_mfa_enable(
        &self,
        body: &MfaEnableRequest,
    ) -> Result<MfaBackupCodesResponse, ApiError> {
        self.post("/auth/mfa/enable", body).await
    }

    pub async fn auth_mfa_status(&self) -> Result<MfaStatusResponse, ApiError> {
        self.get("/auth/mfa/status").await
    }

    pub async fn auth_mfa_disable(
        &self,
        password_or_code: &str,
    ) -> Result<MessageResponse, ApiError> {
        self.post(
            "/auth/mfa/disable",
            &PasswordOrCodeRequest {
                password_or_code: password_or_code.to_string(),
            },
        )
        .await
    }

    pub async fn auth_mfa_regenerate_backup_codes(
        &self,
        password_or_code: &str,
    ) -> Result<MfaBackupCodesResponse, ApiError> {
        self.post(
            "/auth/mfa/backup-codes/regenerate",
            &PasswordOrCodeRequest {
                password_or_code: password_or_code.to_string(),
            },
        )
        .await
    }
}
