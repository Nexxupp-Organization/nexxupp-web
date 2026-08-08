use super::types::IcsImportResponse;
use crate::client::{ApiClient, encode_path_segment};
use crate::error::ApiError;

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
        self.post_multipart_file(&format!("{PREFIX}/calendars/{id}/import"), "file", file)
            .await
    }
}

/// Build the WebSocket URL for a calendar room (no query auth).
pub fn calendar_ws_url(api_base: &str, calendar_id: &str) -> String {
    calendar_ws_url_with_ticket(api_base, calendar_id, None)
}

/// Preferred SPA path: short-lived `?ticket=` from `POST /me/ws-ticket`.
pub fn calendar_ws_url_with_ticket(
    api_base: &str,
    calendar_id: &str,
    ticket: Option<&str>,
) -> String {
    let mut url = calendar_ws_base(api_base, calendar_id);
    if let Some(ticket) = ticket.filter(|t| !t.is_empty()) {
        let q = js_sys::encode_uri_component(ticket);
        url.push_str(&format!("?ticket={q}"));
    }
    url
}

/// Legacy: long-lived JWT in `?access_token=` (prefer tickets).
pub fn calendar_ws_url_with_token(
    api_base: &str,
    calendar_id: &str,
    access_token: Option<&str>,
) -> String {
    let mut url = calendar_ws_base(api_base, calendar_id);
    if let Some(token) = access_token.filter(|t| !t.is_empty()) {
        let q = js_sys::encode_uri_component(token);
        url.push_str(&format!("?access_token={q}"));
    }
    url
}

fn calendar_ws_base(api_base: &str, calendar_id: &str) -> String {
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
