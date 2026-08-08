//! Calendar service — delegates to the HTTP API or the in-memory mock store.

use std::cell::Cell;

use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen_futures::JsFuture;

use super::mock_store::MockStoreHandle;
use crate::api::ApiError;
use crate::api::{
    ActivityResponse, ApiClient, AttendeeResponse, CalendarAiAssistRequest,
    CalendarAiAssistResponse, CalendarResponse, CreateCalendarRequest, CreateEventExceptionRequest,
    CreateEventRequest, CreateReminderRequest, CreateShareLinkRequest, EventExceptionResponse,
    EventResponse, IcsImportResponse, InviteAttendeeRequest, InviteMemberRequest, MemberResponse,
    MessageResponse, OnlineMembersResponse, ReminderResponse, ShareLinkResponse,
    ShareTokenViewResponse, SuggestAlternativeTimeRequest, SuggestAlternativeTimeResponse,
    TransferOwnershipRequest, UpdateCalendarRequest, UpdateEventRequest, UpdateMemberRoleRequest,
    UserSearchResult,
};

#[derive(Clone)]
enum CalendarBackend {
    Live(ApiClient),
    Demo(MockStoreHandle),
}

#[derive(Clone)]
pub struct CalendarService(CalendarBackend);

impl CalendarService {
    pub fn live(api: ApiClient) -> Self {
        Self(CalendarBackend::Live(api))
    }

    pub fn demo() -> Self {
        Self(CalendarBackend::Demo(MockStoreHandle::seeded()))
    }

    pub fn is_demo(&self) -> bool {
        matches!(self.0, CalendarBackend::Demo(_))
    }

    fn api(&self) -> &ApiClient {
        match &self.0 {
            CalendarBackend::Live(api) => api,
            CalendarBackend::Demo(_) => panic!("API client not available in demo mode"),
        }
    }

    fn mock(&self) -> &MockStoreHandle {
        match &self.0 {
            CalendarBackend::Demo(handle) => handle,
            CalendarBackend::Live(_) => panic!("Mock store not available in live mode"),
        }
    }

    async fn read_file_text(file: web_sys::File) -> Result<String, ApiError> {
        use wasm_bindgen::JsCast;

        let promise = js_sys::Promise::new(&mut |resolve, reject| {
            let Ok(reader) = web_sys::FileReader::new() else {
                let _ = reject.call1(
                    &wasm_bindgen::JsValue::NULL,
                    &wasm_bindgen::JsValue::from_str("FileReader unavailable"),
                );
                return;
            };
            let reader_for_load = reader.clone();
            let onload =
                wasm_bindgen::closure::Closure::wrap(Box::new(move |_ev: web_sys::Event| {
                    let result = reader_for_load.result().unwrap_or_default();
                    let _ = resolve.call1(&wasm_bindgen::JsValue::NULL, &result);
                })
                    as Box<dyn FnMut(web_sys::Event)>);
            reader.set_onload(Some(onload.as_ref().unchecked_ref()));
            onload.forget();
            if reader.read_as_text(&file).is_err() {
                let _ = reject.call1(
                    &wasm_bindgen::JsValue::NULL,
                    &wasm_bindgen::JsValue::from_str("Failed to read file"),
                );
            }
        });
        let result = JsFuture::from(promise)
            .await
            .map_err(|e| ApiError::Network(format!("Read failed: {e:?}")))?;
        Ok(js_sys::JsString::from(result).into())
    }

    pub async fn calendar_create(
        &self,
        body: &CreateCalendarRequest,
    ) -> Result<CalendarResponse, ApiError> {
        if self.is_demo() {
            return self.mock().borrow_mut().calendar_create(body);
        }
        self.api().calendar_create(body).await
    }

    pub async fn calendar_list(
        &self,
        search: Option<&str>,
    ) -> Result<Vec<CalendarResponse>, ApiError> {
        if self.is_demo() {
            return self.mock().borrow_mut().calendar_list(search);
        }
        self.api().calendar_list(search).await
    }

    pub async fn calendar_get(&self, id: &str) -> Result<CalendarResponse, ApiError> {
        if self.is_demo() {
            return self.mock().borrow_mut().calendar_get(id);
        }
        self.api().calendar_get(id).await
    }

