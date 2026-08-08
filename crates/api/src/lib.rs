//! HTTP API client — organized by backend domain.
//!
//! ```text
//! api/
//!   client.rs, config.rs, error.rs, common.rs   # shared infrastructure
//!   oauth_client.rs  — OAuth PKCE client (product apps)
//!   auth/     — /auth/*, /me, sessions, MFA, ws-ticket
//!   oauth/    — /oauth/consent (authorize UI)
//!   calendar/ — /calendar/* (events, members, share, realtime WS)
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
mod oauth;
pub mod oauth_client;
mod products;
mod users;

pub use auth::{
    AccountExportResponse, CaptchaConfigResponse, ChangePasswordRequest, DeleteAccountRequest,
    ForgotPasswordRequest, LoginResponse, MfaBackupCodesResponse, MfaEnableRequest,
    MfaSetupResponse, MfaStatusResponse, MfaVerifyRequest, ResetPasswordRequest, SessionResponse,
    UpdateProfileRequest, UpdateUserSettingsRequest, UserResponse, UserSettings,
    UserSettingsResponse, WsTicketResponse,
};
pub use auth::{LoginRequest, RegisterRequest, captcha_config_disabled};
pub use calendar::{
    ActivityResponse, AttendeeResponse, CalendarAiActionResult, CalendarAiAssistRequest,
    CalendarAiAssistResponse, CalendarAiUserCandidate, CalendarNotificationPreferencesResponse,
    CalendarResponse, CreateCalendarRequest, CreateEventExceptionRequest, CreateEventRequest,
    CreateReminderRequest, CreateShareLinkRequest, EventExceptionResponse, EventResponse,
    IcsImportResponse, InviteAttendeeRequest, InviteMemberRequest, MemberResponse, MemberRole,
    OnlineMembersResponse, RecurrenceFrequency, RecurrenceRequest, RecurrenceResponse,
    ReminderResponse, ShareLinkAnalyticsResponse, ShareLinkResponse, ShareTokenViewResponse,
    SuggestAlternativeTimeRequest, SuggestAlternativeTimeResponse, TransferOwnershipRequest,
    UpdateCalendarNotificationPreferencesRequest, UpdateCalendarRequest, UpdateEventRequest,
    UpdateMemberRoleRequest, WsInboundMessage, WsNotification, WsOutboundMessage, calendar_ws_url,
    calendar_ws_url_with_ticket, calendar_ws_url_with_token,
};
pub use client::{ApiClient, encode_path_segment};
pub use common::{MessageResponse, default_api_locale, set_api_locale};
pub use config::{DEFAULT_API_BASE_URL, api_base_url, ws_api_base_url};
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
