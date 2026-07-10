use super::types::{
    CreateEventRequest, EventResponse, OnlineMembersResponse, SuggestAlternativeTimeRequest,
    SuggestAlternativeTimeResponse, UpdateEventRequest,
};
use crate::api::client::{encode_path_segment, ApiClient};
use crate::api::common::{EmptyBody, MessageResponse};
use crate::api::error::ApiError;

const PREFIX: &str = "/calendar";

impl ApiClient {
    pub async fn calendar_events(
        &self,
        calendar_id: &str,
        start: &str,
        end: &str,
        search: Option<&str>,
    ) -> Result<Vec<EventResponse>, ApiError> {
        let id = encode_path_segment(calendar_id);
        let start = encode_path_segment(start);
        let end = encode_path_segment(end);
        let mut path = format!("{PREFIX}/calendars/{id}/events?start={start}&end={end}");
        if let Some(q) = search.filter(|s| !s.is_empty()) {
            let q = encode_path_segment(q);
            path.push_str(&format!("&search={q}"));
        }
        self.get(&path).await
    }

    pub async fn calendar_create_event(
        &self,
        calendar_id: &str,
        body: &CreateEventRequest,
    ) -> Result<EventResponse, ApiError> {
        let id = encode_path_segment(calendar_id);
        self.post(&format!("{PREFIX}/calendars/{id}/events"), body)
            .await
    }

    pub async fn calendar_suggest_time(
        &self,
        calendar_id: &str,
        body: &SuggestAlternativeTimeRequest,
    ) -> Result<SuggestAlternativeTimeResponse, ApiError> {
        let id = encode_path_segment(calendar_id);
        self.post(
            &format!("{PREFIX}/calendars/{id}/events/suggest-time"),
            body,
        )
        .await
    }

    pub async fn calendar_online_members(
        &self,
        calendar_id: &str,
    ) -> Result<OnlineMembersResponse, ApiError> {
        let id = encode_path_segment(calendar_id);
        self.get(&format!("{PREFIX}/calendars/{id}/online-members"))
            .await
    }

    pub async fn event_get(&self, event_id: &str) -> Result<EventResponse, ApiError> {
        let id = encode_path_segment(event_id);
        self.get(&format!("{PREFIX}/events/{id}")).await
    }

    pub async fn event_update(
        &self,
        event_id: &str,
        body: &UpdateEventRequest,
    ) -> Result<EventResponse, ApiError> {
        let id = encode_path_segment(event_id);
        self.put(&format!("{PREFIX}/events/{id}"), body).await
    }

    pub async fn event_delete(&self, event_id: &str) -> Result<MessageResponse, ApiError> {
        let id = encode_path_segment(event_id);
        self.delete(&format!("{PREFIX}/events/{id}")).await
    }

    pub async fn event_restore(&self, event_id: &str) -> Result<MessageResponse, ApiError> {
        let id = encode_path_segment(event_id);
        self.post(&format!("{PREFIX}/events/{id}/restore"), &EmptyBody {})
            .await
    }
}