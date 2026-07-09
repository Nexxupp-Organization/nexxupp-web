use super::types::IcsImportResponse;
use crate::api::client::{encode_path_segment, ApiClient};
use crate::api::error::ApiError;

const PREFIX: &str = "/calendar";

impl ApiClient {
    pub async fn calendar_export_ics(&self, calendar_id: &str) -> Result<String, ApiError> {
        let id = encode_path_segment(calendar_id);
        self.get_text(&format!("{PREFIX}/calendars/{id}/export.ics"))
            .await
    }

    pub async fn event_export_ics(&self, event_id: &str) -> Result<String, ApiError> {
        let id = encode_path_segment(event_id);
        self.get_text(&format!("{PREFIX}/events/{id}/export.ics"))
            .await
    }

    /// `POST /calendars/{id}/import` — multipart field name must be `file`.
    pub async fn calendar_import_ics(
        &self,
        calendar_id: &str,
        file: web_sys::File,
    ) -> Result<IcsImportResponse, ApiError> {
        let id = encode_path_segment(calendar_id);
        let form = web_sys::FormData::new()
            .map_err(|e| ApiError::Network(format!("FormData init failed: {e:?}")))?;
        form.append_with_blob("file", &file)
            .map_err(|e| ApiError::Network(format!("FormData append failed: {e:?}")))?;
        self.post_multipart(&format!("{PREFIX}/calendars/{id}/import"), form)
            .await
    }
}

/// Build the WebSocket URL for a calendar room (caller attaches auth cookie on upgrade).
pub fn calendar_ws_url(api_base: &str, calendar_id: &str) -> String {
    let base = api_base.trim_end_matches('/');
    let ws_base = if let Some(rest) = base.strip_prefix("https://") {
        format!("wss://{rest}")
    } else if let Some(rest) = base.strip_prefix("http://") {
        format!("ws://{rest}")
    } else {
        base.to_string()
    };
    let id = encode_path_segment(calendar_id);
    format!("{ws_base}/calendar/calendars/{id}/ws")
}