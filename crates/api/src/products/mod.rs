use serde::{Deserialize, Serialize};

use super::client::{ApiClient, encode_path_segment};
use super::common::EmptyBody;
use super::error::ApiError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteProductRequest {
    pub password_or_code: String,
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
    #[serde(default)]
    pub product_id: String,
    pub kind: ProductMediaKind,
    pub url: String,
    pub provider: String,
    pub alt_text: Option<String>,
    pub caption: Option<String>,
    pub sort_order: i32,
    #[serde(default)]
    pub created_at: Option<String>,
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

impl ApiClient {
    pub async fn catalog_products(
        &self,
        locale: &str,
    ) -> Result<PublicProductsListResponse, ApiError> {
        self.get(&format!("/products?locale={locale}")).await
    }

    pub async fn catalog_product(
        &self,
        slug: &str,
        locale: &str,
    ) -> Result<PublicProductDetail, ApiError> {
        let slug = encode_path_segment(slug);
        self.get(&format!("/products/{slug}?locale={locale}")).await
    }

    pub async fn my_products(&self) -> Result<UserProductsResponse, ApiError> {
        self.get("/me/products").await
    }

    pub async fn enable_product(&self, slug: &str) -> Result<UserProductsResponse, ApiError> {
        let slug = encode_path_segment(slug);
        self.post(&format!("/me/products/{slug}/enable"), &EmptyBody {})
            .await
    }

    pub async fn delete_product(
        &self,
        slug: &str,
        password_or_code: &str,
    ) -> Result<UserProductsResponse, ApiError> {
        let slug = encode_path_segment(slug);
        self.post(
            &format!("/me/products/{slug}/delete"),
            &DeleteProductRequest {
                password_or_code: password_or_code.to_string(),
            },
        )
        .await
    }
}
