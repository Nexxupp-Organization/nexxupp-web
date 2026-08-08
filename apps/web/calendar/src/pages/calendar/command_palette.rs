use leptos::ev;
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::luna::parse_nl_command;
use super::view_state::NlCommandPreview;

use crate::api::EventResponse;
use crate::components::lucide::Sparkles;
use crate::i18n::translate;

const ICON: &str = "cal-lucide cal-lucide--sm";

const MIN_AI_QUERY_LEN: usize = 3;

#[allow(clippy::too_many_arguments)]
fn submit_command(
    query: &ReadSignal<String>,
    active: &ReadSignal<usize>,
    ai_busy: ReadSignal<bool>,
    nl_preview: &ReadSignal<Option<NlCommandPreview>>,
    actions: StoredValue<Vec<CommandAction>>,
    on_apply_nl: Callback<NlCommandPreview>,
    on_ai_query: Callback<String>,
    on_close: Callback<()>,
) {
    if ai_busy.get_untracked() {
        return;
    }
    if let Some(preview) = nl_preview.get_untracked() {
        on_apply_nl.run(preview);
        on_close.run(());
        return;
    }
    let q = query.get_untracked();
    actions.with_value(|menu| {
        let list = filter_command_actions(&q, menu);
        if let Some(action) = list.get(active.get_untracked()) {
            action.run.run(());
            on_close.run(());
        } else if q.trim().len() >= MIN_AI_QUERY_LEN {
            on_ai_query.run(q);
        }
    });
}

fn filter_command_actions(query: &str, actions: &[CommandAction]) -> Vec<CommandAction> {
    let q_lower = query.to_lowercase();
    actions
        .iter()
        .filter(|a| {
            q_lower.is_empty()
                // untrack so typing/filtering does not subscribe every action label
                // to the locale signal (avoids full list rebuild storms).
                || untrack(|| translate(a.label_key))
                    .to_lowercase()
                    .contains(&q_lower)
                || a.shortcut.to_lowercase().contains(&q_lower)
        })
        .cloned()
        .collect()
}

#[derive(Clone)]
pub struct CommandAction {
    pub label_key: &'static str,
    pub shortcut: &'static str,
    pub run: Callback<()>,
}

#[component]
pub fn CommandBar(
    open: ReadSignal<bool>,
    events: ReadSignal<Vec<EventResponse>>,
    on_close: Callback<()>,
    on_apply_nl: Callback<NlCommandPreview>,
    on_ai_query: Callback<String>,
    ai_busy: ReadSignal<bool>,
    ai_reply: ReadSignal<Option<String>>,
    actions: Vec<CommandAction>,
) -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let (active, set_active) = signal(0usize);
    let (nl_preview, set_nl_preview) = signal::<Option<NlCommandPreview>>(None);
    let input_ref = NodeRef::<leptos::html::Input>::new();
    let actions = StoredValue::new(actions);

    Effect::new(move |_| {
        if open.get() {
            set_query.set(String::new());
            set_active.set(0);
            set_nl_preview.set(None);
            spawn_local(async move {
                gloo_timers::future::TimeoutFuture::new(0).await;
                if let Some(el) = input_ref.get() {
                    let _ = el.focus();
                }
            });
        }
    });

    Effect::new(move |_| {
        if !open.get() {
            return;
        }
        let q = query.get();
        set_nl_preview.set(parse_nl_command(&q, &events.get()));
    });

    view! {
        <Show when=move || open.get()>
            <div
                class="cal-command-layer"
                on:click=move |_| on_close.run(())
            >
                <div
                    class="cal-command"
                    role="dialog"
                    aria-modal="true"
                    aria-label=move || translate("calendar.command.open")
                    on:click=|ev: ev::MouseEvent| ev.stop_propagation()
                    on:keydown=move |ev: ev::KeyboardEvent| {
                        match ev.key().as_str() {
                            "Escape" => on_close.run(()),
                            "ArrowDown" => {
                                ev.prevent_default();
                                let len = actions.with_value(|menu| {
                                    filter_command_actions(&query.get_untracked(), menu).len()
                                });
                                set_active.update(|i| *i = (*i + 1).min(len.saturating_sub(1)));
                            }
                            "ArrowUp" => {
                                ev.prevent_default();
                                set_active.update(|i| *i = i.saturating_sub(1));
                            }
                            "Enter" => {
                                ev.prevent_default();
                                submit_command(
                                    &query,
                                    &active,
                                    ai_busy,
                                    &nl_preview,
                                    actions,
                                    on_apply_nl,
                                    on_ai_query,
                                    on_close,
                                );
                            }
                            _ => {}
                        }
                    }
                >
                    <div class="cal-command-input-row">
                        <Sparkles class=format!("{ICON} cal-command-input-icon") />
                        <input
                            class="cal-command-input"
                            type="text"
                            node_ref=input_ref
                            placeholder=move || translate("calendar.command.placeholder")
                            prop:value=move || query.get()
                            on:input=move |ev| {
                                set_query.set(event_target_value(&ev));
                                set_active.set(0);
                            }
                            on:keydown=move |ev: ev::KeyboardEvent| {
                                if ev.key() == "Enter" {
                                    ev.stop_propagation();
                                    ev.prevent_default();
                                    submit_command(
                                        &query,
                                        &active,
                                        ai_busy,
                                        &nl_preview,
                                        actions,
                                        on_apply_nl,
                                        on_ai_query,
                                        on_close,
                                    );
                                }
                            }
                        />
                        <Show when=move || ai_busy.get()>
                            <span class="cal-command-input-status">
                                {move || translate("calendar.command.thinking")}
                            </span>
                        </Show>
                    </div>

                    <Show when=move || ai_reply.get().is_some()>
                        <p class="cal-command-note cal-command-note--reply" role="status">
                            {move || ai_reply.get().unwrap_or_default()}
                        </p>
                    </Show>

                    <Show when=move || nl_preview.get().is_some()>
                        {move || nl_preview.get().map(|p| {
                            view! {
                                <div class="cal-command-note cal-command-note--preview" role="status">
                                    <p class="cal-command-note-title">{p.summary}</p>
                                    <p class="cal-command-note-meta">
                                        {translate("calendar.command.preview")}
                                        " · "
                                        <span class="cal-command-ghost">{p.ghost_label}</span>
                                    </p>
                                </div>
                            }
                        })}
                    </Show>

                    <Show when=move || ai_reply.get().is_none() && !ai_busy.get()>
                        <div class="cal-command-list">
                            {move || actions.with_value(|menu| {
                                filter_command_actions(&query.get(), menu)
                                    .into_iter()
                                    .enumerate()
                                    .map(|(idx, action)| {
                                        let is_active = move || active.get() == idx;
                                        let run = action.run;
                                        let label_key = action.label_key;
                                        let shortcut = action.shortcut;
                                        view! {
                                            <button
                                                type="button"
                                                class="cal-command-item"
                                                class:cal-command-item--active=is_active
                                                on:click=move |_| {
                                                    run.run(());
                                                    on_close.run(());
                                                }
                                            >
                                                <span>{move || translate(label_key)}</span>
                                                <Show when=move || !shortcut.is_empty()>
                                                    <span class="cal-command-kbd">{shortcut}</span>
                                                </Show>
                                            </button>
                                        }
                                    })
                                    .collect_view()
                            })}
                        </div>
                    </Show>
                </div>
            </div>
        </Show>
    }
}
