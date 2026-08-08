//! In-memory calendar store for frontend-only demo mode (`?mock=1`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use chrono::{Duration, NaiveDate, Utc};
use serde_json::json;

use super::time::{default_event_range, format_naive, monday_of, parse_naive, today_naive};
use crate::api::ApiError;
use crate::api::{
    ActivityResponse, AttendeeResponse, CalendarAiActionResult, CalendarAiAssistRequest,
    CalendarAiAssistResponse, CalendarResponse, CreateCalendarRequest, CreateEventExceptionRequest,
    CreateEventRequest, CreateReminderRequest, CreateShareLinkRequest, EventExceptionResponse,
    EventResponse, IcsImportResponse, InviteAttendeeRequest, InviteMemberRequest, MemberResponse,
    MemberRole, MessageResponse, OnlineMembersResponse, RecurrenceFrequency, RecurrenceRequest,
    RecurrenceResponse, ReminderResponse, ShareLinkResponse, ShareTokenViewResponse,
    SuggestAlternativeTimeRequest, SuggestAlternativeTimeResponse, TransferOwnershipRequest,
    UpdateCalendarRequest, UpdateEventRequest, UpdateMemberRoleRequest,
};

const DEMO_OWNER_ID: &str = "user-demo";
const DEMO_OWNER_EMAIL: &str = "you@demo.local";

#[derive(Clone)]
pub struct MockStoreHandle(Rc<RefCell<MockStore>>);

impl MockStoreHandle {
    pub fn seeded() -> Self {
        Self(Rc::new(RefCell::new(MockStore::seeded())))
    }

    pub fn borrow_mut(&self) -> std::cell::RefMut<'_, MockStore> {
        self.0.borrow_mut()
    }
}

pub struct MockStore {
    seq: u64,
    owner_id: String,
    owner_email: String,
    calendars: Vec<CalendarResponse>,
    deleted_calendars: Vec<CalendarResponse>,
    events: Vec<EventResponse>,
    deleted_events: Vec<EventResponse>,
    members: HashMap<String, Vec<MemberResponse>>,
    share_links: HashMap<String, Vec<ShareLinkResponse>>,
    attendees: HashMap<String, Vec<AttendeeResponse>>,
    reminders: HashMap<String, Vec<ReminderResponse>>,
    exceptions: HashMap<String, Vec<EventExceptionResponse>>,
    activities: Vec<ActivityResponse>,
    calendar_invites: HashMap<String, String>,
    event_invites: HashMap<String, String>,
    attendee_invite_emails: HashMap<String, String>,
}

impl MockStore {
    fn seeded() -> Self {
        let mut store = Self::empty();
        let week = monday_of(today_naive());
        let (evt_start, evt_end) = default_event_range(week);
        let standup_start = week.and_hms_opt(10, 0, 0).unwrap();
        let standup_end = standup_start + Duration::hours(1);

        let work_id = store.next_id("cal");
        store.calendars.push(CalendarResponse {
            id: work_id.clone(),
            owner_id: DEMO_OWNER_ID.to_string(),
            name: "Work".to_string(),
            color: "#a8a29e".to_string(),
            description: Some("Team schedule (demo)".to_string()),
            created_at: store.now_iso(),
            updated_at: store.now_iso(),
            unread_count: 2,
        });

        let personal_id = store.next_id("cal");
        store.calendars.push(CalendarResponse {
            id: personal_id.clone(),
            owner_id: DEMO_OWNER_ID.to_string(),
            name: "Personal".to_string(),
            color: "#a8c8e8".to_string(),
            description: None,
            created_at: store.now_iso(),
            updated_at: store.now_iso(),
            unread_count: 0,
        });

        let owner_mem_id = store.next_id("mem");
        let owner_joined = store.now_iso();
        let owner_member = MemberResponse {
            id: owner_mem_id,
            user_id: DEMO_OWNER_ID.to_string(),
            email: DEMO_OWNER_EMAIL.to_string(),
            username: Some("demo".to_string()),
            avatar_url: None,
            role: "owner".to_string(),
            status: "active".to_string(),
            joined_at: Some(owner_joined),
        };
        store
            .members
            .insert(work_id.clone(), vec![owner_member.clone()]);
        store
            .members
            .insert(personal_id.clone(), vec![owner_member]);

        let focus_id = store.insert_event(
            &work_id,
            CreateEventRequest {
                title: "Focus block".to_string(),
                description: Some("Deep work".to_string()),
                location: None,
                color: Some("#a8a29e".to_string()),
                notes: None,
                start_at: format_naive(evt_start),
                end_at: format_naive(evt_end),
                is_all_day: false,
                timezone: Some("UTC".to_string()),
                recurrence: None,
            },
        );

        store.insert_event(
            &work_id,
            CreateEventRequest {
                title: "Team standup".to_string(),
                description: None,
                location: Some("Zoom".to_string()),
                color: None,
                notes: None,
                start_at: format_naive(standup_start),
                end_at: format_naive(standup_end),
                is_all_day: false,
                timezone: Some("UTC".to_string()),
                recurrence: Some(RecurrenceRequest {
                    frequency: RecurrenceFrequency::Weekly,
                    interval: Some(1),
                    until_date: None,
                    occurrences: None,
                }),
            },
        );

        store.insert_event(
            &personal_id,
            CreateEventRequest {
                title: "Gym".to_string(),
                description: None,
                location: None,
                color: Some("#a8c8e8".to_string()),
                notes: None,
                start_at: format_naive((week + Duration::days(2)).and_hms_opt(18, 0, 0).unwrap()),
                end_at: format_naive((week + Duration::days(2)).and_hms_opt(19, 0, 0).unwrap()),
                is_all_day: false,
                timezone: Some("UTC".to_string()),
                recurrence: None,
            },
        );

        let att_id = store.next_id("att");
        let att_responded = store.now_iso();
        store.attendees.insert(
            focus_id.clone(),
            vec![AttendeeResponse {
                id: att_id,
                event_id: focus_id.clone(),
                email: "alex@demo.local".to_string(),
                status: "accepted".to_string(),
                responded_at: Some(att_responded),
            }],
        );
        let rem_id = store.next_id("rem");
        let rem_created = store.now_iso();
        store.reminders.insert(
            focus_id,
            vec![ReminderResponse {
                id: rem_id,
                event_id: store.events[0].id.clone(),
                minutes_before: 15,
                created_at: rem_created,
                sent_at: None,
            }],
        );

        let share = ShareLinkResponse {
            id: store.next_id("share"),
            calendar_id: work_id.clone(),
            token: "demo-share-token".to_string(),
            permission: "viewer".to_string(),
            expires_at: None,
            max_uses: 10,
            uses: 0,
            created_at: store.now_iso(),
            last_accessed_at: None,
        };
        store.share_links.insert(work_id, vec![share]);

        let work_cal_id = store.calendars[0].id.clone();
        store.push_activity(
            Some(&work_cal_id),
            None,
            "calendar.created",
            "Created calendar Work",
        );
        store
            .calendar_invites
            .insert("demo-cal-invite".to_string(), personal_id);
        store
            .event_invites
            .insert("demo-evt-invite".to_string(), store.events[1].id.clone());
        store.attendee_invite_emails.insert(
            "demo-evt-invite".to_string(),
            "guest@demo.local".to_string(),
        );

        store
    }

