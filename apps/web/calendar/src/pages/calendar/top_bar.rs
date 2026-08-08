use leptos::ev;
use leptos::prelude::*;

use super::view_state::CalViewMode;
use crate::auth_session::AuthSession;
use crate::components::AccountMenu;
use crate::components::lucide::{
    Check, ChevronDown, ChevronLeft, ChevronRight, PanelLeft, Plus, Settings, Sparkles, Wrench,
};
use crate::i18n::translate;

const ICON: &str = "cal-lucide";
const ICON_SM: &str = "cal-lucide cal-lucide--sm";

#[derive(Clone, Copy, PartialEq, Eq)]
enum TopBarMenu {
    Format,
}

#[component]
fn ViewDropdown(
    view_mode: ReadSignal<CalViewMode>,
    num_days: Signal<i32>,
    open_menu: ReadSignal<Option<TopBarMenu>>,
    set_open_menu: WriteSignal<Option<TopBarMenu>>,
    overlay_open: Signal<bool>,
    on_set_view: Callback<CalViewMode>,
    on_set_week_days: Callback<i32>,
) -> impl IntoView {
    let open = move || open_menu.get() == Some(TopBarMenu::Format);

    Effect::new(move |_| {
        if overlay_open.get() {
            set_open_menu.set(None);
        }
    });

    view! {
        <div class="cal-nc-view-dropdown">
            <button
                type="button"
                class="cal-nc-topbar-chip"
                class:cal-nc-topbar-chip--open=open
                aria-haspopup="listbox"
                aria-expanded=open
                aria-label=move || translate("calendar.view.label")
                on:click=move |_| {
                    set_open_menu.set(if open_menu.get_untracked() == Some(TopBarMenu::Format) {
                        None
                    } else {
                        Some(TopBarMenu::Format)
                    });
                }
            >
                <span class="cal-nc-topbar-chip-label">
                    {move || translate(view_mode.get().short_label_key())}
                </span>
                <ChevronDown class=format!("{ICON_SM} cal-nc-topbar-chip-chevron") />
            </button>

            <Show when=open>
                <button
                    type="button"
                    class="cal-nc-view-dropdown-dismiss"
                    aria-hidden="true"
                    tabindex="-1"
                    on:click=move |_| set_open_menu.set(None)
                />
                <div
                    class="cal-nc-view-dropdown-menu"
                    role="listbox"
                    aria-label=move || translate("calendar.view.label")
                    tabindex="-1"
                    on:keydown=move |ev: ev::KeyboardEvent| {
                        if ev.key() == "Escape" {
                            set_open_menu.set(None);
                        }
                    }
                >
                    <p class="cal-nc-view-dropdown-head">{move || translate("calendar.view.label")}</p>
                    {CalViewMode::ALL.into_iter().map(|mode| {
                        let is_active = move || view_mode.get() == mode;
                        view! {
                            <>
                                <button
                                    type="button"
                                    role="option"
                                    aria-selected=is_active
                                    class="cal-nc-view-dropdown-item"
                                    class:cal-nc-view-dropdown-item--active=is_active
                                    on:click=move |_| {
                                        on_set_view.run(mode);
                                        set_open_menu.set(None);
                                    }
                                >
                                    <span>{move || translate(mode.label_key())}</span>
                                    <Show when=is_active>
                                        <Check class=format!("{ICON_SM} cal-nc-view-dropdown-check") />
                                    </Show>
                                </button>
                                {(mode == CalViewMode::Week).then(move || {
                                    let nd = num_days.get();
                                    view! {
                                        <div class="cal-nc-view-dropdown-sub">
                                            <button
                                                type="button"
                                                role="option"
                                                class="cal-nc-view-dropdown-sub-item"
                                                class:cal-nc-view-dropdown-sub-item--active=move || nd == 5
                                                aria-selected=move || nd == 5
                                                on:click=move |_| {
                                                    on_set_week_days.run(5);
                                                    set_open_menu.set(None);
                                                }
                                            >
                                                <span>{move || translate("calendar.view.five_days")}</span>
                                                <Show when=move || nd == 5>
                                                    <Check class=format!("{ICON_SM} cal-nc-view-dropdown-check") />
                                                </Show>
                                            </button>
                                            <button
                                                type="button"
                                                role="option"
                                                class="cal-nc-view-dropdown-sub-item"
                                                class:cal-nc-view-dropdown-sub-item--active=move || nd == 7
                                                aria-selected=move || nd == 7
                                                on:click=move |_| {
                                                    on_set_week_days.run(7);
                                                    set_open_menu.set(None);
                                                }
                                            >
                                                <span>{move || translate("calendar.view.seven_days")}</span>
                                                <Show when=move || nd == 7>
                                                    <Check class=format!("{ICON_SM} cal-nc-view-dropdown-check") />
                                                </Show>
                                            </button>
                                        </div>
                                    }
                                })}
                            </>
                        }
                    }).collect_view()}
                </div>
            </Show>
        </div>
    }
}

