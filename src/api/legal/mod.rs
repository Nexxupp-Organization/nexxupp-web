use serde::{Deserialize, Serialize};

use super::client::{ApiClient, encode_path_segment};
use super::common::default_api_locale;
use super::error::ApiError;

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
    #[serde(default)]
    pub locales_available: Option<Vec<String>>,
}

impl ApiClient {
    pub async fn legal_document(
        &self,
        slug: &str,
        locale: &str,
    ) -> Result<LegalDocumentResponse, ApiError> {
        let slug = encode_path_segment(slug);
        self.get(&format!("/legal/{slug}?locale={locale}")).await
    }
}
