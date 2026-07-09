use super::types::{
    ActivityResponse, CalendarResponse, CreateCalendarRequest, UpdateCalendarRequest,
};
use crate::api::client::{encode_path_segment, ApiClient};
use crate::api::common::{EmptyBody, MessageResponse};
use crate::api::error::ApiError;

const PREFIX: &str = "/calendar";

impl ApiClient {
    pub async fn calendar_create(
        &self,
        body: &CreateCalendarRequest,
    ) -> Result<CalendarResponse, ApiError> {
        self.post(&format!("{PREFIX}/calendars"), body).await
    }

    pub async fn calendar_list(
        &self,
        search: Option<&str>,
    ) -> Result<Vec<CalendarResponse>, ApiError> {
        let path = match search.filter(|s| !s.is_empty()) {
            Some(q) => {
                let q = encode_path_segment(q);
                format!("{PREFIX}/calendars?search={q}")
            }
            None => format!("{PREFIX}/calendars"),
        };
        self.get(&path).await
    }

    pub async fn calendar_get(&self, id: &str) -> Result<CalendarResponse, ApiError> {
        let id = encode_path_segment(id);
        self.get(&format!("{PREFIX}/calendars/{id}")).await
    }

    pub async fn calendar_update(
        &self,
        id: &str,
        body: &UpdateCalendarRequest,
    ) -> Result<CalendarResponse, ApiError> {
        let id = encode_path_segment(id);
        self.put(&format!("{PREFIX}/calendars/{id}"), body).await
    }

    pub async fn calendar_delete(&self, id: &str) -> Result<MessageResponse, ApiError> {
        let id = encode_path_segment(id);
        self.delete(&format!("{PREFIX}/calendars/{id}")).await
    }

    pub async fn calendar_restore(&self, id: &str) -> Result<CalendarResponse, ApiError> {
        let id = encode_path_segment(id);
        self.post(
            &format!("{PREFIX}/calendars/{id}/restore"),
            &EmptyBody {},
        )
        .await
    }

    pub async fn calendar_mark_seen(&self, id: &str) -> Result<MessageResponse, ApiError> {
        let id = encode_path_segment(id);
        self.post(&format!("{PREFIX}/calendars/{id}/seen"), &EmptyBody {})
            .await
    }

    pub async fn calendar_activities(&self, id: &str) -> Result<Vec<ActivityResponse>, ApiError> {
        let id = encode_path_segment(id);
        self.get(&format!("{PREFIX}/calendars/{id}/activities"))
            .await
    }
}