    fn empty() -> Self {
        Self {
            seq: 0,
            owner_id: DEMO_OWNER_ID.to_string(),
            owner_email: DEMO_OWNER_EMAIL.to_string(),
            calendars: Vec::new(),
            deleted_calendars: Vec::new(),
            events: Vec::new(),
            deleted_events: Vec::new(),
            members: HashMap::new(),
            share_links: HashMap::new(),
            attendees: HashMap::new(),
            reminders: HashMap::new(),
            exceptions: HashMap::new(),
            activities: Vec::new(),
            calendar_invites: HashMap::new(),
            event_invites: HashMap::new(),
            attendee_invite_emails: HashMap::new(),
        }
    }

    fn next_id(&mut self, prefix: &str) -> String {
        self.seq += 1;
        format!("{prefix}-{}", self.seq)
    }

    fn now_iso(&self) -> String {
        Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
    }

    fn not_found(msg: impl Into<String>) -> ApiError {
        ApiError::Api {
            status: 404,
            message: msg.into(),
        }
    }

    #[allow(dead_code)]
    fn bad_request(msg: impl Into<String>) -> ApiError {
        ApiError::Api {
            status: 400,
            message: msg.into(),
        }
    }

    fn push_activity(
        &mut self,
        calendar_id: Option<&str>,
        event_id: Option<&str>,
        action: &str,
        description: &str,
    ) {
        let act_id = self.next_id("act");
        let created_at = self.now_iso();
        self.activities.push(ActivityResponse {
            id: act_id,
            event_id: event_id.map(str::to_string),
            actor_email: self.owner_email.clone(),
            action: action.to_string(),
            description: description.to_string(),
            created_at,
        });
        if let Some(cal_id) = calendar_id
            && let Some(cal) = self.calendars.iter_mut().find(|c| c.id == cal_id)
        {
            cal.unread_count += 1;
        }
    }

    fn calendar_index(&self, id: &str) -> Option<usize> {
        self.calendars.iter().position(|c| c.id == id)
    }

    fn event_index(&self, id: &str) -> Option<usize> {
        self.events.iter().position(|e| e.id == id)
    }

    fn insert_event(&mut self, calendar_id: &str, body: CreateEventRequest) -> String {
        let id = self.next_id("evt");
        let now = self.now_iso();
        let is_recurring = body.recurrence.is_some();
        let recurrence = body.recurrence.as_ref().map(|r| RecurrenceResponse {
            frequency: match r.frequency {
                RecurrenceFrequency::Daily => "daily",
                RecurrenceFrequency::Weekly => "weekly",
                RecurrenceFrequency::Monthly => "monthly",
                RecurrenceFrequency::Yearly => "yearly",
            }
            .to_string(),
            interval: r.interval.unwrap_or(1),
            until_date: r.until_date.clone(),
            occurrences: r.occurrences,
        });
        self.events.push(EventResponse {
            id: id.clone(),
            calendar_id: calendar_id.to_string(),
            created_by: self.owner_id.clone(),
            title: body.title.clone(),
            description: body.description.clone(),
            location: body.location.clone(),
            color: body.color.clone(),
            notes: body.notes,
            start_at: body.start_at.clone(),
            end_at: body.end_at.clone(),
            start_at_local: Some(body.start_at.clone()),
            end_at_local: Some(body.end_at.clone()),
            is_all_day: body.is_all_day,
            timezone: body.timezone.clone().unwrap_or_else(|| "UTC".to_string()),
            is_recurring,
            recurrence,
            exceptions: None,
            created_at: now.clone(),
            updated_at: now,
        });
        self.push_activity(
            Some(calendar_id),
            Some(&id),
            "event.created",
            &format!("Created event {}", body.title),
        );
        id
    }

