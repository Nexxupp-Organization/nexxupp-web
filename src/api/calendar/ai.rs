use super::types::{CalendarAiAssistRequest, CalendarAiAssistResponse};
use crate::api::client::{encode_path_segment, ApiClient};
use crate::api::error::ApiError;

const PREFIX: &str = "/calendar";

impl ApiClient {
    pub async fn calendar_ai_assist(
        &self,
        calendar_id: &str,
        body: &CalendarAiAssistRequest,
    ) -> Result<CalendarAiAssistResponse, ApiError> {
        let id = encode_path_segment(calendar_id);
        self.post(&format!("{PREFIX}/calendars/{id}/ai/assist"), body)
            .await
    }
}