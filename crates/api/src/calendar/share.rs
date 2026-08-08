use super::types::{
    CalendarNotificationPreferencesResponse, CreateShareLinkRequest, ShareLinkAnalyticsResponse,
    ShareLinkResponse, ShareTokenViewResponse, UpdateCalendarNotificationPreferencesRequest,
};
use crate::client::{ApiClient, encode_path_segment};
use crate::common::MessageResponse;
use crate::error::ApiError;

const PREFIX: &str = "/calendar";

impl ApiClient {
    /// Public read-only calendar view via share token (no auth).
    pub async fn calendar_by_share_token(
        &self,
        token: &str,
    ) -> Result<ShareTokenViewResponse, ApiError> {
        let token = encode_path_segment(token);
        self.get_no_retry(&format!("{PREFIX}/calendars/share/{token}"))
            .await
    }

    pub async fn calendar_create_share_link(
        &self,
        calendar_id: &str,
        body: &CreateShareLinkRequest,
    ) -> Result<ShareLinkResponse, ApiError> {
        let id = encode_path_segment(calendar_id);
        self.post(&format!("{PREFIX}/calendars/{id}/share-links"), body)
            .await
    }

    pub async fn calendar_share_links(
        &self,
        calendar_id: &str,
    ) -> Result<Vec<ShareLinkResponse>, ApiError> {
        let id = encode_path_segment(calendar_id);
        self.get(&format!("{PREFIX}/calendars/{id}/share-links"))
            .await
    }

    pub async fn calendar_delete_share_link(
        &self,
        calendar_id: &str,
        link_id: &str,
    ) -> Result<MessageResponse, ApiError> {
        let cal = encode_path_segment(calendar_id);
        let link = encode_path_segment(link_id);
        self.delete(&format!("{PREFIX}/calendars/{cal}/share-links/{link}"))
            .await
    }

    /// Revoke every share link on a calendar.
    pub async fn calendar_revoke_all_share_links(
        &self,
        calendar_id: &str,
    ) -> Result<MessageResponse, ApiError> {
        let id = encode_path_segment(calendar_id);
        self.delete(&format!("{PREFIX}/calendars/{id}/share-links"))
            .await
    }

    pub async fn calendar_share_link_analytics(
        &self,
        calendar_id: &str,
    ) -> Result<ShareLinkAnalyticsResponse, ApiError> {
        let id = encode_path_segment(calendar_id);
        self.get(&format!("{PREFIX}/calendars/{id}/share-links/analytics"))
            .await
    }

    pub async fn calendar_notification_preferences(
        &self,
        calendar_id: &str,
    ) -> Result<CalendarNotificationPreferencesResponse, ApiError> {
        let id = encode_path_segment(calendar_id);
        self.get(&format!("{PREFIX}/calendars/{id}/notification-preferences"))
            .await
    }

    pub async fn calendar_update_notification_preferences(
        &self,
        calendar_id: &str,
        body: &UpdateCalendarNotificationPreferencesRequest,
    ) -> Result<CalendarNotificationPreferencesResponse, ApiError> {
        let id = encode_path_segment(calendar_id);
        self.patch(
            &format!("{PREFIX}/calendars/{id}/notification-preferences"),
            body,
        )
        .await
    }
}
