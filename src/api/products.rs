use serde::Serialize;

use super::client::ApiClient;
use super::error::ApiError;
use super::types::{
    PublicProductDetail, PublicProductsListResponse, UserProductsResponse,
};

#[derive(Serialize)]
struct EmptyBody {}

#[derive(Serialize)]
struct DeleteProductRequest<'a> {
    password_or_code: &'a str,
}

impl ApiClient {
    pub async fn catalog_products(&self, locale: &str) -> Result<PublicProductsListResponse, ApiError> {
        self.get(&format!("/products?locale={locale}")).await
    }

    pub async fn catalog_product(
        &self,
        slug: &str,
        locale: &str,
    ) -> Result<PublicProductDetail, ApiError> {
        self.get(&format!("/products/{slug}?locale={locale}")).await
    }

    pub async fn my_products(&self) -> Result<UserProductsResponse, ApiError> {
        self.get("/me/products").await
    }

    pub async fn enable_product(&self, slug: &str) -> Result<UserProductsResponse, ApiError> {
        self.post(&format!("/me/products/{slug}/enable"), &EmptyBody {})
            .await
    }

    pub async fn delete_product(
        &self,
        slug: &str,
        password_or_code: &str,
    ) -> Result<UserProductsResponse, ApiError> {
        self.post(
            &format!("/me/products/{slug}/delete"),
            &DeleteProductRequest { password_or_code },
        )
        .await
    }
}