    fn event_overlaps_range(event: &EventResponse, start: &str, end: &str) -> bool {
        let Some(es) = parse_naive(&event.start_at) else {
            return true;
        };
        let Some(ee) = parse_naive(&event.end_at) else {
            return true;
        };
        let Some(rs) = parse_naive(start) else {
            return true;
        };
        let Some(re) = parse_naive(end) else {
            return true;
        };
        es < re && ee > rs
    }

    fn matches_search(haystack: &str, query: &str) -> bool {
        haystack.to_lowercase().contains(&query.to_lowercase())
    }

    // ─── Public API (mirrors ApiClient calendar methods) ─────────────────────

    pub fn calendar_create(
        &mut self,
        body: &CreateCalendarRequest,
    ) -> Result<CalendarResponse, ApiError> {
        let id = self.next_id("cal");
        let now = self.now_iso();
        let cal = CalendarResponse {
            id: id.clone(),
            owner_id: self.owner_id.clone(),
            name: body.name.clone(),
            color: body.color.clone().unwrap_or_else(|| "#a8a29e".to_string()),
            description: body.description.clone(),
            created_at: now.clone(),
            updated_at: now,
            unread_count: 0,
        };
        let mem_id = self.next_id("mem");
        let joined = self.now_iso();
        self.members.insert(
            id.clone(),
            vec![MemberResponse {
                id: mem_id,
                user_id: self.owner_id.clone(),
                email: self.owner_email.clone(),
                username: Some("demo".to_string()),
                avatar_url: None,
                role: "owner".to_string(),
                status: "active".to_string(),
                joined_at: Some(joined),
            }],
        );
        let cal_name = cal.name.clone();
        self.push_activity(
            Some(&id),
            None,
            "calendar.created",
            &format!("Created {cal_name}"),
        );
        self.calendars.push(cal.clone());
        Ok(cal)
    }

    pub fn calendar_list(&self, search: Option<&str>) -> Result<Vec<CalendarResponse>, ApiError> {
        let list: Vec<_> = match search.filter(|s| !s.is_empty()) {
            Some(q) => self
                .calendars
                .iter()
                .filter(|c| {
                    Self::matches_search(&c.name, q)
                        || c.description
                            .as_deref()
                            .is_some_and(|d| Self::matches_search(d, q))
                })
                .cloned()
                .collect(),
            None => self.calendars.clone(),
        };
        Ok(list)
    }

    pub fn calendar_get(&self, id: &str) -> Result<CalendarResponse, ApiError> {
        self.calendars
            .iter()
            .find(|c| c.id == id)
            .cloned()
            .ok_or_else(|| Self::not_found("Calendar not found"))
    }

    pub fn calendar_update(
        &mut self,
        id: &str,
        body: &UpdateCalendarRequest,
    ) -> Result<CalendarResponse, ApiError> {
        let idx = self
            .calendar_index(id)
            .ok_or_else(|| Self::not_found("Calendar not found"))?;
        let updated_at = self.now_iso();
        let cal = &mut self.calendars[idx];
        if let Some(name) = &body.name {
            cal.name = name.clone();
        }
        if let Some(color) = &body.color {
            cal.color = color.clone();
        }
        if body.description.is_some() {
            cal.description = body.description.clone();
        }
        cal.updated_at = updated_at;
        let cal_name = cal.name.clone();
        let cal_clone = cal.clone();
        self.push_activity(
            Some(id),
            None,
            "calendar.updated",
            &format!("Updated {cal_name}"),
        );
        Ok(cal_clone)
    }

    pub fn calendar_delete(&mut self, id: &str) -> Result<MessageResponse, ApiError> {
        let idx = self
            .calendar_index(id)
            .ok_or_else(|| Self::not_found("Calendar not found"))?;
        let cal = self.calendars.remove(idx);
        self.deleted_calendars.push(cal);
        Ok(MessageResponse {
            message: "Calendar deleted".to_string(),
        })
    }

    pub fn calendar_restore(&mut self, id: &str) -> Result<MessageResponse, ApiError> {
        let idx = self
            .deleted_calendars
            .iter()
            .position(|c| c.id == id)
            .ok_or_else(|| Self::not_found("Deleted calendar not found"))?;
        let cal = self.deleted_calendars.remove(idx);
        self.calendars.push(cal);
        Ok(MessageResponse {
            message: "Calendar restored".to_string(),
        })
    }

    pub fn calendar_mark_seen(&mut self, id: &str) -> Result<MessageResponse, ApiError> {
        let idx = self
            .calendar_index(id)
            .ok_or_else(|| Self::not_found("Calendar not found"))?;
        self.calendars[idx].unread_count = 0;
        Ok(MessageResponse {
            message: "Marked as seen".to_string(),
        })
    }

    pub fn calendar_activities(&self, id: &str) -> Result<Vec<ActivityResponse>, ApiError> {
        if self.calendar_index(id).is_none() {
            return Err(Self::not_found("Calendar not found"));
        }
        Ok(self
            .activities
            .iter()
            .filter(|a| {
                a.event_id
                    .as_deref()
                    .and_then(|eid| self.events.iter().find(|e| e.id == eid))
                    .map(|e| e.calendar_id == id)
                    .unwrap_or(true)
            })
            .cloned()
            .collect())
    }