    pub async fn calendar_update(
        &self,
        id: &str,
        body: &UpdateCalendarRequest,
    ) -> Result<CalendarResponse, ApiError> {
        if self.is_demo() {
            return self.mock().borrow_mut().calendar_update(id, body);
        }
        self.api().calendar_update(id, body).await
    }

    pub async fn calendar_delete(&self, id: &str) -> Result<MessageResponse, ApiError> {
        if self.is_demo() {
            return self.mock().borrow_mut().calendar_delete(id);
        }
        self.api().calendar_delete(id).await
    }

    pub async fn calendar_restore(&self, id: &str) -> Result<MessageResponse, ApiError> {
        if self.is_demo() {
            return self.mock().borrow_mut().calendar_restore(id);
        }
        self.api().calendar_restore(id).await
    }

    pub async fn calendar_mark_seen(&self, id: &str) -> Result<MessageResponse, ApiError> {
        if self.is_demo() {
            return self.mock().borrow_mut().calendar_mark_seen(id);
        }
        self.api().calendar_mark_seen(id).await
    }

    pub async fn calendar_activities(&self, id: &str) -> Result<Vec<ActivityResponse>, ApiError> {
        if self.is_demo() {
            return self.mock().borrow_mut().calendar_activities(id);
        }
        self.api().calendar_activities(id).await
    }

    pub async fn calendar_members(
        &self,
        calendar_id: &str,
    ) -> Result<Vec<MemberResponse>, ApiError> {
        if self.is_demo() {
            return self.mock().borrow_mut().calendar_members(calendar_id);
        }
        self.api().calendar_members(calendar_id).await
    }

    pub async fn calendar_invite_member(
        &self,
        calendar_id: &str,
        body: &InviteMemberRequest,
    ) -> Result<MessageResponse, ApiError> {
        if self.is_demo() {
            return self
                .mock()
                .borrow_mut()
                .calendar_invite_member(calendar_id, body);
        }
        self.api().calendar_invite_member(calendar_id, body).await
    }

    pub async fn calendar_remove_member(
        &self,
        calendar_id: &str,
        member_id: &str,
    ) -> Result<MessageResponse, ApiError> {
        if self.is_demo() {
            return self
                .mock()
                .borrow_mut()
                .calendar_remove_member(calendar_id, member_id);
        }
        self.api()
            .calendar_remove_member(calendar_id, member_id)
            .await
    }

    pub async fn calendar_update_member_role(
        &self,
        calendar_id: &str,
        member_id: &str,
        body: &UpdateMemberRoleRequest,
    ) -> Result<MessageResponse, ApiError> {
        if self.is_demo() {
            return self.mock().borrow_mut().calendar_update_member_role(
                calendar_id,
                member_id,
                body,
            );
        }
        self.api()
            .calendar_update_member_role(calendar_id, member_id, body)
            .await
    }

    pub async fn calendar_transfer_ownership(
        &self,
        calendar_id: &str,
        body: &TransferOwnershipRequest,
    ) -> Result<MessageResponse, ApiError> {
        if self.is_demo() {
            return self
                .mock()
                .borrow_mut()
                .calendar_transfer_ownership(calendar_id, body);
        }
        self.api()
            .calendar_transfer_ownership(calendar_id, body)
            .await
    }

    pub async fn calendar_by_share_token(
        &self,
        token: &str,
    ) -> Result<ShareTokenViewResponse, ApiError> {
        if self.is_demo() {
            return self.mock().borrow_mut().calendar_by_share_token(token);
        }
        self.api().calendar_by_share_token(token).await
    }

    pub async fn calendar_create_share_link(
        &self,
        calendar_id: &str,
        body: &CreateShareLinkRequest,
    ) -> Result<ShareLinkResponse, ApiError> {
        if self.is_demo() {
            return self
                .mock()
                .borrow_mut()
                .calendar_create_share_link(calendar_id, body);
        }
        self.api()
            .calendar_create_share_link(calendar_id, body)
            .await
    }

    pub async fn calendar_share_links(
        &self,
        calendar_id: &str,
    ) -> Result<Vec<ShareLinkResponse>, ApiError> {
        if self.is_demo() {
            return self.mock().borrow_mut().calendar_share_links(calendar_id);
        }
        self.api().calendar_share_links(calendar_id).await
    }

