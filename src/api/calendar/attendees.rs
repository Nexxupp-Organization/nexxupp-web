use super::types::{AttendeeResponse, InviteAttendeeRequest};
use crate::api::client::{encode_path_segment, ApiClient};
use crate::api::common::MessageResponse;
use crate::api::error::ApiError;

const PREFIX: &str = "/calendar";

impl ApiClient {
    pub async fn event_attendees(&self, event_id: &str) -> Result<Vec<AttendeeResponse>, ApiError> {
        let id = encode_path_segment(event_id);
        self.get(&format!("{PREFIX}/events/{id}/attendees")).await
    }

    pub async fn event_invite_attendee(
        &self,
        event_id: &str,
        body: &InviteAttendeeRequest,
    ) -> Result<MessageResponse, ApiError> {
        let id = encode_path_segment(event_id);
        self.post(&format!("{PREFIX}/events/{id}/attendees"), body)
            .await
    }
}