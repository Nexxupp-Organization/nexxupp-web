use super::client::ApiClient;
use super::error::ApiError;
use super::types::HealthResponse;

impl ApiClient {
    pub async fn health(&self) -> Result<HealthResponse, ApiError> {
        self.get("/health").await
    }

    pub async fn ready(&self) -> Result<HealthResponse, ApiError> {
        self.get("/ready").await
    }
}
