use chrono::NaiveDate;
use leptos::prelude::*;

use crate::i18n::translate;

use super::forms::{
    CalActionRow, CalBtn, CalDataList, CalFeedback, CalField, CalInput, CalTextarea, download_text,
    opt_string, show_status,
};
use super::service::spawn_calendar;
use super::time::week_range;
use crate::api::ApiError;
use crate::api::{
    ActivityResponse, CalendarResponse, CreateEventExceptionRequest, CreateShareLinkRequest,
    EventExceptionResponse, EventResponse, InviteMemberRequest, MemberResponse, MemberRole,
    ShareLinkResponse, TransferOwnershipRequest, UpdateCalendarRequest, UpdateMemberRoleRequest,
};

fn api_err(e: ApiError) -> String {
    format!("Error: {e}")
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ToolsTab {
    Calendars,
    Events,
    Sharing,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CalAction {
    Settings,
    Search,
    Activities,
    Members,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EvAction {
    Exceptions,
    Ics,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ShareAction {
    Links,
    Invites,
}

fn short_id(id: &str) -> String {
    if id.len() <= 10 {
        id.to_string()
    } else {
        format!("{}…{}", &id[..4], &id[id.len().saturating_sub(4)..])
    }
}

#[component]
fn ActionNav<T>(
    items: &'static [(T, &'static str)],
    active: Signal<T>,
    on_select: Callback<T>,
) -> impl IntoView
where
    T: Copy + PartialEq + Send + Sync + 'static,
{
    view! {
        <nav class="cal-dev-actions-nav" aria-label="Tool actions">
            {items
                .iter()
                .copied()
                .map(|(value, label)| {
                    let is_on = move || active.get() == value;
                    view! {
                        <button
                            type="button"
                            class="cal-dev-action-item"
                            class:cal-dev-action-item--active=is_on
                            aria-current=move || is_on().then_some("true")
                            on:click=move |_| on_select.run(value)
                        >
                            {label}
                        </button>
                    }
                })
                .collect_view()}
        </nav>
    }
}

#[component]
pub fn CalendarToolsPanel(
    calendar_id: Signal<Option<String>>,
    calendars: ReadSignal<Vec<CalendarResponse>>,
    selected_event_id: ReadSignal<Option<String>>,
    week_start: ReadSignal<NaiveDate>,
    is_demo: Memo<bool>,
    on_calendars: Callback<Vec<CalendarResponse>>,
    on_events: Callback<Vec<EventResponse>>,
    on_reload: Callback<()>,
) -> impl IntoView {
    let (status, set_status) = signal(String::new());
    let (tab, set_tab) = signal(ToolsTab::Calendars);
    let (cal_action, set_cal_action) = signal(CalAction::Settings);
    let (ev_action, set_ev_action) = signal(EvAction::Exceptions);
    let (share_action, set_share_action) = signal(ShareAction::Links);

    let calendar_label = Signal::derive(move || {
        let Some(id) = calendar_id.get() else {
            return translate("calendar.tools.no_calendar");
        };
        calendars
            .get()
            .iter()
            .find(|c| c.id == id)
            .map(|c| c.name.clone())
            .unwrap_or_else(|| short_id(&id))
    });

    let event_label = Signal::derive(move || {
        selected_event_id
            .get()
            .map(|id| short_id(&id))
            .unwrap_or_else(|| translate("calendar.tools.no_event"))
    });

    // Clear status when switching tab/action so the panel stays readable.
    Effect::new(move |_| {
        let _ = (
            tab.get(),
            cal_action.get(),
            ev_action.get(),
            share_action.get(),
        );
        set_status.set(String::new());
    });

    view! {
        <div class="cal-dev-shell">
            <div class="cal-dev-meta">
                <span
                    class="cal-dev-badge"
                    class:cal-dev-badge--demo=move || is_demo.get()
                >
                    {move || if is_demo.get() { "Demo" } else { "Live" }}
                </span>
                <span class="cal-dev-meta-sep" aria-hidden="true">"·"</span>
                <span class="cal-dev-meta-item" title=move || calendar_label.get()>
                    {calendar_label}
                </span>
                <span class="cal-dev-meta-sep" aria-hidden="true">"·"</span>
                <span class="cal-dev-meta-item cal-dev-meta-item--muted" title=move || selected_event_id.get().unwrap_or_default()>
                    {event_label}
                </span>
            </div>

            <div class="cal-dev-tabs" role="tablist" aria-label=move || translate("calendar.tools.nav")>
                {[
                    (ToolsTab::Calendars, "Calendars"),
                    (ToolsTab::Events, "Events"),
                    (ToolsTab::Sharing, "Sharing"),
                ]
                .into_iter()
                .map(|(t, label)| {
                    let active = move || tab.get() == t;
                    view! {
                        <button
                            type="button"
                            role="tab"
                            class="cal-dev-tab"
                            class:cal-dev-tab--on=active
                            aria-selected=active
                            on:click=move |_| set_tab.set(t)
                        >
                            {label}
                        </button>
                    }
                })
                .collect_view()}
            </div>

            <div class="cal-dev-workspace">
                <Show when=move || tab.get() == ToolsTab::Calendars>
                    <div class="cal-dev-split">
                        <ActionNav
                            items=&[
                                (CalAction::Settings, "Settings"),
                                (CalAction::Search, "Search"),
                                (CalAction::Activities, "Activity"),
                                (CalAction::Members, "Members"),
                            ]
                            active=Signal::derive(move || cal_action.get())
                            on_select=Callback::new(move |a| set_cal_action.set(a))
                        />
                        <div class="cal-dev-pane">
                            <div class="cal-dev-pane-scroll">
                                <Show when=move || cal_action.get() == CalAction::Settings>
                                    <CalendarSettingsSection
                                        calendar_id=calendar_id
                                        write_status=set_status
                                        on_reload=on_reload
                                    />
                                </Show>
                                <Show when=move || cal_action.get() == CalAction::Search>
                                    <SearchPresenceSection
                                        calendar_id=calendar_id
                                        week_start=week_start
                                        write_status=set_status
                                        on_calendars=on_calendars
                                        on_events=on_events
                                    />
                                </Show>
                                <Show when=move || cal_action.get() == CalAction::Activities>
                                    <ActivitiesSection calendar_id=calendar_id write_status=set_status />
                                </Show>
                                <Show when=move || cal_action.get() == CalAction::Members>
                                    <MembersSection calendar_id=calendar_id write_status=set_status />
                                </Show>
                            </div>
                            <CalFeedback message=status />
                        </div>
                    </div>
                </Show>

                <Show when=move || tab.get() == ToolsTab::Events>
                    <div class="cal-dev-split">
                        <ActionNav
                            items=&[
                                (EvAction::Exceptions, "Exceptions"),
                                (EvAction::Ics, "ICS"),
                            ]
                            active=Signal::derive(move || ev_action.get())
                            on_select=Callback::new(move |a| set_ev_action.set(a))
                        />
                        <div class="cal-dev-pane">
                            <div class="cal-dev-pane-scroll">
                                <Show when=move || ev_action.get() == EvAction::Exceptions>
                                    <ExceptionsSection
                                        selected_event_id=selected_event_id
                                        write_status=set_status
                                    />
                                </Show>
                                <Show when=move || ev_action.get() == EvAction::Ics>
                                    <IcsSection
                                        calendar_id=calendar_id
                                        write_status=set_status
                                        on_reload=on_reload
                                    />
                                </Show>
                            </div>
                            <CalFeedback message=status />
                        </div>
                    </div>
                </Show>

                <Show when=move || tab.get() == ToolsTab::Sharing>
                    <div class="cal-dev-split">
                        <ActionNav
                            items=&[
                                (ShareAction::Links, "Links"),
                                (ShareAction::Invites, "Invites"),
                            ]
                            active=Signal::derive(move || share_action.get())
                            on_select=Callback::new(move |a| set_share_action.set(a))
                        />
                        <div class="cal-dev-pane">
                            <div class="cal-dev-pane-scroll">
                                <Show when=move || share_action.get() == ShareAction::Links>
                                    <ShareSection calendar_id=calendar_id write_status=set_status />
                                </Show>
                                <Show when=move || share_action.get() == ShareAction::Invites>
                                    <InvitesSection write_status=set_status on_reload=on_reload />
                                </Show>
                            </div>
                            <CalFeedback message=status />
                        </div>
                    </div>
                </Show>
            </div>
        </div>
    }
}

#[component]
fn CalendarSettingsSection(
    calendar_id: Signal<Option<String>>,
    write_status: WriteSignal<String>,
    on_reload: Callback<()>,
) -> impl IntoView {
    let (name, set_name) = signal(String::new());
    let (color, set_color) = signal(String::new());
    let (description, set_description) = signal(String::new());
    let (restore_id, set_restore_id) = signal(String::new());

    Effect::new(move |_| {
        let Some(id) = calendar_id.get() else {
            return;
        };
        spawn_calendar(move |svc| async move {
            if let Ok(cal) = svc.calendar_get(&id).await {
                set_name.set(cal.name);
                set_color.set(cal.color);
                set_description.set(cal.description.unwrap_or_default());
            }
        });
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
                on_click=Callback::new(move |_| {
                    let Some(id) = calendar_id.get_untracked() else {
                        show_status(write_status, "Select a calendar first");
                        return;
                    };
                    spawn_calendar(move |svc| async move {
                        let body = UpdateCalendarRequest {
                            name: Some(name.get_untracked()),
                            color: Some(color.get_untracked()),
                            description: opt_string(&description.get_untracked()),
                        };
                        match svc.calendar_update(&id, &body).await {
                            Ok(c) => {
                                show_status(write_status, format!("Updated: {}", c.name));
                                on_reload.run(());
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                })
            />
            <CalBtn
                label="Delete"
                on_click=Callback::new(move |_| {
                    let Some(id) = calendar_id.get_untracked() else {
                        show_status(write_status, "Select a calendar first");
                        return;
                    };
                    spawn_calendar(move |svc| async move {
                        match svc.calendar_delete(&id).await {
                            Ok(m) => {
                                show_status(write_status, m.message);
                                on_reload.run(());
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                })
            />
            <CalBtn
                label="Mark seen"
                on_click=Callback::new(move |_| {
                    let Some(id) = calendar_id.get_untracked() else {
                        show_status(write_status, "Select a calendar first");
                        return;
                    };
                    spawn_calendar(move |svc| async move {
                        match svc.calendar_mark_seen(&id).await {
                            Ok(m) => {
                                show_status(write_status, m.message);
                                on_reload.run(());
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                })
            />
        </CalActionRow>
        <CalField label="Restore calendar ID">
            <CalInput value=restore_id on_input=set_restore_id />
        </CalField>
        <CalActionRow>
            <CalBtn
                label="Restore"
                on_click=Callback::new(move |_| {
                    let id = restore_id.get_untracked();
                    if id.is_empty() {
                        show_status(write_status, "Enter a calendar ID");
                        return;
                    }
                    spawn_calendar(move |svc| async move {
                        match svc.calendar_restore(&id).await {
                            Ok(m) => {
                                show_status(write_status, m.message);
                                on_reload.run(());
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                })
            />
        </CalActionRow>
    }
}

#[component]
fn SearchPresenceSection(
    calendar_id: Signal<Option<String>>,
    week_start: ReadSignal<NaiveDate>,
    write_status: WriteSignal<String>,
    on_calendars: Callback<Vec<CalendarResponse>>,
    on_events: Callback<Vec<EventResponse>>,
) -> impl IntoView {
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
                on_click=Callback::new(move |_| {
                    let q = opt_string(&cal_search.get_untracked());
                    spawn_calendar(move |svc| async move {
                        match svc.calendar_list(q.as_deref()).await {
                            Ok(list) => {
                                show_status(
                                    write_status,
                                    format!("Found {} calendar(s)", list.len()),
                                );
                                on_calendars.run(list);
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                })
            />
        </CalActionRow>
        <CalField label="Search events (current week)">
            <CalInput value=event_search on_input=set_event_search />
        </CalField>
        <CalActionRow>
            <CalBtn
                label="Search events"
                on_click=Callback::new(move |_| {
                    let Some(id) = calendar_id.get_untracked() else {
                        show_status(write_status, "Select a calendar first");
                        return;
                    };
                    let week = week_start.get_untracked();
                    let (start, end) = week_range(week);
                    let q = opt_string(&event_search.get_untracked());
                    spawn_calendar(move |svc| async move {
                        match svc
                            .calendar_events(&id, &start, &end, q.as_deref())
                            .await
                        {
                            Ok(list) => {
                                show_status(write_status, format!("Found {} event(s)", list.len()));
                                on_events.run(list);
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                })
            />
            <CalBtn
                label="Online members"
                on_click=Callback::new(move |_| {
                    let Some(id) = calendar_id.get_untracked() else {
                        show_status(write_status, "Select a calendar first");
                        return;
                    };
                    spawn_calendar(move |svc| async move {
                        match svc.calendar_online_members(&id).await {
                            Ok(r) => {
                                set_online.set(format!("{} user(s): {:?}", r.count, r.user_ids));
                                show_status(write_status, "Loaded online members");
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                })
            />
        </CalActionRow>
        <CalFeedback message=online />
    }
}

#[component]
fn ActivitiesSection(
    calendar_id: Signal<Option<String>>,
    write_status: WriteSignal<String>,
) -> impl IntoView {
    let (activities, set_activities) = signal::<Vec<ActivityResponse>>(Vec::new());

    view! {
        <CalActionRow>
            <CalBtn
                label="Load activities"
                on_click=Callback::new(move |_| {
                    let Some(id) = calendar_id.get_untracked() else {
                        show_status(write_status, "Select a calendar first");
                        return;
                    };
                    spawn_calendar(move |svc| async move {
                        match svc.calendar_activities(&id).await {
                            Ok(list) => {
                                set_activities.set(list.clone());
                                show_status(write_status, format!("{} activit(ies)", list.len()));
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                })
            />
        </CalActionRow>
        <CalDataList
            items=activities
            empty="No activities loaded"
            row=|a| {
                view! {
                    <li class="cal-dev-list-item">
                        <span class="cal-dev-code">{a.action.clone()}</span>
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
    calendar_id: Signal<Option<String>>,
    write_status: WriteSignal<String>,
) -> impl IntoView {
    let (members, set_members) = signal::<Vec<MemberResponse>>(Vec::new());
    let (invite_email, set_invite_email) = signal(String::new());
    let (invite_username, set_invite_username) = signal(String::new());
    let (invite_user_id, set_invite_user_id) = signal(String::new());
    let (invite_role, set_invite_role) = signal("editor".to_string());
    let (transfer_user_id, set_transfer_user_id) = signal(String::new());
    let (user_query, set_user_query) = signal(String::new());
    let (user_hits, set_user_hits) = signal::<Vec<crate::api::UserSearchResult>>(Vec::new());

    let load = Callback::new(move |_| {
        let Some(id) = calendar_id.get_untracked() else {
            show_status(write_status, "Select a calendar first");
            return;
        };
        spawn_calendar(move |svc| async move {
            match svc.calendar_members(&id).await {
                Ok(list) => {
                    set_members.set(list.clone());
                    show_status(write_status, format!("{} member(s)", list.len()));
                }
                Err(e) => show_status(write_status, api_err(e)),
            }
        });
    });

    view! {
        <CalActionRow>
            <CalBtn label="Load members" on_click=load />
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
                    <li class="cal-dev-list-item">
                        <span>{m.email.clone()}</span>
                        " ("
                        {member_role}
                        ", "
                        {m.status.clone()}
                        ") "
                        <button
                            type="button"
                            class="cal-dev-link"
                            on:click=move |_| {
                                let Some(cal_id) = calendar_id.get_untracked() else { return };
                                let uid = uid_remove.clone();
                                spawn_calendar(move |svc| async move {
                                    match svc.calendar_remove_member(&cal_id, &uid).await {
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
                            class="cal-dev-link"
                            on:click=move |_| {
                                let Some(cal_id) = calendar_id.get_untracked() else { return };
                                let uid = uid_role.clone();
                                spawn_calendar(move |svc| async move {
                                    let body = UpdateMemberRoleRequest {
                                        role: MemberRole::Editor,
                                    };
                                    match svc.calendar_update_member_role(&cal_id, &uid, &body).await {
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
        <CalField label="Search users (username)">
            <CalInput value=user_query on_input=set_user_query />
        </CalField>
        <CalActionRow>
            <CalBtn
                label="Search users"
                on_click=Callback::new(move |_| {
                    let q = user_query.get_untracked();
                    if q.trim().is_empty() {
                        show_status(write_status, "Enter a username to search");
                        return;
                    }
                    spawn_calendar(move |svc| async move {
                        match svc.users_search(&q).await {
                            Ok(list) => {
                                set_user_hits.set(list.clone());
                                show_status(write_status, format!("{} user(s)", list.len()));
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                })
            />
        </CalActionRow>
        <CalDataList
            items=user_hits
            empty="No user search results"
            row=move |u: crate::api::UserSearchResult| {
                let uid = u.id.clone();
                let uname = u.username.clone();
                let uid_fill = uid.clone();
                let uname_fill = uname.clone();
                view! {
                    <li class="cal-dev-list-item">
                        <span class="cal-dev-code">{"@"}{uname.clone()}</span>
                        " · "
                        <code class="cal-dev-code">{uid.clone()}</code>
                        " "
                        <button
                            type="button"
                            class="cal-dev-link"
                            on:click=move |_| {
                                set_invite_user_id.set(uid_fill.clone());
                                set_invite_username.set(uname_fill.clone());
                                show_status(write_status, format!("Filled invite for @{uname_fill}"));
                            }
                        >
                            "Use for invite"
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
                on_click=Callback::new(move |_| {
                    let Some(id) = calendar_id.get_untracked() else {
                        show_status(write_status, "Select a calendar first");
                        return;
                    };
                    let role = if invite_role.get_untracked() == "viewer" {
                        MemberRole::Viewer
                    } else {
                        MemberRole::Editor
                    };
                    spawn_calendar(move |svc| async move {
                        let body = InviteMemberRequest {
                            email: opt_string(&invite_email.get_untracked()),
                            username: opt_string(&invite_username.get_untracked()),
                            user_id: opt_string(&invite_user_id.get_untracked()),
                            role,
                            max_uses: 1,
                            expires_in_hours: 48,
                        };
                        match svc.calendar_invite_member(&id, &body).await {
                            Ok(m) => show_status(write_status, m.message),
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                })
            />
        </CalActionRow>
        <CalField label="Transfer ownership to user ID">
            <CalInput value=transfer_user_id on_input=set_transfer_user_id />
        </CalField>
        <CalActionRow>
            <CalBtn
                label="Transfer ownership"
                on_click=Callback::new(move |_| {
                    let Some(id) = calendar_id.get_untracked() else {
                        show_status(write_status, "Select a calendar first");
                        return;
                    };
                    let uid = transfer_user_id.get_untracked();
                    if uid.is_empty() {
                        show_status(write_status, "Enter a user ID");
                        return;
                    }
                    spawn_calendar(move |svc| async move {
                        let body = TransferOwnershipRequest { user_id: uid };
                        match svc.calendar_transfer_ownership(&id, &body).await {
                            Ok(m) => show_status(write_status, m.message),
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                })
            />
        </CalActionRow>
    }
}

#[component]
fn ShareSection(
    calendar_id: Signal<Option<String>>,
    write_status: WriteSignal<String>,
) -> impl IntoView {
    let (links, set_links) = signal::<Vec<ShareLinkResponse>>(Vec::new());
    let (permission, set_permission) = signal("viewer".to_string());
    let (share_token, set_share_token) = signal(String::new());
    let (share_preview, set_share_preview) = signal(String::new());

    view! {
        <CalActionRow>
            <CalBtn
                label="List share links"
                on_click=Callback::new(move |_| {
                    let Some(id) = calendar_id.get_untracked() else {
                        show_status(write_status, "Select a calendar first");
                        return;
                    };
                    spawn_calendar(move |svc| async move {
                        match svc.calendar_share_links(&id).await {
                            Ok(list) => {
                                set_links.set(list.clone());
                                show_status(write_status, format!("{} link(s)", list.len()));
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                })
            />
            <CalBtn
                label="Share analytics"
                on_click=Callback::new(move |_| {
                    let Some(id) = calendar_id.get_untracked() else {
                        show_status(write_status, "Select a calendar first");
                        return;
                    };
                    spawn_calendar(move |svc| async move {
                        match svc.calendar_share_link_analytics(&id).await {
                            Ok(a) => {
                                set_links.set(a.links.clone());
                                show_status(
                                    write_status,
                                    format!(
                                        "{} links, {} uses",
                                        a.total_links, a.total_uses
                                    ),
                                );
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                })
            />
            <CalBtn
                label="Revoke all links"
                on_click=Callback::new(move |_| {
                    let Some(id) = calendar_id.get_untracked() else {
                        show_status(write_status, "Select a calendar first");
                        return;
                    };
                    spawn_calendar(move |svc| async move {
                        match svc.calendar_revoke_all_share_links(&id).await {
                            Ok(m) => {
                                set_links.set(Vec::new());
                                show_status(write_status, m.message);
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                })
            />
            <CalBtn
                label="Create link"
                primary=true
                on_click=Callback::new(move |_| {
                    let Some(id) = calendar_id.get_untracked() else {
                        show_status(write_status, "Select a calendar first");
                        return;
                    };
                    let perm = if permission.get_untracked() == "editor" {
                        MemberRole::Editor
                    } else {
                        MemberRole::Viewer
                    };
                    spawn_calendar(move |svc| async move {
                        let body = CreateShareLinkRequest {
                            permission: perm,
                            max_uses: 10,
                            expires_in_hours: Some(168),
                        };
                        match svc.calendar_create_share_link(&id, &body).await {
                            Ok(link) => {
                                show_status(
                                    write_status,
                                    format!("Created token: {}", link.token),
                                );
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                })
            />
        </CalActionRow>
        <CalField label="New link permission (editor/viewer)">
            <CalInput value=permission on_input=set_permission />
        </CalField>
        <CalDataList
            items=links
            empty="No share links loaded"
            row=move |link: ShareLinkResponse| {
                let link_id = link.id.clone();
                let token = link.token.clone();
                view! {
                    <li class="cal-dev-list-item">
                        <code class="cal-dev-code">{token}</code>
                        " ("
                        {link.permission.clone()}
                        ", uses "
                        {link.uses}
                        "/"
                        {link.max_uses}
                        ") "
                        <button
                            type="button"
                            class="cal-dev-link"
                            on:click=move |_| {
                                let Some(cal_id) = calendar_id.get_untracked() else { return };
                                let lid = link_id.clone();
                                spawn_calendar(move |svc| async move {
                                    match svc.calendar_delete_share_link(&cal_id, &lid).await {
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
                on_click=Callback::new(move |_| {
                    let token = share_token.get_untracked();
                    if token.is_empty() {
                        show_status(write_status, "Enter a token");
                        return;
                    }
                    spawn_calendar(move |svc| async move {
                        match svc.calendar_by_share_token(&token).await {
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
                })
            />
        </CalActionRow>
        <CalFeedback message=share_preview />
    }
}

#[component]
fn ExceptionsSection(
    selected_event_id: ReadSignal<Option<String>>,
    write_status: WriteSignal<String>,
) -> impl IntoView {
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
                on_click=Callback::new(move |_| {
                    let id = event_id();
                    if id.is_empty() {
                        show_status(write_status, "Select a recurring event");
                        return;
                    }
                    spawn_calendar(move |svc| async move {
                        match svc.event_exceptions(&id).await {
                            Ok(list) => {
                                set_exceptions.set(list.clone());
                                show_status(write_status, format!("{} exception(s)", list.len()));
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                })
            />
        </CalActionRow>
        <CalDataList
            items=exceptions
            empty="No exceptions"
            row=move |ex: EventExceptionResponse| {
                let eid = event_id();
                let ex_id = ex.id.clone();
                view! {
                    <li class="cal-dev-list-item">
                        {ex.original_start.clone()}
                        " cancelled="
                        {ex.is_cancelled.to_string()}
                        " "
                        <button
                            type="button"
                            class="cal-dev-link"
                            on:click=move |_| {
                                let eid = eid.clone();
                                let ex_id = ex_id.clone();
                                spawn_calendar(move |svc| async move {
                                    match svc.event_delete_exception(&eid, &ex_id).await {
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
        <label class="cal-dev-check">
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
                on_click=Callback::new(move |_| {
                    let id = event_id();
                    if id.is_empty() || original_start.get_untracked().is_empty() {
                        show_status(write_status, "Need event + original_start");
                        return;
                    }
                    spawn_calendar(move |svc| async move {
                        let body = CreateEventExceptionRequest {
                            original_start: original_start.get_untracked(),
                            start_at: opt_string(&ex_start.get_untracked()),
                            end_at: opt_string(&ex_end.get_untracked()),
                            title: None,
                            description: None,
                            location: None,
                            is_cancelled: cancelled.get_untracked(),
                        };
                        match svc.event_create_exception(&id, &body).await {
                            Ok(_) => show_status(write_status, "Exception created"),
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                })
            />
        </CalActionRow>
    }
}

#[component]
fn IcsSection(
    calendar_id: Signal<Option<String>>,
    write_status: WriteSignal<String>,
    on_reload: Callback<()>,
) -> impl IntoView {
    let file_input = NodeRef::<leptos::html::Input>::new();

    view! {
        <p class="cal-dev-hint">
            "Calendar-level import/export. Event .ics export lives on the event drawer."
        </p>
        <CalActionRow>
            <CalBtn
                label="Export calendar .ics"
                on_click=Callback::new(move |_| {
                    let Some(id) = calendar_id.get_untracked() else {
                        show_status(write_status, "Select a calendar first");
                        return;
                    };
                    spawn_calendar(move |svc| async move {
                        match svc.calendar_export_ics(&id).await {
                            Ok(text) => {
                                download_text("calendar.ics", &text);
                                show_status(write_status, "Downloaded calendar.ics");
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                })
            />
        </CalActionRow>
        <input type="file" accept=".ics,text/calendar" class="cal-dev-file" node_ref=file_input />
        <CalActionRow>
            <CalBtn
                label="Import .ics"
                primary=true
                on_click=Callback::new(move |_| {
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
                    spawn_calendar(move |svc| async move {
                        match svc.calendar_import_ics(&cal_id, file).await {
                            Ok(r) => {
                                show_status(write_status, format!("Imported {} events", r.imported));
                                on_reload.run(());
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                })
            />
        </CalActionRow>
    }
}

#[component]
fn InvitesSection(write_status: WriteSignal<String>, on_reload: Callback<()>) -> impl IntoView {
    let (cal_token, set_cal_token) = signal(String::new());
    let (event_token, set_event_token) = signal(String::new());

    view! {
        <CalField label="Calendar invite token">
            <CalInput value=cal_token on_input=set_cal_token />
        </CalField>
        <CalActionRow>
            <CalBtn
                label="Accept calendar invite"
                on_click=Callback::new(move |_| {
                    let token = cal_token.get_untracked();
                    spawn_calendar(move |svc| async move {
                        match svc.calendar_invite_accept(&token).await {
                            Ok(m) => {
                                show_status(write_status, m.message);
                                on_reload.run(());
                            }
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                })
            />
            <CalBtn
                label="Decline"
                on_click=Callback::new(move |_| {
                    let token = cal_token.get_untracked();
                    spawn_calendar(move |svc| async move {
                        match svc.calendar_invite_decline(&token).await {
                            Ok(m) => show_status(write_status, m.message),
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                })
            />
        </CalActionRow>
        <CalField label="Event invite token">
            <CalInput value=event_token on_input=set_event_token />
        </CalField>
        <CalActionRow>
            <CalBtn
                label="Accept event invite"
                on_click=Callback::new(move |_| {
                    let token = event_token.get_untracked();
                    spawn_calendar(move |svc| async move {
                        match svc.event_invite_accept(&token).await {
                            Ok(m) => show_status(write_status, m.message),
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                })
            />
            <CalBtn
                label="Decline"
                on_click=Callback::new(move |_| {
                    let token = event_token.get_untracked();
                    spawn_calendar(move |svc| async move {
                        match svc.event_invite_decline(&token).await {
                            Ok(m) => show_status(write_status, m.message),
                            Err(e) => show_status(write_status, api_err(e)),
                        }
                    });
                })
            />
        </CalActionRow>
    }
}
