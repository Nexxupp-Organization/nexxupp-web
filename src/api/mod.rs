mod auth;
mod news;
mod client;
mod config;
mod error;
mod health;
mod legal;
mod products;
mod types;

pub use auth::{LoginRequest, RegisterRequest};
// Auth request/response types are re-exported from `types` via `pub use types::*`.
pub use client::ApiClient;
pub use config::{DEFAULT_API_BASE_URL, api_base_url};
pub use error::{ApiError, ErrorResponse};
pub use types::*;