    pub fn calendar_members(&self, calendar_id: &str) -> Result<Vec<MemberResponse>, ApiError> {
        if self.calendar_index(calendar_id).is_none() {
            return Err(Self::not_found("Calendar not found"));
        }
        Ok(self.members.get(calendar_id).cloned().unwrap_or_default())
    }

    pub fn calendar_invite_member(
        &mut self,
        calendar_id: &str,
        body: &InviteMemberRequest,
    ) -> Result<MessageResponse, ApiError> {
        if self.calendar_index(calendar_id).is_none() {
            return Err(Self::not_found("Calendar not found"));
        }
        let email = body
            .email
            .clone()
            .or_else(|| body.username.as_ref().map(|u| format!("{u}@demo.local")))
            .unwrap_or_else(|| "invitee@demo.local".to_string());
        let token = self.next_id("cal-inv");
        self.calendar_invites
            .insert(token.clone(), calendar_id.to_string());
        let role = match body.role {
            MemberRole::Editor => "editor",
            MemberRole::Viewer => "viewer",
        };
        Ok(MessageResponse {
            message: format!("Invite sent to {email} ({role}). Token: {token}"),
        })
    }

    pub fn calendar_remove_member(
        &mut self,
        calendar_id: &str,
        user_id: &str,
    ) -> Result<MessageResponse, ApiError> {
        let members = self
            .members
            .get_mut(calendar_id)
            .ok_or_else(|| Self::not_found("Calendar not found"))?;
        let before = members.len();
        members.retain(|m| m.user_id != user_id);
        if members.len() == before {
            return Err(Self::not_found("Member not found"));
        }
        Ok(MessageResponse {
            message: "Member removed".to_string(),
        })
    }

    pub fn calendar_update_member_role(
        &mut self,
        calendar_id: &str,
        user_id: &str,
        body: &UpdateMemberRoleRequest,
    ) -> Result<MessageResponse, ApiError> {
        let members = self
            .members
            .get_mut(calendar_id)
            .ok_or_else(|| Self::not_found("Calendar not found"))?;
        let member = members
            .iter_mut()
            .find(|m| m.user_id == user_id)
            .ok_or_else(|| Self::not_found("Member not found"))?;
        member.role = match body.role {
            MemberRole::Editor => "editor".to_string(),
            MemberRole::Viewer => "viewer".to_string(),
        };
        Ok(MessageResponse {
            message: "Role updated".to_string(),
        })
    }

    pub fn calendar_transfer_ownership(
        &mut self,
        calendar_id: &str,
        body: &TransferOwnershipRequest,
    ) -> Result<MessageResponse, ApiError> {
        let idx = self
            .calendar_index(calendar_id)
            .ok_or_else(|| Self::not_found("Calendar not found"))?;
        self.calendars[idx].owner_id = body.user_id.clone();
        if let Some(members) = self.members.get_mut(calendar_id) {
            for m in members.iter_mut() {
                if m.user_id == body.user_id {
                    m.role = "owner".to_string();
                } else if m.role == "owner" {
                    m.role = "editor".to_string();
                }
            }
        }
        Ok(MessageResponse {
            message: "Ownership transferred".to_string(),
        })
    }

    pub fn calendar_create_share_link(
        &mut self,
        calendar_id: &str,
        body: &CreateShareLinkRequest,
    ) -> Result<ShareLinkResponse, ApiError> {
        if self.calendar_index(calendar_id).is_none() {
            return Err(Self::not_found("Calendar not found"));
        }
        let link = ShareLinkResponse {
            id: self.next_id("share"),
            calendar_id: calendar_id.to_string(),
            token: self.next_id("tok"),
            permission: match body.permission {
                MemberRole::Editor => "editor".to_string(),
                MemberRole::Viewer => "viewer".to_string(),
            },
            expires_at: None,
            max_uses: body.max_uses,
            uses: 0,
            created_at: self.now_iso(),
            last_accessed_at: None,
        };
        self.share_links
            .entry(calendar_id.to_string())
            .or_default()
            .push(link.clone());
        Ok(link)
    }

    pub fn calendar_share_links(
        &self,
        calendar_id: &str,
    ) -> Result<Vec<ShareLinkResponse>, ApiError> {
        if self.calendar_index(calendar_id).is_none() {
            return Err(Self::not_found("Calendar not found"));
        }
        Ok(self
            .share_links
            .get(calendar_id)
            .cloned()
            .unwrap_or_default())
    }

    pub fn calendar_revoke_all_share_links(
        &mut self,
        calendar_id: &str,
    ) -> Result<MessageResponse, ApiError> {
        if self.calendar_index(calendar_id).is_none() {
            return Err(Self::not_found("Calendar not found"));
        }
        self.share_links.remove(calendar_id);
        Ok(MessageResponse {
            message: "All share links revoked".to_string(),
        })
    }

    pub fn calendar_share_link_analytics(
        &self,
        calendar_id: &str,
    ) -> Result<crate::api::ShareLinkAnalyticsResponse, ApiError> {
        if self.calendar_index(calendar_id).is_none() {
            return Err(Self::not_found("Calendar not found"));
        }
        let links = self
            .share_links
            .get(calendar_id)
            .cloned()
            .unwrap_or_default();
        let total_uses = links.iter().map(|l| i64::from(l.uses)).sum();
        let most_recent_access = links
            .iter()
            .filter_map(|l| l.last_accessed_at.clone())
            .max();
        Ok(crate::api::ShareLinkAnalyticsResponse {
            calendar_id: calendar_id.to_string(),
            total_links: links.len(),
            total_uses,
            most_recent_access,
            links,
        })
    }