    pub async fn calendar_delete_share_link(
        &self,
        calendar_id: &str,
        link_id: &str,
    ) -> Result<MessageResponse, ApiError> {
        if self.is_demo() {
            return self
                .mock()
                .borrow_mut()
                .calendar_delete_share_link(calendar_id, link_id);
        }
        self.api()
            .calendar_delete_share_link(calendar_id, link_id)
            .await
    }

    pub async fn calendar_revoke_all_share_links(
        &self,
        calendar_id: &str,
    ) -> Result<MessageResponse, ApiError> {
        if self.is_demo() {
            return self
                .mock()
                .borrow_mut()
                .calendar_revoke_all_share_links(calendar_id);
        }
        self.api()
            .calendar_revoke_all_share_links(calendar_id)
            .await
    }

    pub async fn calendar_share_link_analytics(
        &self,
        calendar_id: &str,
    ) -> Result<crate::api::ShareLinkAnalyticsResponse, ApiError> {
        if self.is_demo() {
            return self
                .mock()
                .borrow_mut()
                .calendar_share_link_analytics(calendar_id);
        }
        self.api().calendar_share_link_analytics(calendar_id).await
    }

    pub async fn calendar_notification_preferences(
        &self,
        calendar_id: &str,
    ) -> Result<crate::api::CalendarNotificationPreferencesResponse, ApiError> {
        if self.is_demo() {
            return self
                .mock()
                .borrow_mut()
                .calendar_notification_preferences(calendar_id);
        }
        self.api()
            .calendar_notification_preferences(calendar_id)
            .await
    }

    pub async fn calendar_update_notification_preferences(
        &self,
        calendar_id: &str,
        body: &crate::api::UpdateCalendarNotificationPreferencesRequest,
    ) -> Result<crate::api::CalendarNotificationPreferencesResponse, ApiError> {
        if self.is_demo() {
            return self
                .mock()
                .borrow_mut()
                .calendar_update_notification_preferences(calendar_id, body);
        }
        self.api()
            .calendar_update_notification_preferences(calendar_id, body)
            .await
    }

    pub async fn calendar_events(
        &self,
        calendar_id: &str,
        start: &str,
        end: &str,
        search: Option<&str>,
    ) -> Result<Vec<EventResponse>, ApiError> {
        if self.is_demo() {
            return self
                .mock()
                .borrow_mut()
                .calendar_events(calendar_id, start, end, search);
        }
        self.api()
            .calendar_events(calendar_id, start, end, search)
            .await
    }

    pub async fn calendar_create_event(
        &self,
        calendar_id: &str,
        body: &CreateEventRequest,
    ) -> Result<EventResponse, ApiError> {
        if self.is_demo() {
            return self
                .mock()
                .borrow_mut()
                .calendar_create_event(calendar_id, body);
        }
        self.api().calendar_create_event(calendar_id, body).await
    }

    #[allow(dead_code)] // advanced API; not exposed in product surface yet
    pub async fn calendar_suggest_time(
        &self,
        calendar_id: &str,
        body: &SuggestAlternativeTimeRequest,
    ) -> Result<SuggestAlternativeTimeResponse, ApiError> {
        if self.is_demo() {
            return self
                .mock()
                .borrow_mut()
                .calendar_suggest_time(calendar_id, body);
        }
        self.api().calendar_suggest_time(calendar_id, body).await
    }

    pub async fn calendar_online_members(
        &self,
        calendar_id: &str,
    ) -> Result<OnlineMembersResponse, ApiError> {
        if self.is_demo() {
            return self
                .mock()
                .borrow_mut()
                .calendar_online_members(calendar_id);
        }
        self.api().calendar_online_members(calendar_id).await
    }

    pub async fn event_get(&self, event_id: &str) -> Result<EventResponse, ApiError> {
        if self.is_demo() {
            return self.mock().borrow_mut().event_get(event_id);
        }
        self.api().event_get(event_id).await
    }

    pub async fn event_update(
        &self,
        event_id: &str,
        body: &UpdateEventRequest,
    ) -> Result<EventResponse, ApiError> {
        if self.is_demo() {
            return self.mock().borrow_mut().event_update(event_id, body);
        }
        self.api().event_update(event_id, body).await
    }

