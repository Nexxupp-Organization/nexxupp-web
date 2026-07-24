use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub(crate) struct EmptyBody {}

pub(crate) fn default_api_locale() -> String {
    "en".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageResponse {
    pub message: String,
}