    pub fn calendar_notification_preferences(
        &self,
        calendar_id: &str,
    ) -> Result<crate::api::CalendarNotificationPreferencesResponse, ApiError> {
        if self.calendar_index(calendar_id).is_none() {
            return Err(Self::not_found("Calendar not found"));
        }
        Ok(crate::api::CalendarNotificationPreferencesResponse {
            calendar_id: calendar_id.to_string(),
            notifications_enabled: true,
        })
    }

    pub fn calendar_update_notification_preferences(
        &self,
        calendar_id: &str,
        body: &crate::api::UpdateCalendarNotificationPreferencesRequest,
    ) -> Result<crate::api::CalendarNotificationPreferencesResponse, ApiError> {
        if self.calendar_index(calendar_id).is_none() {
            return Err(Self::not_found("Calendar not found"));
        }
        Ok(crate::api::CalendarNotificationPreferencesResponse {
            calendar_id: calendar_id.to_string(),
            notifications_enabled: body.notifications_enabled,
        })
    }

    pub fn calendar_delete_share_link(
        &mut self,
        calendar_id: &str,
        link_id: &str,
    ) -> Result<MessageResponse, ApiError> {
        let links = self
            .share_links
            .get_mut(calendar_id)
            .ok_or_else(|| Self::not_found("Calendar not found"))?;
        let before = links.len();
        links.retain(|l| l.id != link_id);
        if links.len() == before {
            return Err(Self::not_found("Share link not found"));
        }
        Ok(MessageResponse {
            message: "Share link revoked".to_string(),
        })
    }

    pub fn calendar_by_share_token(
        &mut self,
        token: &str,
    ) -> Result<ShareTokenViewResponse, ApiError> {
        let (calendar_id, permission, link) = self
            .share_links
            .iter()
            .flat_map(|(cal_id, links)| links.iter().map(move |l| (cal_id.as_str(), l)))
            .find(|(_, l)| l.token == token)
            .map(|(cal_id, l)| (cal_id.to_string(), l.permission.clone(), l.clone()))
            .ok_or_else(|| Self::not_found("Share token not found"))?;

        if let Some(links) = self.share_links.get_mut(&calendar_id)
            && let Some(l) = links.iter_mut().find(|l| l.token == token)
        {
            l.uses += 1;
        }

        let calendar = self.calendar_get(&calendar_id)?;
        let events: Vec<_> = self
            .events
            .iter()
            .filter(|e| e.calendar_id == calendar_id)
            .cloned()
            .collect();
        Ok(ShareTokenViewResponse {
            link,
            calendar,
            events,
            permission,
        })
    }

    pub fn calendar_events(
        &self,
        calendar_id: &str,
        start: &str,
        end: &str,
        search: Option<&str>,
    ) -> Result<Vec<EventResponse>, ApiError> {
        if self.calendar_index(calendar_id).is_none() {
            return Err(Self::not_found("Calendar not found"));
        }
        let mut list: Vec<_> = self
            .events
            .iter()
            .filter(|e| e.calendar_id == calendar_id)
            .filter(|e| Self::event_overlaps_range(e, start, end))
            .cloned()
            .collect();
        if let Some(q) = search.filter(|s| !s.is_empty()) {
            list.retain(|e| {
                Self::matches_search(&e.title, q)
                    || e.description
                        .as_deref()
                        .is_some_and(|d| Self::matches_search(d, q))
                    || e.location
                        .as_deref()
                        .is_some_and(|l| Self::matches_search(l, q))
            });
        }
        Ok(list)
    }

    pub fn calendar_create_event(
        &mut self,
        calendar_id: &str,
        body: &CreateEventRequest,
    ) -> Result<EventResponse, ApiError> {
        if self.calendar_index(calendar_id).is_none() {
            return Err(Self::not_found("Calendar not found"));
        }
        let id = self.insert_event(calendar_id, body.clone());
        self.event_get(&id)
    }

    #[allow(dead_code)]
    pub fn calendar_suggest_time(
        &self,
        calendar_id: &str,
        body: &SuggestAlternativeTimeRequest,
    ) -> Result<SuggestAlternativeTimeResponse, ApiError> {
        if self.calendar_index(calendar_id).is_none() {
            return Err(Self::not_found("Calendar not found"));
        }
        let start =
            parse_naive(&body.start_at).ok_or_else(|| Self::bad_request("Invalid start"))?;
        let end = parse_naive(&body.end_at).ok_or_else(|| Self::bad_request("Invalid end"))?;
        let duration = (end - start).num_minutes().max(30);

        let mut candidate = start + Duration::hours(1);
        for _ in 0..48 {
            let cand_end = candidate + Duration::minutes(duration);
            let conflict = self.events.iter().any(|e| {
                e.calendar_id == calendar_id
                    && body.exclude_event_id.as_deref() != Some(e.id.as_str())
                    && parse_naive(&e.start_at).is_some_and(|es| {
                        parse_naive(&e.end_at).is_some_and(|ee| es < cand_end && ee > candidate)
                    })
            });
            if !conflict {
                let s = format_naive(candidate);
                let e = format_naive(cand_end);
                return Ok(SuggestAlternativeTimeResponse {
                    start_at: s.clone(),
                    end_at: e.clone(),
                    start_at_local: s,
                    end_at_local: e,
                    timezone: body.timezone.clone().unwrap_or_else(|| "UTC".to_string()),
                });
            }
            candidate += Duration::minutes(30);
        }
        Err(Self::bad_request("No free slot found"))
    }

