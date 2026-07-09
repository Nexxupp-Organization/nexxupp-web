use super::client::ApiClient;
use super::error::ApiError;
use super::types::{PaginatedPostsResponse, PostResponse, TagResponse};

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

    pub async fn news_post(&self, slug: &str, locale: &str) -> Result<PostResponse, ApiError> {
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