    pub async fn event_delete(&self, event_id: &str) -> Result<MessageResponse, ApiError> {
        if self.is_demo() {
            return self.mock().borrow_mut().event_delete(event_id);
        }
        self.api().event_delete(event_id).await
    }

    #[allow(dead_code)] // advanced API; not exposed in product surface yet
    pub async fn event_restore(&self, event_id: &str) -> Result<MessageResponse, ApiError> {
        if self.is_demo() {
            return self.mock().borrow_mut().event_restore(event_id);
        }
        self.api().event_restore(event_id).await
    }

    pub async fn event_attendees(&self, event_id: &str) -> Result<Vec<AttendeeResponse>, ApiError> {
        if self.is_demo() {
            return self.mock().borrow_mut().event_attendees(event_id);
        }
        self.api().event_attendees(event_id).await
    }

    pub async fn event_invite_attendee(
        &self,
        event_id: &str,
        body: &InviteAttendeeRequest,
    ) -> Result<MessageResponse, ApiError> {
        if self.is_demo() {
            return self
                .mock()
                .borrow_mut()
                .event_invite_attendee(event_id, body);
        }
        self.api().event_invite_attendee(event_id, body).await
    }

    pub async fn event_reminders(&self, event_id: &str) -> Result<Vec<ReminderResponse>, ApiError> {
        if self.is_demo() {
            return self.mock().borrow_mut().event_reminders(event_id);
        }
        self.api().event_reminders(event_id).await
    }

    pub async fn event_create_reminder(
        &self,
        event_id: &str,
        body: &CreateReminderRequest,
    ) -> Result<ReminderResponse, ApiError> {
        if self.is_demo() {
            return self
                .mock()
                .borrow_mut()
                .event_create_reminder(event_id, body);
        }
        self.api().event_create_reminder(event_id, body).await
    }

    pub async fn reminder_delete(&self, reminder_id: &str) -> Result<MessageResponse, ApiError> {
        if self.is_demo() {
            return self.mock().borrow_mut().reminder_delete(reminder_id);
        }
        self.api().reminder_delete(reminder_id).await
    }

    pub async fn event_exceptions(
        &self,
        event_id: &str,
    ) -> Result<Vec<EventExceptionResponse>, ApiError> {
        if self.is_demo() {
            return self.mock().borrow_mut().event_exceptions(event_id);
        }
        self.api().event_exceptions(event_id).await
    }

    pub async fn event_create_exception(
        &self,
        event_id: &str,
        body: &CreateEventExceptionRequest,
    ) -> Result<EventExceptionResponse, ApiError> {
        if self.is_demo() {
            return self
                .mock()
                .borrow_mut()
                .event_create_exception(event_id, body);
        }
        self.api().event_create_exception(event_id, body).await
    }

    pub async fn event_delete_exception(
        &self,
        event_id: &str,
        exception_id: &str,
    ) -> Result<MessageResponse, ApiError> {
        if self.is_demo() {
            return self
                .mock()
                .borrow_mut()
                .event_delete_exception(event_id, exception_id);
        }
        self.api()
            .event_delete_exception(event_id, exception_id)
            .await
    }

    pub async fn calendar_export_ics(&self, calendar_id: &str) -> Result<String, ApiError> {
        if self.is_demo() {
            return self.mock().borrow_mut().calendar_export_ics(calendar_id);
        }
        self.api().calendar_export_ics(calendar_id).await
    }

    pub async fn event_export_ics(&self, event_id: &str) -> Result<String, ApiError> {
        if self.is_demo() {
            return self.mock().borrow_mut().event_export_ics(event_id);
        }
        self.api().event_export_ics(event_id).await
    }

    pub async fn calendar_import_ics(
        &self,
        calendar_id: &str,
        file: web_sys::File,
    ) -> Result<IcsImportResponse, ApiError> {
        if self.is_demo() {
            let text = Self::read_file_text(file).await?;
            return self
                .mock()
                .borrow_mut()
                .calendar_import_ics(calendar_id, &text);
        }
        self.api().calendar_import_ics(calendar_id, file).await
    }

