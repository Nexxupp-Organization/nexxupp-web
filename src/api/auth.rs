use serde::Serialize;

use super::client::ApiClient;
use super::error::ApiError;
use super::types::{
    CaptchaConfigResponse, ChangePasswordRequest, ForgotPasswordRequest, LoginResponse,
    MessageResponse, MfaBackupCodesResponse, MfaEnableRequest, MfaSetupResponse,
    MfaStatusResponse, MfaVerifyRequest, PasswordOrCodeRequest, ResetPasswordRequest,
    SessionActionRequest, SessionResponse, UserResponse,
};

#[derive(Debug, Clone, Serialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub captcha_token: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize)]
struct EmptyBody {}

impl ApiClient {
    // ── Public config ────────────────────────────────────────────────────────

    pub async fn auth_captcha_config(&self) -> Result<CaptchaConfigResponse, ApiError> {
        self.get_no_retry("/auth/captcha-config").await
    }

    // ── Registration & email verification ──────────────────────────────────

    pub async fn auth_register(&self, body: &RegisterRequest) -> Result<MessageResponse, ApiError> {
        self.post_no_retry("/auth/register", body).await
    }

    pub async fn auth_verify_email(&self, token: &str) -> Result<MessageResponse, ApiError> {
        self.get_query("/auth/verify", &[("token", token)]).await
    }

    // ── Login / logout / refresh ─────────────────────────────────────────────

    pub async fn auth_login(&self, body: &LoginRequest) -> Result<LoginResponse, ApiError> {
        self.post_no_retry("/auth/login", body).await
    }

    pub async fn auth_clear_session(&self) -> Result<(), ApiError> {
        self.post_no_retry::<_, MessageResponse>("/auth/clear-session", &EmptyBody {})
            .await
            .map(|_| ())
    }

    pub async fn auth_mfa_verify(&self, body: &MfaVerifyRequest) -> Result<LoginResponse, ApiError> {
        self.post("/auth/mfa/verify", body).await
    }

    pub async fn auth_refresh(&self) -> Result<MessageResponse, ApiError> {
        self.post("/auth/refresh", &EmptyBody {}).await
    }

    pub async fn auth_logout(&self) -> Result<MessageResponse, ApiError> {
        self.post("/auth/logout", &EmptyBody {}).await
    }

    // ── Password recovery & change ───────────────────────────────────────────

    pub async fn auth_forgot_password(
        &self,
        body: &ForgotPasswordRequest,
    ) -> Result<MessageResponse, ApiError> {
        self.post("/auth/forgot-password", body).await
    }

    pub async fn auth_validate_reset_token(&self, token: &str) -> Result<MessageResponse, ApiError> {
        self.get_query("/auth/reset-password", &[("token", token)]).await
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

    // ── Current user ─────────────────────────────────────────────────────────

    pub async fn me(&self) -> Result<UserResponse, ApiError> {
        self.get("/me").await
    }

    // ── Sessions ─────────────────────────────────────────────────────────────

    pub async fn auth_sessions(&self) -> Result<Vec<SessionResponse>, ApiError> {
        self.get("/auth/sessions").await
    }

    pub async fn auth_logout_session(
        &self,
        session_id: &str,
        password: &str,
    ) -> Result<MessageResponse, ApiError> {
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

    // ── MFA management ───────────────────────────────────────────────────────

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