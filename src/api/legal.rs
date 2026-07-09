use super::client::ApiClient;
use super::error::ApiError;
use super::types::LegalDocumentResponse;

impl ApiClient {
    pub async fn legal_document(
        &self,
        slug: &str,
        locale: &str,
    ) -> Result<LegalDocumentResponse, ApiError> {
        self.get(&format!("/legal/{slug}?locale={locale}")).await
    }
}
