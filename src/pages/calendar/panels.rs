use chrono::NaiveDate;
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::forms::{
    download_text, opt_string, parse_i32, CalActionRow, CalBtn, CalDataList, CalFeedback,
    CalField, CalInput, CalSection, CalTextarea,
};
use super::time::{default_event_range, format_naive, week_range};
use crate::api::{
    ActivityResponse, ApiClient, AttendeeResponse, CalendarAiAssistRequest, CreateCalendarRequest,
    CreateEventExceptionRequest, CreateEventRequest,
    CreateReminderRequest, CreateShareLinkRequest, EventExceptionResponse, EventResponse,
    InviteAttendeeRequest, InviteMemberRequest, MemberResponse, MemberRole, RecurrenceFrequency,
    RecurrenceRequest, ReminderResponse, ShareLinkResponse, SuggestAlternativeTimeRequest,
    TransferOwnershipRequest, UpdateCalendarRequest, UpdateEventRequest, UpdateMemberRoleRequest,
};
use crate::api::ApiError;

fn show_status(write_status: WriteSignal<String>, msg: impl Into<String>) {
    write_status.set(msg.into());
}

fn api_err(e: ApiError) -> String {
    e.to_string()
}

#[component]
pub fn CalendarToolsPanel(
    calendar_id: ReadSignal<Option<String>>,
    selected_event_id: ReadSignal<Option<String>>,
    week_start: ReadSignal<NaiveDate>,
    on_reload: Callback<()>,
) -> impl IntoView {
    let (status, set_status) = signal(String::new());

    view! {
        <div class="cal-test-panel">
            <h3 class="cal-test-heading">"Calendar API testing"</h3>
            <p class="cal-test-lead">
                "Exercise every calendar endpoint. Select a calendar in the sidebar; click an event in the week grid to edit it."
            </p>
            <CalFeedback message=status />

            <CalSection title="Create calendar">
                <CreateCalendarSection write_status=set_status on_reload=on_reload />
            </CalSection>

            <CalSection title="Calendar settings">
                <CalendarSettingsSection
                    calendar_id=calendar_id
                    write_status=set_status
                    on_reload=on_reload
                />
            </CalSection>

            <CalSection title="Search & presence">
                <SearchPresenceSection
                    calendar_id=calendar_id
                    week_start=week_start
                    write_status=set_status
                    on_reload=on_reload
                />
            </CalSection>

            <CalSection title="Activities">
                <ActivitiesSection calendar_id=calendar_id write_status=set_status />
            </CalSection>

            <CalSection title="Members">
                <MembersSection calendar_id=calendar_id write_status=set_status />
            </CalSection>

            <CalSection title="Share links">
                <ShareSection calendar_id=calendar_id write_status=set_status />
            </CalSection>

            <CalSection title="Create event">
                <CreateEventSection
                    calendar_id=calendar_id
                    week_start=week_start
                    write_status=set_status
                    on_reload=on_reload
                />
            </CalSection>

            <CalSection title="Event editor">
                <EventEditorSection
                    calendar_id=calendar_id
                    selected_event_id=selected_event_id
                    write_status=set_status
                    on_reload=on_reload
                />
            </CalSection>

            <CalSection title="Attendees & reminders">
                <AttendeesRemindersSection
                    selected_event_id=selected_event_id
                    write_status=set_status
                />
            </CalSection>

            <CalSection title="Recurrence exceptions">
                <ExceptionsSection
                    selected_event_id=selected_event_id
                    write_status=set_status
                />
            </CalSection>

            <CalSection title="ICS import / export">
                <IcsSection calendar_id=calendar_id selected_event_id=selected_event_id write_status=set_status on_reload=on_reload />
            </CalSection>

            <CalSection title="AI assist">
                <AiSection calendar_id=calendar_id write_status=set_status on_reload=on_reload />
            </CalSection>

            <CalSection title="Invite tokens">
                <InvitesSection write_status=set_status on_reload=on_reload />
            </CalSection>
        </div>
    }
}

