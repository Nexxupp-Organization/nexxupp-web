use serde::{Deserialize, Serialize};
use serde_json::Value;

fn default_api_locale() -> String {
    "en".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageResponse {
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthorResponse {
    pub id: String,
    pub email: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagResponse {
    pub id: String,
    pub name: String,
    pub slug: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostSummaryResponse {
    pub id: String,
    pub title: String,
    pub slug: String,
    pub excerpt: Option<String>,
    pub cover_image: Option<String>,
    pub og_image: Option<String>,
    pub author: AuthorResponse,
    pub tags: Vec<TagResponse>,
    pub read_time_minutes: i32,
    pub views: i64,
    pub status: String,
    pub canonical_url: Option<String>,
    pub meta_robots: Option<String>,
    pub published_at: Option<String>,
    pub created_at: String,
    #[serde(default = "default_api_locale")]
    pub locale: String,
    #[serde(default)]
    pub locale_fallback: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostResponse {
    pub id: String,
    pub title: String,
    pub slug: String,
    pub excerpt: Option<String>,
    pub content: String,
    pub cover_image: Option<String>,
    pub author: AuthorResponse,
    pub tags: Vec<TagResponse>,
    pub read_time_minutes: i32,
    pub views: i64,
    pub status: String,
    pub seo_title: Option<String>,
    pub seo_description: Option<String>,
    pub og_image: Option<String>,
    pub canonical_url: Option<String>,
    pub meta_robots: Option<String>,
    pub structured_data: Option<Value>,
    pub published_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default = "default_api_locale")]
    pub locale: String,
    #[serde(default)]
    pub locale_fallback: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginatedPostsResponse {
    pub posts: Vec<PostSummaryResponse>,
    pub total: i64,
    pub page: i64,
    pub per_page: i64,
    pub total_pages: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LegalDocumentResponse {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub excerpt: Option<String>,
    pub content: String,
    pub status: String,
    pub published_at: Option<String>,
    pub effective_date: Option<String>,
    pub version: Option<String>,
    pub seo_title: Option<String>,
    pub seo_description: Option<String>,
    pub og_image: Option<String>,
    pub canonical_url: Option<String>,
    pub meta_robots: Option<String>,
    pub updated_at: String,
    #[serde(default = "default_api_locale")]
    pub locale: String,
    #[serde(default)]
    pub locale_fallback: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProductUserStatus {
    Available,
    Enabled,
    Deleted,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductCatalogItem {
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    pub tag: Option<String>,
    pub card_image: Option<String>,
    pub status: ProductUserStatus,
    pub enabled_at: Option<String>,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProductsResponse {
    pub needs_setup: bool,
    pub enabled_count: i64,
    pub products: Vec<ProductCatalogItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicProductSummary {
    pub slug: String,
    pub name: String,
    pub tag: Option<String>,
    pub tagline: Option<String>,
    pub description: Option<String>,
    pub hero_image: Option<String>,
    pub card_image: Option<String>,
    pub is_live: bool,
    pub sort_order: i32,
    pub locale: String,
    pub locale_fallback: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProductMediaKind {
    Image,
    Video,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductMediaItem {
    pub id: String,
    pub kind: ProductMediaKind,
    pub url: String,
    pub provider: String,
    pub alt_text: Option<String>,
    pub caption: Option<String>,
    pub sort_order: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicProductDetail {
    pub slug: String,
    pub name: String,
    pub tag: Option<String>,
    pub tagline: Option<String>,
    pub description: Option<String>,
    pub long_description: Option<String>,
    pub features: Vec<String>,
    pub hero_image: Option<String>,
    pub card_image: Option<String>,
    pub app_url: Option<String>,
    pub docs_url: Option<String>,
    pub seo_title: Option<String>,
    pub seo_description: Option<String>,
    pub og_image: Option<String>,
    pub is_live: bool,
    pub published_at: Option<String>,
    pub media: Vec<ProductMediaItem>,
    pub locale: String,
    pub locale_fallback: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicProductsListResponse {
    pub products: Vec<PublicProductSummary>,
    pub total: i64,
    pub live_count: i64,
}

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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserResponse {
    pub id: String,
    pub email: String,
    pub is_verified: bool,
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
}