    pub async fn calendar_ai_assist(
        &self,
        calendar_id: &str,
        body: &CalendarAiAssistRequest,
    ) -> Result<CalendarAiAssistResponse, ApiError> {
        if self.is_demo() {
            return self
                .mock()
                .borrow_mut()
                .calendar_ai_assist(calendar_id, body);
        }
        self.api().calendar_ai_assist(calendar_id, body).await
    }

    pub async fn calendar_invite_accept(&self, token: &str) -> Result<MessageResponse, ApiError> {
        if self.is_demo() {
            return self.mock().borrow_mut().calendar_invite_accept(token);
        }
        self.api().calendar_invite_accept(token).await
    }

    pub async fn calendar_invite_decline(&self, token: &str) -> Result<MessageResponse, ApiError> {
        if self.is_demo() {
            return self.mock().borrow_mut().calendar_invite_decline(token);
        }
        self.api().calendar_invite_decline(token).await
    }

    pub async fn event_invite_accept(&self, token: &str) -> Result<MessageResponse, ApiError> {
        if self.is_demo() {
            return self.mock().borrow_mut().event_invite_accept(token);
        }
        self.api().event_invite_accept(token).await
    }

    pub async fn event_invite_decline(&self, token: &str) -> Result<MessageResponse, ApiError> {
        if self.is_demo() {
            return self.mock().borrow_mut().event_invite_decline(token);
        }
        self.api().event_invite_decline(token).await
    }

    pub async fn users_search(&self, query: &str) -> Result<Vec<UserSearchResult>, ApiError> {
        if self.is_demo() {
            let q = query.trim().to_lowercase();
            if q.is_empty() {
                return Ok(Vec::new());
            }
            return Ok(vec![UserSearchResult {
                id: "demo-user".to_string(),
                username: if q.starts_with('@') {
                    q.trim_start_matches('@').to_string()
                } else {
                    q
                },
                avatar_url: None,
            }]);
        }
        self.api().users_search(query).await
    }
}

thread_local! {
    static DEMO_SERVICE: std::cell::RefCell<Option<CalendarService>> = const { std::cell::RefCell::new(None) };
}

fn demo_service() -> CalendarService {
    DEMO_SERVICE.with(|cell| {
        let mut slot = cell.borrow_mut();
        if slot.is_none() {
            *slot = Some(CalendarService::demo());
        }
        slot.as_ref().expect("demo service").clone()
    })
}

thread_local! {
    static CALENDAR_SERVICE_CTX: Cell<Option<CalendarServiceCtx>> = const { Cell::new(None) };
}

/// Resolved calendar service for the current page mode (live API vs demo mock).
#[derive(Clone, Copy)]
pub struct CalendarServiceCtx {
    is_demo: Memo<bool>,
    api: StoredValue<ApiClient>,
}

fn calendar_service_ctx() -> Option<CalendarServiceCtx> {
    use_context::<CalendarServiceCtx>().or_else(|| CALENDAR_SERVICE_CTX.with(|slot| slot.get()))
}

impl CalendarServiceCtx {
    pub fn provide(api: ApiClient, is_demo: Memo<bool>) -> Self {
        let ctx = Self {
            is_demo,
            api: StoredValue::new(api),
        };
        provide_context(ctx);
        CALENDAR_SERVICE_CTX.with(|slot| slot.set(Some(ctx)));
        ctx
    }

    pub fn get(&self) -> CalendarService {
        if self.is_demo.get() {
            demo_service()
        } else {
            let api = self.api.get_value();
            let api = crate::oauth::load_tokens()
                .map(|t| api.with_bearer_token(t.access_token))
                .unwrap_or(api);
            CalendarService::live(api)
        }
    }
}

/// Run a calendar operation on the local executor with the correct backend.
pub fn spawn_calendar<F, Fut>(f: F)
where
    F: FnOnce(CalendarService) -> Fut + 'static,
    Fut: std::future::Future<Output = ()> + 'static,
{
    let Some(ctx) = calendar_service_ctx() else {
        leptos::logging::error!("spawn_calendar: CalendarServiceCtx not initialized");
        return;
    };
    let svc = ctx.get();
    spawn_local(async move {
        f(svc).await;
    });
}
