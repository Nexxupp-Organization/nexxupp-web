use serde::{Deserialize, Serialize};

use super::client::ApiClient;
use super::error::ApiError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
}

/// `GET /ready` — extra fields only when `X-Ready-Token` is sent.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReadyResponse {
    pub status: String,
    #[serde(default)]
    pub database: Option<String>,
    #[serde(default)]
    pub redis: Option<String>,
    #[serde(default)]
    pub cortex: Option<String>,
}

impl ApiClient {
    pub async fn health(&self) -> Result<HealthResponse, ApiError> {
        self.get_no_retry("/health").await
    }

    pub async fn ready(&self) -> Result<ReadyResponse, ApiError> {
        self.get_no_retry("/ready").await
    }
}