#[component]
pub fn TopBar(
    session: AuthSession,
    range_title: Signal<String>,
    today_label: Signal<String>,
    view_mode: ReadSignal<CalViewMode>,
    num_days: Signal<i32>,
    shift_delta: Signal<i32>,
    sidebar_open: ReadSignal<bool>,
    settings_open: ReadSignal<bool>,
    tools_open: ReadSignal<bool>,
    overlay_open: Signal<bool>,
    on_shift_range: Callback<i32>,
    on_go_today: Callback<()>,
    on_set_view: Callback<CalViewMode>,
    on_set_week_days: Callback<i32>,
    on_create_event: Callback<()>,
    on_open_command: Callback<()>,
    on_toggle_sidebar: Callback<()>,
    on_toggle_settings: Callback<()>,
    on_toggle_tools: Callback<()>,
) -> impl IntoView {
    let (open_menu, set_open_menu) = signal::<Option<TopBarMenu>>(None);

    view! {
        <header class="cal-nc-topbar">
            <div class="cal-nc-topbar-left">
                <button
                    type="button"
                    id="cal-nav-trigger"
                    class="cal-nc-topbar-icon-btn"
                    class:cal-nc-topbar-icon-btn--active=move || sidebar_open.get()
                    aria-expanded=move || sidebar_open.get()
                    aria-controls="cal-nav-panel"
                    aria-label=move || translate("calendar.sidebar.toggle")
                    on:click=move |_| on_toggle_sidebar.run(())
                >
                    <PanelLeft class=ICON />
                </button>
                <h1 class="cal-nc-topbar-title">{move || range_title.get()}</h1>
            </div>

            <div class="cal-nc-topbar-center">
                <nav class="cal-nc-topbar-nav" aria-label=move || translate("calendar.nav.label")>
                    <button
                        type="button"
                        class="cal-nc-topbar-icon-btn cal-nc-topbar-nav-btn"
                        on:click=move |_| on_shift_range.run(-shift_delta.get_untracked())
                        aria-label=move || translate("calendar.prev_week")
                    >
                        <ChevronLeft class=ICON />
                    </button>
                    <button
                        type="button"
                        class="cal-nc-topbar-btn-white cal-nc-topbar-btn-white--sm"
                        on:click=move |_| on_go_today.run(())
                    >
                        {move || today_label.get()}
                    </button>
                    <button
                        type="button"
                        class="cal-nc-topbar-icon-btn cal-nc-topbar-nav-btn"
                        on:click=move |_| on_shift_range.run(shift_delta.get_untracked())
                        aria-label=move || translate("calendar.next_week")
                    >
                        <ChevronRight class=ICON />
                    </button>
                </nav>

                <ViewDropdown
                    view_mode=view_mode
                    num_days=num_days
                    open_menu=open_menu
                    set_open_menu=set_open_menu
                    overlay_open=overlay_open
                    on_set_view=on_set_view
                    on_set_week_days=on_set_week_days
                />
            </div>

            <div class="cal-nc-topbar-actions">
                <button
                    type="button"
                    class="cal-nc-topbar-icon-btn"
                    aria-label=move || translate("calendar.command.open")
                    title=move || translate("calendar.command.open")
                    on:click=move |_| on_open_command.run(())
                >
                    <Sparkles class=ICON />
                </button>

                <span class="cal-nc-topbar-actions-divider" aria-hidden="true"></span>

                <button
                    type="button"
                    class="cal-nc-topbar-btn-white"
                    on:click=move |_| on_create_event.run(())
                >
                    <Plus class="cal-lucide cal-lucide--on-dark" />
                    <span class="cal-nc-topbar-btn-white-label">{move || translate("calendar.new_event")}</span>
                </button>

                <button
                    type="button"
                    class="cal-nc-topbar-icon-btn cal-nc-topbar-icon-btn--muted"
                    class:cal-nc-topbar-icon-btn--active=move || tools_open.get()
                    aria-expanded=move || tools_open.get()
                    aria-label=move || translate("calendar.tools_show")
                    title=move || translate("calendar.tools_show")
                    on:click=move |_| on_toggle_tools.run(())
                >
                    <Wrench class=ICON />
                </button>

                <button
                    type="button"
                    class="cal-nc-topbar-icon-btn"
                    class:cal-nc-topbar-icon-btn--active=move || settings_open.get()
                    aria-expanded=move || settings_open.get()
                    aria-label=move || translate("calendar.settings.toggle")
                    title=move || translate("calendar.settings.toggle")
                    on:click=move |_| on_toggle_settings.run(())
                >
                    <Settings class=ICON />
                </button>

                <AccountMenu session=session overlay_open=overlay_open />
            </div>
        </header>
    }
}
