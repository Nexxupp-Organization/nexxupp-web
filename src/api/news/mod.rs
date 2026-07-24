use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::client::{ApiClient, encode_path_segment};
use super::common::default_api_locale;
use super::error::ApiError;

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
    #[serde(default)]
    pub locales_available: Option<Vec<String>>,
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
    #[serde(default)]
    pub locales_available: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginatedPostsResponse {
    pub posts: Vec<PostSummaryResponse>,
    pub total: i64,
    pub page: i64,
    pub per_page: i64,
    pub total_pages: i64,
}

/// One home grid cell (slot 1 = feature; 2–6 = stack).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HomeShelfSlot {
    pub slot: u8,
    pub post: Option<PostSummaryResponse>,
    #[serde(default)]
    pub pinned: bool,
}

/// Public home shelf (`GET /news/home`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HomePostsResponse {
    pub slots: Vec<HomeShelfSlot>,
    pub total_with_cover: i64,
}

/// Admin home shelf (`GET/PUT /news/admin/home`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HomeShelfAdminResponse {
    pub slots: Vec<HomeShelfSlot>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetHomeSlotRequest {
    pub post_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HomeSlotAssignment {
    pub slot: u8,
    pub post_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetHomeShelfRequest {
    pub slots: Vec<HomeSlotAssignment>,
}

impl ApiClient {
    pub async fn news_posts(
        &self,
        page: i64,
        per_page: i64,
        locale: &str,
    ) -> Result<PaginatedPostsResponse, ApiError> {
        self.get(&format!(
            "/news/posts?page={page}&per_page={per_page}&locale={locale}"
        ))
        .await
    }

    /// Home shelf: admin pins in slots 1–6 + auto-fill empty (covers only for public).
    pub async fn news_home(&self, locale: &str) -> Result<HomePostsResponse, ApiError> {
        self.get(&format!("/news/home?locale={locale}")).await
    }

    pub async fn news_admin_home_shelf(
        &self,
        locale: &str,
    ) -> Result<HomeShelfAdminResponse, ApiError> {
        self.get(&format!("/news/admin/home?locale={locale}"))
            .await
    }

    pub async fn news_admin_set_home_slot(
        &self,
        slot: u8,
        body: &SetHomeSlotRequest,
    ) -> Result<HomeShelfAdminResponse, ApiError> {
        self.patch(&format!("/news/admin/home/{slot}"), body).await
    }

    pub async fn news_admin_set_home_shelf(
        &self,
        body: &SetHomeShelfRequest,
    ) -> Result<HomeShelfAdminResponse, ApiError> {
        self.put("/news/admin/home", body).await
    }

    pub async fn news_post(&self, slug: &str, locale: &str) -> Result<PostResponse, ApiError> {
        let slug = encode_path_segment(slug);
        self.get(&format!("/news/posts/{slug}?locale={locale}"))
            .await
    }

    pub async fn news_tags(&self) -> Result<Vec<TagResponse>, ApiError> {
        self.get("/news/tags").await
    }

    pub async fn news_posts_by_tag(
        &self,
        tag: &str,
        page: i64,
        per_page: i64,
        locale: &str,
    ) -> Result<PaginatedPostsResponse, ApiError> {
        let tag = encode_path_segment(tag);
        self.get(&format!(
            "/news/tags/{tag}/posts?page={page}&per_page={per_page}&locale={locale}"
        ))
        .await
    }

    pub async fn news_search(
        &self,
        query: &str,
        page: i64,
        per_page: i64,
        locale: &str,
    ) -> Result<PaginatedPostsResponse, ApiError> {
        let encoded = js_sys::encode_uri_component(query);
        self.get(&format!(
            "/news/search?q={encoded}&page={page}&per_page={per_page}&locale={locale}"
        ))
        .await
    }
}
