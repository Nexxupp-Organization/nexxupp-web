use serde::Deserialize;
use thiserror::Error;

#[derive(Debug, Clone, Deserialize)]
pub struct ErrorResponse {
    pub status: u16,
    #[serde(alias = "error")]
    pub message: String,
}

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("HTTP request failed: {0}")]
    Network(String),

    #[error("API error ({status}): {message}")]
    Api { status: u16, message: String },

    #[error("Failed to parse response: {0}")]
    Parse(String),
}

impl ApiError {
    pub fn from_response(status: u16, body: &str) -> Self {
        if let Ok(err) = serde_json::from_str::<ErrorResponse>(body) {
            Self::Api {
                status: err.status,
                message: err.message,
            }
        } else {
            Self::Api {
                status,
                message: if body.is_empty() {
                    "Request failed".to_string()
                } else {
                    body.to_string()
                },
            }
        }
    }
}
