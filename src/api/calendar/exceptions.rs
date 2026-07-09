use super::types::{CreateEventExceptionRequest, EventExceptionResponse};
use crate::api::client::{encode_path_segment, ApiClient};
use crate::api::common::MessageResponse;
use crate::api::error::ApiError;

const PREFIX: &str = "/calendar";

impl ApiClient {
    pub async fn event_exceptions(
        &self,
        event_id: &str,
    ) -> Result<Vec<EventExceptionResponse>, ApiError> {
        let id = encode_path_segment(event_id);
        self.get(&format!("{PREFIX}/events/{id}/exceptions"))
            .await
    }

    pub async fn event_create_exception(
        &self,
        event_id: &str,
        body: &CreateEventExceptionRequest,
    ) -> Result<EventExceptionResponse, ApiError> {
        let id = encode_path_segment(event_id);
        self.post(&format!("{PREFIX}/events/{id}/exceptions"), body)
            .await
    }

    pub async fn event_update_exception(
        &self,
        event_id: &str,
        exception_id: &str,
        body: &CreateEventExceptionRequest,
    ) -> Result<EventExceptionResponse, ApiError> {
        let event = encode_path_segment(event_id);
        let ex = encode_path_segment(exception_id);
        self.put(
            &format!("{PREFIX}/events/{event}/exceptions/{ex}"),
            body,
        )
        .await
    }

    pub async fn event_delete_exception(
        &self,
        event_id: &str,
        exception_id: &str,
    ) -> Result<MessageResponse, ApiError> {
        let event = encode_path_segment(event_id);
        let ex = encode_path_segment(exception_id);
        self.delete(&format!("{PREFIX}/events/{event}/exceptions/{ex}"))
            .await
    }
}