    pub fn calendar_online_members(
        &self,
        calendar_id: &str,
    ) -> Result<OnlineMembersResponse, ApiError> {
        if self.calendar_index(calendar_id).is_none() {
            return Err(Self::not_found("Calendar not found"));
        }
        Ok(OnlineMembersResponse {
            calendar_id: calendar_id.to_string(),
            user_ids: vec![self.owner_id.clone()],
            count: 1,
        })
    }

    pub fn event_get(&self, event_id: &str) -> Result<EventResponse, ApiError> {
        let mut event = self
            .events
            .iter()
            .find(|e| e.id == event_id)
            .cloned()
            .ok_or_else(|| Self::not_found("Event not found"))?;
        if let Some(exs) = self.exceptions.get(event_id) {
            event.exceptions = Some(exs.clone());
        }
        Ok(event)
    }

    pub fn event_update(
        &mut self,
        event_id: &str,
        body: &UpdateEventRequest,
    ) -> Result<EventResponse, ApiError> {
        let idx = self
            .event_index(event_id)
            .ok_or_else(|| Self::not_found("Event not found"))?;
        let updated_at = self.now_iso();
        {
            let event = &mut self.events[idx];
            if let Some(title) = &body.title {
                event.title = title.clone();
            }
            if body.description.is_some() {
                event.description = body.description.clone();
            }
            if body.location.is_some() {
                event.location = body.location.clone();
            }
            if body.color.is_some() {
                event.color = body.color.clone();
            }
            if body.notes.is_some() {
                event.notes = body.notes.clone();
            }
            if let Some(start) = &body.start_at {
                event.start_at = start.clone();
                event.start_at_local = Some(start.clone());
            }
            if let Some(end) = &body.end_at {
                event.end_at = end.clone();
                event.end_at_local = Some(end.clone());
            }
            if let Some(all_day) = body.is_all_day {
                event.is_all_day = all_day;
            }
            if let Some(tz) = &body.timezone {
                event.timezone = tz.clone();
            }
            event.updated_at = updated_at;
        }
        let cal_id = self.events[idx].calendar_id.clone();
        let title = self.events[idx].title.clone();
        self.push_activity(
            Some(&cal_id),
            Some(event_id),
            "event.updated",
            &format!("Updated {title}"),
        );
        self.event_get(event_id)
    }

    pub fn event_delete(&mut self, event_id: &str) -> Result<MessageResponse, ApiError> {
        let idx = self
            .event_index(event_id)
            .ok_or_else(|| Self::not_found("Event not found"))?;
        let event = self.events.remove(idx);
        self.deleted_events.push(event);
        Ok(MessageResponse {
            message: "Event deleted".to_string(),
        })
    }

    #[allow(dead_code)]
    pub fn event_restore(&mut self, event_id: &str) -> Result<MessageResponse, ApiError> {
        let idx = self
            .deleted_events
            .iter()
            .position(|e| e.id == event_id)
            .ok_or_else(|| Self::not_found("Deleted event not found"))?;
        let event = self.deleted_events.remove(idx);
        self.events.push(event);
        Ok(MessageResponse {
            message: "Event restored".to_string(),
        })
    }

    pub fn event_attendees(&self, event_id: &str) -> Result<Vec<AttendeeResponse>, ApiError> {
        if self.event_index(event_id).is_none() {
            return Err(Self::not_found("Event not found"));
        }
        Ok(self.attendees.get(event_id).cloned().unwrap_or_default())
    }

    pub fn event_invite_attendee(
        &mut self,
        event_id: &str,
        body: &InviteAttendeeRequest,
    ) -> Result<MessageResponse, ApiError> {
        if self.event_index(event_id).is_none() {
            return Err(Self::not_found("Event not found"));
        }
        let token = self.next_id("evt-inv");
        self.event_invites
            .insert(token.clone(), event_id.to_string());
        self.attendee_invite_emails
            .insert(token.clone(), body.email.clone());
        let att_id = self.next_id("att");
        self.attendees
            .entry(event_id.to_string())
            .or_default()
            .push(AttendeeResponse {
                id: att_id,
                event_id: event_id.to_string(),
                email: body.email.clone(),
                status: "pending".to_string(),
                responded_at: None,
            });
        Ok(MessageResponse {
            message: format!("Attendee invite sent. Token: {token}"),
        })
    }

    pub fn event_reminders(&self, event_id: &str) -> Result<Vec<ReminderResponse>, ApiError> {
        if self.event_index(event_id).is_none() {
            return Err(Self::not_found("Event not found"));
        }
        Ok(self.reminders.get(event_id).cloned().unwrap_or_default())
    }

    pub fn event_create_reminder(
        &mut self,
        event_id: &str,
        body: &CreateReminderRequest,
    ) -> Result<ReminderResponse, ApiError> {
        if self.event_index(event_id).is_none() {
            return Err(Self::not_found("Event not found"));
        }
        let reminder = ReminderResponse {
            id: self.next_id("rem"),
            event_id: event_id.to_string(),
            minutes_before: body.minutes_before,
            created_at: self.now_iso(),
            sent_at: None,
        };
        self.reminders
            .entry(event_id.to_string())
            .or_default()
            .push(reminder.clone());
        Ok(reminder)
    }

