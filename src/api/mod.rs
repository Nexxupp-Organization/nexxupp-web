//! HTTP API client — organized by backend domain.
//!
//! ```text
//! api/
//!   client.rs, config.rs, error.rs, common.rs   # shared infrastructure
//!   auth/     — /auth/*, /me, sessions, MFA
//!   calendar/ — /calendar/*
//!   news/     — /news/*
//!   legal/    — /legal/*
//!   products/ — /products/*, /me/products/*
//!   users/    — /users/*
//!   health/   — /health, /ready
//! ```

mod auth;
mod calendar;
mod client;
mod common;
mod config;
mod error;
mod health;
mod legal;
mod news;
mod products;
mod users;

pub use auth::{
    captcha_config_disabled, LoginRequest, RegisterRequest,
};
pub use auth::{
    CaptchaConfigResponse, ChangePasswordRequest, ForgotPasswordRequest, LoginResponse,
    MfaBackupCodesResponse, MfaEnableRequest, MfaSetupResponse, MfaStatusResponse,
    MfaVerifyRequest, ResetPasswordRequest, SessionResponse, UpdateProfileRequest, UserResponse,
};
pub use calendar::{
    calendar_ws_url, ActivityResponse, AttendeeResponse, CalendarAiActionResult,
    CalendarAiAssistRequest, CalendarAiAssistResponse, CalendarAiUserCandidate,
    CalendarResponse, CreateCalendarRequest, CreateEventExceptionRequest, CreateEventRequest,
    CreateReminderRequest, CreateShareLinkRequest, EventExceptionResponse, EventResponse,
    IcsImportResponse, InviteAttendeeRequest, InviteMemberRequest, MemberResponse, MemberRole,
    OnlineMembersResponse, RecurrenceFrequency, RecurrenceRequest, RecurrenceResponse,
    ReminderResponse, ShareLinkResponse, ShareTokenViewResponse, SuggestAlternativeTimeRequest,
    SuggestAlternativeTimeResponse, TransferOwnershipRequest, UpdateCalendarRequest,
    UpdateEventRequest, UpdateMemberRoleRequest, WsNotification, WsOutboundMessage,
};
pub use client::{encode_path_segment, ApiClient};
pub use common::MessageResponse;
pub use config::{api_base_url, DEFAULT_API_BASE_URL};
pub use error::{ApiError, ErrorResponse};
pub use health::{HealthResponse, ReadyResponse};
pub use legal::LegalDocumentResponse;
pub use news::{
    AuthorResponse, PaginatedPostsResponse, PostResponse, PostSummaryResponse, TagResponse,
};
pub use products::{
    DeleteProductRequest, ProductCatalogItem, ProductMediaItem, ProductMediaKind,
    ProductUserStatus, PublicProductDetail, PublicProductSummary, PublicProductsListResponse,
    UserProductsResponse,
};
pub use users::UserSearchResult;