#[component]
fn CreateCalendarSection(
    write_status: WriteSignal<String>,
    on_reload: Callback<()>,
) -> impl IntoView {
    let (name, set_name) = signal("Test calendar".to_string());
    let (color, set_color) = signal("#2B3C21".to_string());
    let (description, set_description) = signal(String::new());

    view! {
        <CalField label="Name">
            <CalInput value=name on_input=set_name />
        </CalField>
        <CalField label="Color">
            <CalInput value=color on_input=set_color />
        </CalField>
        <CalField label="Description">
            <CalTextarea value=description on_input=set_description />
        </CalField>
        <CalActionRow>
            <CalBtn
                label="Create"
                primary=true
                on_click=move |_| {
                    let api = expect_context::<ApiClient>();
                    spawn_local(async move {
                        let body = CreateCalendarRequest {
                            name: name.get_untracked(),
                            color: opt_string(&color.get_untracked()),
                            description: opt_string(&description.get_untracked()),
                        };
                        match api.calendar_create(&body).await {
                            Ok(c) => {
                                show_status(write_status, format!("Created calendar: {}", c.name));
                                on_reload.run(());
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
        </CalActionRow>
    }
}

#[component]
fn CalendarSettingsSection(
    calendar_id: ReadSignal<Option<String>>,
    write_status: WriteSignal<String>,
    on_reload: Callback<()>,
) -> impl IntoView {
    let api = expect_context::<ApiClient>();
    let (name, set_name) = signal(String::new());
    let (color, set_color) = signal(String::new());
    let (description, set_description) = signal(String::new());
    let (restore_id, set_restore_id) = signal(String::new());

    Effect::new({
                let api = expect_context::<ApiClient>();
        move |_| {
            let Some(id) = calendar_id.get() else {
                return;
            };
            let api = expect_context::<ApiClient>();
            spawn_local(async move {
                if let Ok(cal) = api.calendar_get(&id).await {
                    set_name.set(cal.name);
                    set_color.set(cal.color);
                    set_description.set(cal.description.unwrap_or_default());
                }
            });
        }
    });

    view! {
        <CalField label="Name">
            <CalInput value=name on_input=set_name />
        </CalField>
        <CalField label="Color">
            <CalInput value=color on_input=set_color />
        </CalField>
        <CalField label="Description">
            <CalTextarea value=description on_input=set_description />
        </CalField>
        <CalActionRow>
            <CalBtn
                label="Save"
                primary=true
                on_click=move |_| {
                    let Some(id) = calendar_id.get_untracked() else {
                        show_status(write_status, "Select a calendar first");
                        return;
                    };
                    let api = expect_context::<ApiClient>();
                    spawn_local(async move {
                        let body = UpdateCalendarRequest {
                            name: Some(name.get_untracked()),
                            color: Some(color.get_untracked()),
                            description: opt_string(&description.get_untracked()),
                        };
                        match api.calendar_update(&id, &body).await {
                            Ok(c) => {
                                show_status(write_status, format!("Updated: {}", c.name));
                                on_reload.run(());
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
            <CalBtn
                label="Delete"
                on_click=move |_| {
                    let Some(id) = calendar_id.get_untracked() else {
                        show_status(write_status, "Select a calendar first");
                        return;
                    };
                    let api = expect_context::<ApiClient>();
                    spawn_local(async move {
                        match api.calendar_delete(&id).await {
                            Ok(m) => {
                                show_status(write_status, m.message);
                                on_reload.run(());
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
            <CalBtn
                label="Mark seen"
                on_click=move |_| {
                    let Some(id) = calendar_id.get_untracked() else {
                        show_status(write_status, "Select a calendar first");
                        return;
                    };
                    let api = expect_context::<ApiClient>();
                    spawn_local(async move {
                        match api.calendar_mark_seen(&id).await {
                            Ok(m) => {
                                show_status(write_status, m.message);
                                on_reload.run(());
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
        </CalActionRow>
        <CalField label="Restore calendar ID">
            <CalInput value=restore_id on_input=set_restore_id />
        </CalField>
        <CalActionRow>
            <CalBtn
                label="Restore"
                on_click=move |_| {
                    let id = restore_id.get_untracked();
                    if id.is_empty() {
                        show_status(write_status, "Enter a calendar ID");
                        return;
                    }
                    let api = expect_context::<ApiClient>();
                    spawn_local(async move {
                        match api.calendar_restore(&id).await {
                            Ok(c) => {
                                show_status(write_status, format!("Restored: {}", c.name));
                                on_reload.run(());
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
        </CalActionRow>
    }
}

#[component]
fn SearchPresenceSection(
    calendar_id: ReadSignal<Option<String>>,
    week_start: ReadSignal<NaiveDate>,
    write_status: WriteSignal<String>,
    on_reload: Callback<()>,
) -> impl IntoView {
    let api = expect_context::<ApiClient>();
    let (cal_search, set_cal_search) = signal(String::new());
    let (event_search, set_event_search) = signal(String::new());
    let (online, set_online) = signal(String::new());

    view! {
        <CalField label="Search calendars">
            <CalInput value=cal_search on_input=set_cal_search placeholder="name or description" />
        </CalField>
        <CalActionRow>
            <CalBtn
                label="Search calendars"
                on_click=move |_| {
                    let api = expect_context::<ApiClient>();
                    let q = opt_string(&cal_search.get_untracked());
                    spawn_local(async move {
                        match api.calendar_list(q.as_deref()).await {
                            Ok(list) => {
                                show_status(
                                    write_status,
                                    format!("Found {} calendar(s)", list.len()),
                                );
                                on_reload.run(());
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
        </CalActionRow>
        <CalField label="Search events (current week)">
            <CalInput value=event_search on_input=set_event_search />
        </CalField>
        <CalActionRow>
            <CalBtn
                label="Search events"
                on_click=move |_| {
                    let Some(id) = calendar_id.get_untracked() else {
                        show_status(write_status, "Select a calendar first");
                        return;
                    };
                    let api = expect_context::<ApiClient>();
                    let week = week_start.get_untracked();
                    let (start, end) = week_range(week);
                    let q = opt_string(&event_search.get_untracked());
                    spawn_local(async move {
                        match api
                            .calendar_events(&id, &start, &end, q.as_deref())
                            .await
                        {
                            Ok(list) => {
                                show_status(write_status, format!("Found {} event(s)", list.len()));
                                on_reload.run(());
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
            <CalBtn
                label="Online members"
                on_click=move |_| {
                    let Some(id) = calendar_id.get_untracked() else {
                        show_status(write_status, "Select a calendar first");
                        return;
                    };
                    let api = expect_context::<ApiClient>();
                    spawn_local(async move {
                        match api.calendar_online_members(&id).await {
                            Ok(r) => {
                                set_online.set(format!("{} user(s): {:?}", r.count, r.user_ids));
                                show_status(write_status, "Loaded online members");
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
        </CalActionRow>
        <CalFeedback message=online />
    }
}

#[component]
fn ActivitiesSection(
    calendar_id: ReadSignal<Option<String>>,
    write_status: WriteSignal<String>,
) -> impl IntoView {
    let api = expect_context::<ApiClient>();
    let (activities, set_activities) = signal::<Vec<ActivityResponse>>(Vec::new());

    view! {
        <CalActionRow>
            <CalBtn
                label="Load activities"
                on_click=move |_| {
                    let Some(id) = calendar_id.get_untracked() else {
                        show_status(write_status, "Select a calendar first");
                        return;
                    };
                    let api = expect_context::<ApiClient>();
                    spawn_local(async move {
                        match api.calendar_activities(&id).await {
                            Ok(list) => {
                                set_activities.set(list.clone());
                                show_status(write_status, format!("{} activit(ies)", list.len()));
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
        </CalActionRow>
        <CalDataList
            items=activities
            empty="No activities loaded"
            row=|a| {
                view! {
                    <li class="cal-test-list-item">
                        <span class="font-mono text-[0.65rem]">{a.action.clone()}</span>
                        " — "
                        {a.description.clone()}
                        " ("
                        {a.actor_email.clone()}
                        ")"
                    </li>
                }
            }
        />
    }
}

#[component]
fn MembersSection(
    calendar_id: ReadSignal<Option<String>>,
    write_status: WriteSignal<String>,
) -> impl IntoView {
    let api = expect_context::<ApiClient>();
    let (members, set_members) = signal::<Vec<MemberResponse>>(Vec::new());
    let (invite_email, set_invite_email) = signal(String::new());
    let (invite_username, set_invite_username) = signal(String::new());
    let (invite_user_id, set_invite_user_id) = signal(String::new());
    let (invite_role, set_invite_role) = signal("editor".to_string());
    let (transfer_user_id, set_transfer_user_id) = signal(String::new());

    let load = {
                let api = expect_context::<ApiClient>();
        move |_| {
            let Some(id) = calendar_id.get_untracked() else {
                show_status(write_status, "Select a calendar first");
                return;
            };
            let api = expect_context::<ApiClient>();
            spawn_local(async move {
                match api.calendar_members(&id).await {
                    Ok(list) => {
                        set_members.set(list.clone());
                        show_status(write_status, format!("{} member(s)", list.len()));
                    }
                    Err(e) => show_status(write_status, api_err(e)),
                }
            });
        }
    };

    view! {
        <CalActionRow>
            <CalBtn label="Load members" on_click=move |ev| load(ev) />
        </CalActionRow>
        <CalDataList
            items=members
            empty="No members loaded"
            row=move |m: MemberResponse| {
                let member_user_id = m.user_id.clone();
                let member_role = m.role.clone();
                let uid_remove = member_user_id.clone();
                let uid_role = member_user_id;
                view! {
                    <li class="cal-test-list-item">
                        <span>{m.email.clone()}</span>
                        " ("
                        {member_role}
                        ", "
                        {m.status.clone()}
                        ") "
                        <button
                            type="button"
                            class="cal-test-link"
                            on:click=move |_| {
                                let Some(cal_id) = calendar_id.get_untracked() else { return };
                                let api = expect_context::<ApiClient>();
                                let uid = uid_remove.clone();
                                spawn_local(async move {
                                    match api.calendar_remove_member(&cal_id, &uid).await {
                                        Ok(msg) => show_status(write_status, msg.message),
                                        Err(e) => show_status(write_status, api_err(e)),
                                    }
                                });
                            }
                        >
                            "Remove"
                        </button>
                        " · "
                        <button
                            type="button"
                            class="cal-test-link"
                            on:click=move |_| {
                                let Some(cal_id) = calendar_id.get_untracked() else { return };
                                let api = expect_context::<ApiClient>();
                                let uid = uid_role.clone();
                                spawn_local(async move {
                                    let body = UpdateMemberRoleRequest {
                                        role: MemberRole::Editor,
                                    };
                                    match api.calendar_update_member_role(&cal_id, &uid, &body).await {
                                        Ok(_) => show_status(write_status, "Role → editor"),
                                        Err(e) => show_status(write_status, api_err(e)),
                                    }
                                });
                            }
                        >
                            "→ editor"
                        </button>
                    </li>
                }
            }
        />
        <CalField label="Invite email">
            <CalInput value=invite_email on_input=set_invite_email />
        </CalField>
        <CalField label="Invite username">
            <CalInput value=invite_username on_input=set_invite_username />
        </CalField>
        <CalField label="Invite user ID">
            <CalInput value=invite_user_id on_input=set_invite_user_id />
        </CalField>
        <CalField label="Role (editor/viewer)">
            <CalInput value=invite_role on_input=set_invite_role />
        </CalField>
        <CalActionRow>
            <CalBtn
                label="Invite member"
                primary=true
                on_click=move |_| {
                    let Some(id) = calendar_id.get_untracked() else {
                        show_status(write_status, "Select a calendar first");
                        return;
                    };
                    let api = expect_context::<ApiClient>();
                    let role = if invite_role.get_untracked() == "viewer" {
                        MemberRole::Viewer
                    } else {
                        MemberRole::Editor
                    };
                    spawn_local(async move {
                        let body = InviteMemberRequest {
                            email: opt_string(&invite_email.get_untracked()),
                            username: opt_string(&invite_username.get_untracked()),
                            user_id: opt_string(&invite_user_id.get_untracked()),
                            role,
                            max_uses: 1,
                            expires_in_hours: 48,
                        };
                        match api.calendar_invite_member(&id, &body).await {
                            Ok(m) => show_status(write_status, m.message),
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
        </CalActionRow>
        <CalField label="Transfer ownership to user ID">
            <CalInput value=transfer_user_id on_input=set_transfer_user_id />
        </CalField>
        <CalActionRow>
            <CalBtn
                label="Transfer ownership"
                on_click=move |_| {
                    let Some(id) = calendar_id.get_untracked() else {
                        show_status(write_status, "Select a calendar first");
                        return;
                    };
                    let uid = transfer_user_id.get_untracked();
                    if uid.is_empty() {
                        show_status(write_status, "Enter a user ID");
                        return;
                    }
                    let api = expect_context::<ApiClient>();
                    spawn_local(async move {
                        let body = TransferOwnershipRequest { user_id: uid };
                        match api.calendar_transfer_ownership(&id, &body).await {
                            Ok(m) => show_status(write_status, m.message),
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
        </CalActionRow>
    }
}

#[component]
fn ShareSection(
    calendar_id: ReadSignal<Option<String>>,
    write_status: WriteSignal<String>,
) -> impl IntoView {
    let api = expect_context::<ApiClient>();
    let (links, set_links) = signal::<Vec<ShareLinkResponse>>(Vec::new());
    let (permission, set_permission) = signal("viewer".to_string());
    let (share_token, set_share_token) = signal(String::new());
    let (share_preview, set_share_preview) = signal(String::new());

    view! {
        <CalActionRow>
            <CalBtn
                label="List share links"
                on_click=move |_| {
                    let Some(id) = calendar_id.get_untracked() else {
                        show_status(write_status, "Select a calendar first");
                        return;
                    };
                    let api = expect_context::<ApiClient>();
                    spawn_local(async move {
                        match api.calendar_share_links(&id).await {
                            Ok(list) => {
                                set_links.set(list.clone());
                                show_status(write_status, format!("{} link(s)", list.len()));
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
            <CalBtn
                label="Create link"
                primary=true
                on_click=move |_| {
                    let Some(id) = calendar_id.get_untracked() else {
                        show_status(write_status, "Select a calendar first");
                        return;
                    };
                    let api = expect_context::<ApiClient>();
                    let perm = if permission.get_untracked() == "editor" {
                        MemberRole::Editor
                    } else {
                        MemberRole::Viewer
                    };
                    spawn_local(async move {
                        let body = CreateShareLinkRequest {
                            permission: perm,
                            max_uses: 10,
                            expires_in_hours: Some(168),
                        };
                        match api.calendar_create_share_link(&id, &body).await {
                            Ok(link) => {
                                show_status(
                                    write_status,
                                    format!("Created token: {}", link.token),
                                );
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
        </CalActionRow>
        <CalField label="New link permission (editor/viewer)">
            <CalInput value=permission on_input=set_permission />
        </CalField>
        <CalDataList
            items=links
            empty="No share links loaded"
            row=move |link: ShareLinkResponse| {
                let api = expect_context::<ApiClient>();
                let link_id = link.id.clone();
                let token = link.token.clone();
                view! {
                    <li class="cal-test-list-item">
                        <code class="text-[0.7rem]">{token}</code>
                        " ("
                        {link.permission.clone()}
                        ", uses "
                        {link.uses}
                        "/"
                        {link.max_uses}
                        ") "
                        <button
                            type="button"
                            class="cal-test-link"
                            on:click=move |_| {
                                let Some(cal_id) = calendar_id.get_untracked() else { return };
                                let api = expect_context::<ApiClient>();
                                let lid = link_id.clone();
                                spawn_local(async move {
                                    match api.calendar_delete_share_link(&cal_id, &lid).await {
                                        Ok(m) => show_status(write_status, m.message),
                                        Err(e) => show_status(write_status, api_err(e)),
                                    }
                                });
                            }
                        >
                            "Revoke"
                        </button>
                    </li>
                }
            }
        />
        <CalField label="Preview public share token">
            <CalInput value=share_token on_input=set_share_token />
        </CalField>
        <CalActionRow>
            <CalBtn
                label="Load share view"
                on_click=move |_| {
                    let token = share_token.get_untracked();
                    if token.is_empty() {
                        show_status(write_status, "Enter a token");
                        return;
                    }
                    let api = expect_context::<ApiClient>();
                    spawn_local(async move {
                        match api.calendar_by_share_token(&token).await {
                            Ok(view) => {
                                set_share_preview.set(format!(
                                    "{} — {} events ({})",
                                    view.calendar.name,
                                    view.events.len(),
                                    view.permission
                                ));
                                show_status(write_status, "Loaded share view");
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
        </CalActionRow>
        <CalFeedback message=share_preview />
    }
}

#[component]
fn CreateEventSection(
    calendar_id: ReadSignal<Option<String>>,
    week_start: ReadSignal<NaiveDate>,
    write_status: WriteSignal<String>,
    on_reload: Callback<()>,
) -> impl IntoView {
    let api = expect_context::<ApiClient>();
    let (title, set_title) = signal("New event".to_string());
    let (start_at, set_start_at) = signal(String::new());
    let (end_at, set_end_at) = signal(String::new());
    let (location, set_location) = signal(String::new());
    let (timezone, set_timezone) = signal("UTC".to_string());
    let (recurrence, set_recurrence) = signal(String::new());

    Effect::new(move |_| {
        let week = week_start.get();
        let (start, end) = default_event_range(week);
        set_start_at.set(format_naive(start));
        set_end_at.set(format_naive(end));
    });

    view! {
        <CalField label="Title">
            <CalInput value=title on_input=set_title />
        </CalField>
        <CalField label="Start (YYYY-MM-DDTHH:MM:SS)">
            <CalInput value=start_at on_input=set_start_at />
        </CalField>
        <CalField label="End">
            <CalInput value=end_at on_input=set_end_at />
        </CalField>
        <CalField label="Location">
            <CalInput value=location on_input=set_location />
        </CalField>
        <CalField label="Timezone">
            <CalInput value=timezone on_input=set_timezone />
        </CalField>
        <CalField label="Recurrence (daily/weekly/monthly/yearly or empty)">
            <CalInput value=recurrence on_input=set_recurrence />
        </CalField>
        <CalActionRow>
            <CalBtn
                label="Create event"
                primary=true
                on_click=move |_| {
                    let Some(cal_id) = calendar_id.get_untracked() else {
                        show_status(write_status, "Select a calendar first");
                        return;
                    };
                    let api = expect_context::<ApiClient>();
                    spawn_local(async move {
                        let rec = match recurrence.get_untracked().to_lowercase().as_str() {
                            "daily" => Some(RecurrenceRequest {
                                frequency: RecurrenceFrequency::Daily,
                                interval: Some(1),
                                until_date: None,
                                occurrences: None,
                            }),
                            "weekly" => Some(RecurrenceRequest {
                                frequency: RecurrenceFrequency::Weekly,
                                interval: Some(1),
                                until_date: None,
                                occurrences: None,
                            }),
                            "monthly" => Some(RecurrenceRequest {
                                frequency: RecurrenceFrequency::Monthly,
                                interval: Some(1),
                                until_date: None,
                                occurrences: None,
                            }),
                            "yearly" => Some(RecurrenceRequest {
                                frequency: RecurrenceFrequency::Yearly,
                                interval: Some(1),
                                until_date: None,
                                occurrences: None,
                            }),
                            _ => None,
                        };
                        let body = CreateEventRequest {
                            title: title.get_untracked(),
                            description: None,
                            location: opt_string(&location.get_untracked()),
                            color: None,
                            notes: None,
                            start_at: start_at.get_untracked(),
                            end_at: end_at.get_untracked(),
                            is_all_day: false,
                            timezone: timezone.get_untracked(),
                            recurrence: rec,
                        };
                        match api.calendar_create_event(&cal_id, &body).await {
                            Ok(e) => {
                                show_status(write_status, format!("Created: {}", e.title));
                                on_reload.run(());
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
        </CalActionRow>
    }
}

#[component]
fn EventEditorSection(
    calendar_id: ReadSignal<Option<String>>,
    selected_event_id: ReadSignal<Option<String>>,
    write_status: WriteSignal<String>,
    on_reload: Callback<()>,
) -> impl IntoView {
    let api = expect_context::<ApiClient>();
    let (event_id_input, set_event_id_input) = signal(String::new());
    let (title, set_title) = signal(String::new());
    let (description, set_description) = signal(String::new());
    let (location, set_location) = signal(String::new());
    let (color, set_color) = signal(String::new());
    let (notes, set_notes) = signal(String::new());
    let (start_at, set_start_at) = signal(String::new());
    let (end_at, set_end_at) = signal(String::new());
    let (timezone, set_timezone) = signal("UTC".to_string());
    let (all_day, set_all_day) = signal(false);
    let (loaded, set_loaded) = signal::<Option<EventResponse>>(None);

    let load_event = Callback::new(move |id: String| {
                let api = expect_context::<ApiClient>();
        spawn_local(async move {
            match api.event_get(&id).await {
                Ok(e) => {
                    set_title.set(e.title.clone());
                    set_description.set(e.description.clone().unwrap_or_default());
                    set_location.set(e.location.clone().unwrap_or_default());
                    set_color.set(e.color.clone().unwrap_or_default());
                    set_notes.set(e.notes.clone().unwrap_or_default());
                    set_start_at.set(e.start_at.clone());
                    set_end_at.set(e.end_at.clone());
                    set_timezone.set(e.timezone.clone());
                    set_all_day.set(e.is_all_day);
                    set_event_id_input.set(e.id.clone());
                    set_loaded.set(Some(e.clone()));
                    show_status(write_status, format!("Loaded: {}", e.title));
                }
                Err(err) => show_status(write_status, api_err(err)),
            }
        });
    });

    Effect::new(move |_| {
        if let Some(id) = selected_event_id.get() {
            load_event.run(id);
        }
    });

    view! {
        <CalField label="Event ID">
            <CalInput value=event_id_input on_input=set_event_id_input />
        </CalField>
        <CalActionRow>
            <CalBtn
                label="Load event"
                on_click=move |_| load_event.run(event_id_input.get_untracked())
            />
        </CalActionRow>
        {move || loaded.get().map(|e| view! {
            <p class="text-xs text-sage-faint font-mono mb-2">
                "Recurring: " {e.is_recurring.to_string()}
            </p>
        })}
        <CalField label="Title">
            <CalInput value=title on_input=set_title />
        </CalField>
        <CalField label="Description">
            <CalTextarea value=description on_input=set_description />
        </CalField>
        <CalField label="Location">
            <CalInput value=location on_input=set_location />
        </CalField>
        <CalField label="Color">
            <CalInput value=color on_input=set_color />
        </CalField>
        <CalField label="Notes">
            <CalTextarea value=notes on_input=set_notes />
        </CalField>
        <CalField label="Start">
            <CalInput value=start_at on_input=set_start_at />
        </CalField>
        <CalField label="End">
            <CalInput value=end_at on_input=set_end_at />
        </CalField>
        <CalField label="Timezone">
            <CalInput value=timezone on_input=set_timezone />
        </CalField>
        <label class="cal-test-check">
            <input
                type="checkbox"
                prop:checked=move || all_day.get()
                on:change=move |ev| set_all_day.set(event_target_checked(&ev))
            />
            " All-day"
        </label>
        <CalActionRow>
            <CalBtn
                label="Save event"
                primary=true
                on_click=move |_| {
                    let id = event_id_input.get_untracked();
                    if id.is_empty() {
                        show_status(write_status, "No event loaded");
                        return;
                    }
                    let api = expect_context::<ApiClient>();
                    spawn_local(async move {
                        let body = UpdateEventRequest {
                            title: Some(title.get_untracked()),
                            description: opt_string(&description.get_untracked()),
                            location: opt_string(&location.get_untracked()),
                            color: opt_string(&color.get_untracked()),
                            notes: opt_string(&notes.get_untracked()),
                            start_at: Some(start_at.get_untracked()),
                            end_at: Some(end_at.get_untracked()),
                            is_all_day: Some(all_day.get_untracked()),
                            timezone: Some(timezone.get_untracked()),
                        };
                        match api.event_update(&id, &body).await {
                            Ok(e) => {
                                show_status(write_status, format!("Saved: {}", e.title));
                                on_reload.run(());
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
            <CalBtn
                label="Delete"
                on_click=move |_| {
                    let id = event_id_input.get_untracked();
                    if id.is_empty() {
                        return;
                    }
                    let api = expect_context::<ApiClient>();
                    spawn_local(async move {
                        match api.event_delete(&id).await {
                            Ok(m) => {
                                show_status(write_status, m.message);
                                on_reload.run(());
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
            <CalBtn
                label="Restore"
                on_click=move |_| {
                    let id = event_id_input.get_untracked();
                    if id.is_empty() {
                        return;
                    }
                    let api = expect_context::<ApiClient>();
                    spawn_local(async move {
                        match api.event_restore(&id).await {
                            Ok(e) => show_status(write_status, format!("Restored: {}", e.title)),
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
            <CalBtn
                label="Suggest time"
                on_click=move |_| {
                    let Some(cal_id) = calendar_id.get_untracked() else {
                        show_status(write_status, "Select a calendar first");
                        return;
                    };
                    let id = event_id_input.get_untracked();
                    let api = expect_context::<ApiClient>();
                    spawn_local(async move {
                        let body = SuggestAlternativeTimeRequest {
                            start_at: start_at.get_untracked(),
                            end_at: end_at.get_untracked(),
                            timezone: timezone.get_untracked(),
                            exclude_event_id: Some(id),
                        };
                        match api.calendar_suggest_time(&cal_id, &body).await {
                            Ok(s) => {
                                set_start_at.set(s.start_at);
                                set_end_at.set(s.end_at);
                                show_status(
                                    write_status,
                                    format!("Suggested: {} – {}", s.start_at_local, s.end_at_local),
                                );
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
        </CalActionRow>
    }
}

#[component]
fn AttendeesRemindersSection(
    selected_event_id: ReadSignal<Option<String>>,
    write_status: WriteSignal<String>,
) -> impl IntoView {
    let api = expect_context::<ApiClient>();
    let (attendees, set_attendees) = signal::<Vec<AttendeeResponse>>(Vec::new());
    let (reminders, set_reminders) = signal::<Vec<ReminderResponse>>(Vec::new());
    let (attendee_email, set_attendee_email) = signal(String::new());
    let (minutes_before, set_minutes_before) = signal("15".to_string());

    let event_id = move || {
        selected_event_id
            .get()
            .filter(|id| !id.is_empty())
            .unwrap_or_default()
    };

    view! {
        <CalActionRow>
            <CalBtn
                label="Load attendees"
                on_click=move |_| {
                    let id = event_id();
                    if id.is_empty() {
                        show_status(write_status, "Select an event first");
                        return;
                    }
                    let api = expect_context::<ApiClient>();
                    spawn_local(async move {
                        match api.event_attendees(&id).await {
                            Ok(list) => {
                                set_attendees.set(list.clone());
                                show_status(write_status, format!("{} attendee(s)", list.len()));
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
            <CalBtn
                label="Load reminders"
                on_click=move |_| {
                    let id = event_id();
                    if id.is_empty() {
                        show_status(write_status, "Select an event first");
                        return;
                    }
                    let api = expect_context::<ApiClient>();
                    spawn_local(async move {
                        match api.event_reminders(&id).await {
                            Ok(list) => {
                                set_reminders.set(list.clone());
                                show_status(write_status, format!("{} reminder(s)", list.len()));
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
        </CalActionRow>
        <CalDataList
            items=attendees
            empty="No attendees"
            row=|a| view! {
                <li class="cal-test-list-item">{a.email.clone()} " (" {a.status.clone()} ")"</li>
            }
        />
        <CalField label="Invite attendee email">
            <CalInput value=attendee_email on_input=set_attendee_email />
        </CalField>
        <CalActionRow>
            <CalBtn
                label="Invite attendee"
                on_click=move |_| {
                    let id = event_id();
                    let email = attendee_email.get_untracked();
                    if id.is_empty() || email.is_empty() {
                        show_status(write_status, "Need event + email");
                        return;
                    }
                    let api = expect_context::<ApiClient>();
                    spawn_local(async move {
                        let body = InviteAttendeeRequest {
                            email,
                            max_uses: 1,
                            expires_in_hours: 48,
                        };
                        match api.event_invite_attendee(&id, &body).await {
                            Ok(m) => show_status(write_status, m.message),
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
        </CalActionRow>
        <CalDataList
            items=reminders
            empty="No reminders"
            row=move |r: ReminderResponse| {
                let rid = r.id.clone();
                view! {
                    <li class="cal-test-list-item">
                        {r.minutes_before} " min before "
                        <button
                            type="button"
                            class="cal-test-link"
                            on:click=move |_| {
                                let api = expect_context::<ApiClient>();
                                let rid = rid.clone();
                                spawn_local(async move {
                                    match api.reminder_delete(&rid).await {
                                        Ok(m) => show_status(write_status, m.message),
                                        Err(e) => show_status(write_status, api_err(e)),
                                    }
                                });
                            }
                        >
                            "Delete"
                        </button>
                    </li>
                }
            }
        />
        <CalField label="Reminder minutes before">
            <CalInput value=minutes_before on_input=set_minutes_before />
        </CalField>
        <CalActionRow>
            <CalBtn
                label="Add reminder"
                on_click=move |_| {
                    let id = event_id();
                    let Some(mins) = parse_i32(&minutes_before.get_untracked()) else {
                        show_status(write_status, "Invalid minutes");
                        return;
                    };
                    if id.is_empty() {
                        show_status(write_status, "Select an event first");
                        return;
                    }
                    let api = expect_context::<ApiClient>();
                    spawn_local(async move {
                        let body = CreateReminderRequest {
                            minutes_before: mins,
                        };
                        match api.event_create_reminder(&id, &body).await {
                            Ok(r) => {
                                show_status(write_status, format!("Reminder {} min", r.minutes_before))
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
        </CalActionRow>
    }
}

#[component]
fn ExceptionsSection(
    selected_event_id: ReadSignal<Option<String>>,
    write_status: WriteSignal<String>,
) -> impl IntoView {
    let api = expect_context::<ApiClient>();
    let (exceptions, set_exceptions) = signal::<Vec<EventExceptionResponse>>(Vec::new());
    let (original_start, set_original_start) = signal(String::new());
    let (ex_start, set_ex_start) = signal(String::new());
    let (ex_end, set_ex_end) = signal(String::new());
    let (cancelled, set_cancelled) = signal(false);

    let event_id = move || selected_event_id.get().unwrap_or_default();

    view! {
        <CalActionRow>
            <CalBtn
                label="Load exceptions"
                on_click=move |_| {
                    let id = event_id();
                    if id.is_empty() {
                        show_status(write_status, "Select a recurring event");
                        return;
                    }
                    let api = expect_context::<ApiClient>();
                    spawn_local(async move {
                        match api.event_exceptions(&id).await {
                            Ok(list) => {
                                set_exceptions.set(list.clone());
                                show_status(write_status, format!("{} exception(s)", list.len()));
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
        </CalActionRow>
        <CalDataList
            items=exceptions
            empty="No exceptions"
            row=move |ex: EventExceptionResponse| {
                let api = expect_context::<ApiClient>();
                let eid = event_id();
                let ex_id = ex.id.clone();
                view! {
                    <li class="cal-test-list-item">
                        {ex.original_start.clone()}
                        " cancelled="
                        {ex.is_cancelled.to_string()}
                        " "
                        <button
                            type="button"
                            class="cal-test-link"
                            on:click=move |_| {
                                let api = expect_context::<ApiClient>();
                                let eid = eid.clone();
                                let ex_id = ex_id.clone();
                                spawn_local(async move {
                                    match api.event_delete_exception(&eid, &ex_id).await {
                                        Ok(m) => show_status(write_status, m.message),
                                        Err(e) => show_status(write_status, api_err(e)),
                                    }
                                });
                            }
                        >
                            "Delete"
                        </button>
                    </li>
                }
            }
        />
        <CalField label="Original occurrence start">
            <CalInput value=original_start on_input=set_original_start />
        </CalField>
        <CalField label="Override start">
            <CalInput value=ex_start on_input=set_ex_start />
        </CalField>
        <CalField label="Override end">
            <CalInput value=ex_end on_input=set_ex_end />
        </CalField>
        <label class="cal-test-check">
            <input
                type="checkbox"
                prop:checked=move || cancelled.get()
                on:change=move |ev| set_cancelled.set(event_target_checked(&ev))
            />
            " Cancel occurrence"
        </label>
        <CalActionRow>
            <CalBtn
                label="Create exception"
                primary=true
                on_click=move |_| {
                    let id = event_id();
                    if id.is_empty() || original_start.get_untracked().is_empty() {
                        show_status(write_status, "Need event + original_start");
                        return;
                    }
                    let api = expect_context::<ApiClient>();
                    spawn_local(async move {
                        let body = CreateEventExceptionRequest {
                            original_start: original_start.get_untracked(),
                            start_at: opt_string(&ex_start.get_untracked()),
                            end_at: opt_string(&ex_end.get_untracked()),
                            title: None,
                            description: None,
                            location: None,
                            is_cancelled: cancelled.get_untracked(),
                        };
                        match api.event_create_exception(&id, &body).await {
                            Ok(_) => show_status(write_status, "Exception created"),
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
        </CalActionRow>
    }
}

#[component]
fn IcsSection(
    calendar_id: ReadSignal<Option<String>>,
    selected_event_id: ReadSignal<Option<String>>,
    write_status: WriteSignal<String>,
    on_reload: Callback<()>,
) -> impl IntoView {
    let api = expect_context::<ApiClient>();
    let file_input = NodeRef::<leptos::html::Input>::new();

    view! {
        <CalActionRow>
            <CalBtn
                label="Export calendar .ics"
                on_click=move |_| {
                    let Some(id) = calendar_id.get_untracked() else {
                        show_status(write_status, "Select a calendar first");
                        return;
                    };
                    let api = expect_context::<ApiClient>();
                    spawn_local(async move {
                        match api.calendar_export_ics(&id).await {
                            Ok(text) => {
                                download_text("calendar.ics", &text);
                                show_status(write_status, "Downloaded calendar.ics");
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
            <CalBtn
                label="Export event .ics"
                on_click=move |_| {
                    let Some(id) = selected_event_id.get_untracked() else {
                        show_status(write_status, "Select an event first");
                        return;
                    };
                    let api = expect_context::<ApiClient>();
                    spawn_local(async move {
                        match api.event_export_ics(&id).await {
                            Ok(text) => {
                                download_text("event.ics", &text);
                                show_status(write_status, "Downloaded event.ics");
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
        </CalActionRow>
        <input type="file" accept=".ics,text/calendar" class="cal-test-file" node_ref=file_input />
        <CalActionRow>
            <CalBtn
                label="Import .ics"
                primary=true
                on_click=move |_| {
                    let Some(cal_id) = calendar_id.get_untracked() else {
                        show_status(write_status, "Select a calendar first");
                        return;
                    };
                    let Some(input) = file_input.get() else {
                        show_status(write_status, "Choose a file first");
                        return;
                    };
                    let Some(files) = input.files() else {
                        return;
                    };
                    if files.length() == 0 {
                        show_status(write_status, "Choose a file first");
                        return;
                    };
                    let Some(file) = files.get(0) else {
                        return;
                    };
                    let api = expect_context::<ApiClient>();
                    spawn_local(async move {
                        match api.calendar_import_ics(&cal_id, file).await {
                            Ok(r) => {
                                show_status(write_status, format!("Imported {} events", r.imported));
                                on_reload.run(());
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
        </CalActionRow>
    }
}

#[component]
fn AiSection(
    calendar_id: ReadSignal<Option<String>>,
    write_status: WriteSignal<String>,
    on_reload: Callback<()>,
) -> impl IntoView {
    let (message, set_message) = signal("Schedule a team standup tomorrow at 10am".to_string());
    let (reply, set_reply) = signal(String::new());

    view! {
        <CalField label="Message">
            <CalTextarea value=message on_input=set_message rows=4 />
        </CalField>
        <CalActionRow>
            <CalBtn
                label="Ask AI"
                primary=true
                on_click=move |_| {
                    let Some(id) = calendar_id.get_untracked() else {
                        show_status(write_status, "Select a calendar first");
                        return;
                    };
                    let api = expect_context::<ApiClient>();
                    spawn_local(async move {
                        let body = CalendarAiAssistRequest {
                            message: message.get_untracked(),
                            timezone: "UTC".to_string(),
                            context_start: None,
                            context_end: None,
                        };
                        match api.calendar_ai_assist(&id, &body).await {
                            Ok(r) => {
                                set_reply.set(format!(
                                    "{}\n\nIntent: {} | Actions: {}",
                                    r.reply,
                                    r.intent,
                                    r.actions_executed.len()
                                ));
                                show_status(write_status, format!("AI ({})", r.model));
                                on_reload.run(());
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
        </CalActionRow>
        <CalFeedback message=reply />
    }
}

#[component]
fn InvitesSection(
    write_status: WriteSignal<String>,
    on_reload: Callback<()>,
) -> impl IntoView {
    let (cal_token, set_cal_token) = signal(String::new());
    let (event_token, set_event_token) = signal(String::new());

    view! {
        <CalField label="Calendar invite token">
            <CalInput value=cal_token on_input=set_cal_token />
        </CalField>
        <CalActionRow>
            <CalBtn
                label="Accept calendar invite"
                on_click=move |_| {
                    let token = cal_token.get_untracked();
                    let api = expect_context::<ApiClient>();
                    spawn_local(async move {
                        match api.calendar_invite_accept(&token).await {
                            Ok(m) => {
                                show_status(write_status, m.message);
                                on_reload.run(());
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
            <CalBtn
                label="Decline"
                on_click=move |_| {
                    let token = cal_token.get_untracked();
                    let api = expect_context::<ApiClient>();
                    spawn_local(async move {
                        match api.calendar_invite_decline(&token).await {
                            Ok(m) => show_status(write_status, m.message),
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
        </CalActionRow>
        <CalField label="Event invite token">
            <CalInput value=event_token on_input=set_event_token />
        </CalField>
        <CalActionRow>
            <CalBtn
                label="Accept event invite"
                on_click=move |_| {
                    let token = event_token.get_untracked();
                    let api = expect_context::<ApiClient>();
                    spawn_local(async move {
                        match api.event_invite_accept(&token).await {
                            Ok(m) => show_status(write_status, m.message),
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
            <CalBtn
                label="Decline"
                on_click=move |_| {
                    let token = event_token.get_untracked();
                    let api = expect_context::<ApiClient>();
                    spawn_local(async move {
                        match api.event_invite_decline(&token).await {
                            Ok(m) => show_status(write_status, m.message),
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                }
            />
        </CalActionRow>
    }
}