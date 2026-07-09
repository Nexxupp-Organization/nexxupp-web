use super::types::{CreateReminderRequest, ReminderResponse};
use crate::api::client::{encode_path_segment, ApiClient};
use crate::api::common::MessageResponse;
use crate::api::error::ApiError;

const PREFIX: &str = "/calendar";

impl ApiClient {
    pub async fn event_reminders(
        &self,
        event_id: &str,
    ) -> Result<Vec<ReminderResponse>, ApiError> {
        let id = encode_path_segment(event_id);
        self.get(&format!("{PREFIX}/events/{id}/reminders")).await
    }

    pub async fn event_create_reminder(
        &self,
        event_id: &str,
        body: &CreateReminderRequest,
    ) -> Result<ReminderResponse, ApiError> {
        let id = encode_path_segment(event_id);
        self.post(&format!("{PREFIX}/events/{id}/reminders"), body)
            .await
    }

    pub async fn reminder_delete(&self, reminder_id: &str) -> Result<MessageResponse, ApiError> {
        let id = encode_path_segment(reminder_id);
        self.delete(&format!("{PREFIX}/reminders/{id}")).await
    }
}