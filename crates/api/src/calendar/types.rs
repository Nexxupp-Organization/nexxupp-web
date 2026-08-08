use serde::{Deserialize, Serialize};
use serde_json::Value;

// ─── Calendars ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateCalendarRequest {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCalendarRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalendarResponse {
    pub id: String,
    pub owner_id: String,
    pub name: String,
    pub color: String,
    #[serde(default)]
    pub description: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub unread_count: i64,
}

// ─── Members ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MemberRole {
    Editor,
    Viewer,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InviteMemberRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    pub role: MemberRole,
    #[serde(default = "default_max_uses")]
    pub max_uses: i32,
    #[serde(default = "default_expires_in_hours")]
    pub expires_in_hours: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemberResponse {
    pub id: String,
    pub user_id: String,
    pub email: String,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub avatar_url: Option<String>,
    pub role: String,
    pub status: String,
    #[serde(default)]
    pub joined_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateMemberRoleRequest {
    pub role: MemberRole,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferOwnershipRequest {
    pub user_id: String,
}

// ─── Share links ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateShareLinkRequest {
    pub permission: MemberRole,
    #[serde(default = "default_max_uses")]
    pub max_uses: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_in_hours: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShareTokenViewResponse {
    pub link: ShareLinkResponse,
    pub calendar: CalendarResponse,
    pub events: Vec<EventResponse>,
    pub permission: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShareLinkResponse {
    pub id: String,
    pub calendar_id: String,
    pub token: String,
    pub permission: String,
    #[serde(default)]
    pub expires_at: Option<String>,
    pub max_uses: i32,
    pub uses: i32,
    pub created_at: String,
    #[serde(default)]
    pub last_accessed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShareLinkAnalyticsResponse {
    pub calendar_id: String,
    pub total_links: usize,
    pub total_uses: i64,
    #[serde(default)]
    pub most_recent_access: Option<String>,
    pub links: Vec<ShareLinkResponse>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalendarNotificationPreferencesResponse {
    pub calendar_id: String,
    pub notifications_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCalendarNotificationPreferencesRequest {
    pub notifications_enabled: bool,
}

// ─── Events ──────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecurrenceFrequency {
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecurrenceRequest {
    pub frequency: RecurrenceFrequency,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub until_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occurrences: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateEventRequest {
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    pub start_at: String,
    pub end_at: String,
    #[serde(default)]
    pub is_all_day: bool,
    /// IANA timezone. When omitted, backend uses the user's account preference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recurrence: Option<RecurrenceRequest>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateEventRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_all_day: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecurrenceResponse {
    pub frequency: String,
    pub interval: i32,
    #[serde(default)]
    pub until_date: Option<String>,
    #[serde(default)]
    pub occurrences: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EventExceptionResponse {
    pub id: String,
    pub event_id: String,
    pub original_start: String,
    #[serde(default)]
    pub start_at: Option<String>,
    #[serde(default)]
    pub end_at: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub location: Option<String>,
    pub is_cancelled: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EventResponse {
    pub id: String,
    pub calendar_id: String,
    pub created_by: String,
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub location: Option<String>,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    pub start_at: String,
    pub end_at: String,
    #[serde(default)]
    pub start_at_local: Option<String>,
    #[serde(default)]
    pub end_at_local: Option<String>,
    pub is_all_day: bool,
    pub timezone: String,
    pub is_recurring: bool,
    #[serde(default)]
    pub recurrence: Option<RecurrenceResponse>,
    #[serde(default)]
    pub exceptions: Option<Vec<EventExceptionResponse>>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuggestAlternativeTimeRequest {
    pub start_at: String,
    pub end_at: String,
    /// IANA timezone. When omitted, backend uses the user's account preference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_event_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuggestAlternativeTimeResponse {
    pub start_at: String,
    pub end_at: String,
    pub start_at_local: String,
    pub end_at_local: String,
    pub timezone: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateEventExceptionRequest {
    pub original_start: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    #[serde(default)]
    pub is_cancelled: bool,
}

// ─── Reminders ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateReminderRequest {
    pub minutes_before: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReminderResponse {
    pub id: String,
    pub event_id: String,
    pub minutes_before: i32,
    pub created_at: String,
    #[serde(default)]
    pub sent_at: Option<String>,
}

// ─── Attendees ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InviteAttendeeRequest {
    pub email: String,
    #[serde(default = "default_max_uses")]
    pub max_uses: i32,
    #[serde(default = "default_expires_in_hours")]
    pub expires_in_hours: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttendeeResponse {
    pub id: String,
    pub event_id: String,
    pub email: String,
    pub status: String,
    #[serde(default)]
    pub responded_at: Option<String>,
}

// ─── Activity ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityResponse {
    pub id: String,
    #[serde(default)]
    pub event_id: Option<String>,
    pub actor_email: String,
    pub action: String,
    pub description: String,
    pub created_at: String,
}

// ─── AI assist ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalendarAiAssistRequest {
    pub message: String,
    /// IANA timezone. When omitted, backend uses the user's account preference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_start: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_end: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalendarAiActionResult {
    pub action_type: String,
    pub success: bool,
    pub message: String,
    #[serde(default)]
    pub data: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalendarAiUserCandidate {
    pub id: String,
    pub username: String,
    #[serde(default)]
    pub avatar_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalendarAiAssistResponse {
    pub reply: String,
    pub intent: String,
    pub actions_executed: Vec<CalendarAiActionResult>,
    #[serde(default)]
    pub user_candidates: Option<Vec<CalendarAiUserCandidate>>,
    pub model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnlineMembersResponse {
    pub calendar_id: String,
    pub user_ids: Vec<String>,
    pub count: usize,
}

// ─── ICS import ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IcsImportResponse {
    pub imported: usize,
}

// ─── WebSocket (for future real-time client) ─────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WsNotification {
    pub notification_type: String,
    pub calendar_id: String,
    #[serde(default)]
    pub event_id: Option<String>,
    pub actor_email: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WsOutboundMessage {
    Notification(WsNotification),
    Ping { timestamp: i64 },
    Error { code: String, message: String },
    OnlineMembers { user_ids: Vec<String> },
    Subscribed { calendar_id: String },
    Typing { user_id: String, active: bool },
}

/// Structured WebSocket message sent from the client (matches backend).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WsInboundMessage {
    Ping,
    Pong {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        timestamp: Option<i64>,
    },
    Subscribe,
    Typing {
        active: bool,
    },
}

fn default_max_uses() -> i32 {
    1
}

fn default_expires_in_hours() -> i64 {
    48
}
