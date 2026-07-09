use crate::api::client::{encode_path_segment, ApiClient};
use crate::api::common::{EmptyBody, MessageResponse};
use crate::api::error::ApiError;

const PREFIX: &str = "/calendar";

impl ApiClient {
    pub async fn calendar_invite_accept(&self, token: &str) -> Result<MessageResponse, ApiError> {
        let token = encode_path_segment(token);
        self.post(
            &format!("{PREFIX}/calendar-invites/{token}/accept"),
            &EmptyBody {},
        )
        .await
    }

    pub async fn calendar_invite_decline(&self, token: &str) -> Result<MessageResponse, ApiError> {
        let token = encode_path_segment(token);
        self.post(
            &format!("{PREFIX}/calendar-invites/{token}/decline"),
            &EmptyBody {},
        )
        .await
    }

    pub async fn event_invite_accept(&self, token: &str) -> Result<MessageResponse, ApiError> {
        let token = encode_path_segment(token);
        self.post(
            &format!("{PREFIX}/event-invites/{token}/accept"),
            &EmptyBody {},
        )
        .await
    }

    pub async fn event_invite_decline(&self, token: &str) -> Result<MessageResponse, ApiError> {
        let token = encode_path_segment(token);
        self.post(
            &format!("{PREFIX}/event-invites/{token}/decline"),
            &EmptyBody {},
        )
            .await
    }
}