    pub fn reminder_delete(&mut self, reminder_id: &str) -> Result<MessageResponse, ApiError> {
        for list in self.reminders.values_mut() {
            let before = list.len();
            list.retain(|r| r.id != reminder_id);
            if list.len() < before {
                return Ok(MessageResponse {
                    message: "Reminder deleted".to_string(),
                });
            }
        }
        Err(Self::not_found("Reminder not found"))
    }

    pub fn event_exceptions(
        &self,
        event_id: &str,
    ) -> Result<Vec<EventExceptionResponse>, ApiError> {
        if self.event_index(event_id).is_none() {
            return Err(Self::not_found("Event not found"));
        }
        Ok(self.exceptions.get(event_id).cloned().unwrap_or_default())
    }

    pub fn event_create_exception(
        &mut self,
        event_id: &str,
        body: &CreateEventExceptionRequest,
    ) -> Result<EventExceptionResponse, ApiError> {
        if self.event_index(event_id).is_none() {
            return Err(Self::not_found("Event not found"));
        }
        let ex = EventExceptionResponse {
            id: self.next_id("ex"),
            event_id: event_id.to_string(),
            original_start: body.original_start.clone(),
            start_at: body.start_at.clone(),
            end_at: body.end_at.clone(),
            title: body.title.clone(),
            description: body.description.clone(),
            location: body.location.clone(),
            is_cancelled: body.is_cancelled,
        };
        self.exceptions
            .entry(event_id.to_string())
            .or_default()
            .push(ex.clone());
        Ok(ex)
    }

    pub fn event_delete_exception(
        &mut self,
        event_id: &str,
        exception_id: &str,
    ) -> Result<MessageResponse, ApiError> {
        let list = self
            .exceptions
            .get_mut(event_id)
            .ok_or_else(|| Self::not_found("Event not found"))?;
        let before = list.len();
        list.retain(|e| e.id != exception_id);
        if list.len() == before {
            return Err(Self::not_found("Exception not found"));
        }
        Ok(MessageResponse {
            message: "Exception deleted".to_string(),
        })
    }

    pub fn calendar_export_ics(&self, calendar_id: &str) -> Result<String, ApiError> {
        if self.calendar_index(calendar_id).is_none() {
            return Err(Self::not_found("Calendar not found"));
        }
        let cal = self.calendar_get(calendar_id)?;
        let mut out =
            String::from("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Nexxupp Demo//EN\r\n");
        for event in self.events.iter().filter(|e| e.calendar_id == calendar_id) {
            out.push_str(&self.event_to_ics(event));
        }
        out.push_str(&format!("X-WR-CALNAME:{}\r\n", cal.name));
        out.push_str("END:VCALENDAR\r\n");
        Ok(out)
    }

    pub fn event_export_ics(&self, event_id: &str) -> Result<String, ApiError> {
        let event = self.event_get(event_id)?;
        let mut out =
            String::from("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Nexxupp Demo//EN\r\n");
        out.push_str(&self.event_to_ics(&event));
        out.push_str("END:VCALENDAR\r\n");
        Ok(out)
    }

    fn event_to_ics(&self, event: &EventResponse) -> String {
        format!(
            "BEGIN:VEVENT\r\nUID:{}\r\nDTSTART:{}\r\nDTEND:{}\r\nSUMMARY:{}\r\nEND:VEVENT\r\n",
            event.id,
            event.start_at.replace(['-', ':'], ""),
            event.end_at.replace(['-', ':'], ""),
            event.title.replace('\n', " ")
        )
    }

    pub fn calendar_import_ics(
        &mut self,
        calendar_id: &str,
        text: &str,
    ) -> Result<IcsImportResponse, ApiError> {
        if self.calendar_index(calendar_id).is_none() {
            return Err(Self::not_found("Calendar not found"));
        }
        let mut imported = 0usize;
        let blocks: Vec<&str> = text.split("BEGIN:VEVENT").collect();
        for block in blocks.iter().skip(1) {
            let summary =
                extract_ics_field(block, "SUMMARY").unwrap_or_else(|| "Imported event".to_string());
            let dtstart = extract_ics_field(block, "DTSTART").unwrap_or_default();
            let dtend = extract_ics_field(block, "DTEND").unwrap_or_default();
            let start_at = parse_ics_datetime(&dtstart).unwrap_or_else(|| {
                let week = monday_of(today_naive());
                format_naive(week.and_hms_opt(9, 0, 0).unwrap())
            });
            let end_at = parse_ics_datetime(&dtend).unwrap_or_else(|| {
                parse_naive(&start_at)
                    .map(|s| format_naive(s + Duration::hours(1)))
                    .unwrap_or(start_at.clone())
            });
            self.insert_event(
                calendar_id,
                CreateEventRequest {
                    title: summary,
                    description: None,
                    location: None,
                    color: None,
                    notes: None,
                    start_at,
                    end_at,
                    is_all_day: false,
                    timezone: Some("UTC".to_string()),
                    recurrence: None,
                },
            );
            imported += 1;
        }
        Ok(IcsImportResponse { imported })
    }

