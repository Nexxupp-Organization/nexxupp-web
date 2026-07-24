use serde::{Deserialize, Serialize};

use super::client::ApiClient;
use super::error::ApiError;

#[derive(Debug, Clone, Serialize)]
pub struct OAuthConsentRequest {
    pub client_id: String,
    pub redirect_uri: String,
    pub scope: String,
    pub state: String,
    pub code_challenge: String,
    pub code_challenge_method: String,
    pub approved: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OAuthConsentResponse {
    pub redirect_url: String,
}

impl ApiClient {
    pub async fn oauth_consent(
        &self,
        body: &OAuthConsentRequest,
    ) -> Result<OAuthConsentResponse, ApiError> {
        self.post("/oauth/consent", body).await
    }
}
