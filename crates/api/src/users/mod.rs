use serde::{Deserialize, Serialize};

use super::client::{ApiClient, encode_path_segment};
use super::error::ApiError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSearchResult {
    pub id: String,
    pub username: String,
    #[serde(default)]
    pub avatar_url: Option<String>,
}

impl ApiClient {
    /// `GET /users/search?q=&limit=` — requires auth cookie.
    pub async fn search_users(
        &self,
        query: &str,
        limit: i64,
    ) -> Result<Vec<UserSearchResult>, ApiError> {
        let q = encode_path_segment(query);
        self.get(&format!("/users/search?q={q}&limit={limit}"))
            .await
    }

    /// `GET /users/search?q=` — parent-account user lookup (member invite UX).
    pub async fn users_search(&self, query: &str) -> Result<Vec<UserSearchResult>, ApiError> {
        let q = encode_path_segment(query);
        self.get(&format!("/users/search?q={q}")).await
    }
}
