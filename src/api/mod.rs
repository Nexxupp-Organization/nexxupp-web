//! HTTP API client — organized by backend domain.
//!
//! ```text
//! api/
//!   client.rs, config.rs, error.rs, common.rs   # shared infrastructure
//!   auth/     — /auth/*, /me, sessions, MFA
//!   oauth/    — /oauth/consent (authorize UI)
//!   news/     — /news/*
//!   legal/    — /legal/*
//!   products/ — /products/*, /me/products/*
//!   users/    — /users/*
//!   health/   — /health, /ready
//! ```
//!
//! Calendar product APIs live in the separate `calendar-web` app.

mod auth;
mod client;
mod common;
mod config;
mod error;
mod health;
mod legal;
mod news;
mod oauth;
mod products;
mod users;

pub use auth::{
    AccountExportResponse, CaptchaConfigResponse, ChangePasswordRequest, DeleteAccountRequest,
    ForgotPasswordRequest, LoginResponse, MfaBackupCodesResponse, MfaEnableRequest,
    MfaSetupResponse, MfaStatusResponse, MfaVerifyRequest, ResetPasswordRequest, SessionResponse,
    UpdateProfileRequest, UpdateUserSettingsRequest, UserResponse, UserSettings,
};
pub use auth::{LoginRequest, RegisterRequest, captcha_config_disabled};
pub use client::{ApiClient, encode_path_segment};
pub use common::MessageResponse;
pub use config::{DEFAULT_API_BASE_URL, api_base_url};
pub use error::{ApiError, ErrorResponse};
pub use health::{HealthResponse, ReadyResponse};
pub use legal::LegalDocumentResponse;
pub use news::{
    AuthorResponse, HomePostsResponse, HomeShelfAdminResponse, HomeShelfSlot, HomeSlotAssignment,
    PaginatedPostsResponse, PostResponse, PostSummaryResponse, SetHomeShelfRequest,
    SetHomeSlotRequest, TagResponse,
};
pub use oauth::{OAuthConsentRequest, OAuthConsentResponse};
pub use products::{
    DeleteProductRequest, ProductCatalogItem, ProductMediaItem, ProductMediaKind,
    ProductUserStatus, PublicProductDetail, PublicProductSummary, PublicProductsListResponse,
    UserProductsResponse,
};
pub use users::UserSearchResult;