    pub fn calendar_ai_assist(
        &mut self,
        calendar_id: &str,
        body: &CalendarAiAssistRequest,
    ) -> Result<CalendarAiAssistResponse, ApiError> {
        if self.calendar_index(calendar_id).is_none() {
            return Err(Self::not_found("Calendar not found"));
        }
        let msg = body.message.to_lowercase();
        let mut actions = Vec::new();
        let reply = if msg.contains("standup") || msg.contains("meeting") {
            let tomorrow = today_naive() + Duration::days(1);
            let start = tomorrow.and_hms_opt(10, 0, 0).unwrap();
            let end = start + Duration::hours(1);
            let title = if msg.contains("standup") {
                "Team standup"
            } else {
                "Meeting"
            };
            let id = self.insert_event(
                calendar_id,
                CreateEventRequest {
                    title: title.to_string(),
                    description: Some("Created by demo AI".to_string()),
                    location: None,
                    color: None,
                    notes: None,
                    start_at: format_naive(start),
                    end_at: format_naive(end),
                    is_all_day: false,
                    timezone: body.timezone.clone(),
                    recurrence: None,
                },
            );
            actions.push(CalendarAiActionResult {
                action_type: "create_event".to_string(),
                success: true,
                message: format!("Created {title}"),
                data: Some(json!({ "event_id": id })),
            });
            format!("Scheduled {title} tomorrow at 10:00.")
        } else {
            "Demo AI: try “schedule a team standup tomorrow”.".to_string()
        };
        Ok(CalendarAiAssistResponse {
            reply,
            intent: if actions.is_empty() {
                "chat"
            } else {
                "create_event"
            }
            .to_string(),
            actions_executed: actions,
            user_candidates: None,
            model: "demo-mock".to_string(),
        })
    }

    pub fn calendar_invite_accept(&mut self, token: &str) -> Result<MessageResponse, ApiError> {
        let cal_id = self
            .calendar_invites
            .get(token)
            .cloned()
            .ok_or_else(|| Self::not_found("Invite not found"))?;
        let mem_id = self.next_id("mem");
        let joined = self.now_iso();
        self.members
            .entry(cal_id.clone())
            .or_default()
            .push(MemberResponse {
                id: mem_id,
                user_id: "user-invited".to_string(),
                email: "invited@demo.local".to_string(),
                username: Some("invited".to_string()),
                avatar_url: None,
                role: "editor".to_string(),
                status: "active".to_string(),
                joined_at: Some(joined),
            });
        self.calendar_invites.remove(token);
        Ok(MessageResponse {
            message: "Calendar invite accepted".to_string(),
        })
    }

    pub fn calendar_invite_decline(&mut self, token: &str) -> Result<MessageResponse, ApiError> {
        if self.calendar_invites.remove(token).is_none() {
            return Err(Self::not_found("Invite not found"));
        }
        Ok(MessageResponse {
            message: "Calendar invite declined".to_string(),
        })
    }

    pub fn event_invite_accept(&mut self, token: &str) -> Result<MessageResponse, ApiError> {
        let event_id = self
            .event_invites
            .get(token)
            .cloned()
            .ok_or_else(|| Self::not_found("Invite not found"))?;
        let email = self
            .attendee_invite_emails
            .get(token)
            .cloned()
            .unwrap_or_else(|| "guest@demo.local".to_string());
        let responded = self.now_iso();
        let att_id = self.next_id("att");
        let list = self.attendees.entry(event_id).or_default();
        if let Some(a) = list.iter_mut().find(|a| a.email == email) {
            a.status = "accepted".to_string();
            a.responded_at = Some(responded.clone());
        } else {
            let event_row_id = list.first().map(|a| a.event_id.clone()).unwrap_or_default();
            list.push(AttendeeResponse {
                id: att_id,
                event_id: event_row_id,
                email,
                status: "accepted".to_string(),
                responded_at: Some(responded),
            });
        }
        self.event_invites.remove(token);
        Ok(MessageResponse {
            message: "Event invite accepted".to_string(),
        })
    }

    pub fn event_invite_decline(&mut self, token: &str) -> Result<MessageResponse, ApiError> {
        if self.event_invites.remove(token).is_none() {
            return Err(Self::not_found("Invite not found"));
        }
        Ok(MessageResponse {
            message: "Event invite declined".to_string(),
        })
    }
}

fn extract_ics_field(block: &str, key: &str) -> Option<String> {
    let prefix = format!("{key}:");
    block
        .lines()
        .find(|l| l.starts_with(&prefix))
        .map(|l| l[prefix.len()..].trim().to_string())
}

fn parse_ics_datetime(raw: &str) -> Option<String> {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() >= 14 {
        let y = digits[0..4].parse().ok()?;
        let m = digits[4..6].parse().ok()?;
        let d = digits[6..8].parse().ok()?;
        let h = digits[8..10].parse().ok()?;
        let min = digits[10..12].parse().ok()?;
        let s = digits[12..14].parse().ok()?;
        NaiveDate::from_ymd_opt(y, m, d)
            .and_then(|date| date.and_hms_opt(h, min, s))
            .map(format_naive)
    } else if digits.len() >= 8 {
        let y = digits[0..4].parse().ok()?;
        let m = digits[4..6].parse().ok()?;
        let d = digits[6..8].parse().ok()?;
        NaiveDate::from_ymd_opt(y, m, d)
            .and_then(|date| date.and_hms_opt(9, 0, 0))
            .map(format_naive)
    } else {
        None
    }
}
