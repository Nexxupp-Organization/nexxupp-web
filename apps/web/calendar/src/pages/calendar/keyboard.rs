use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

use super::view_state::{CalViewMode, GoPrefix};

pub struct KeyboardHandlers {
    pub on_days: Callback<i32>,
    pub on_days_preview: Callback<Option<i32>>,
    pub on_view: Callback<CalViewMode>,
    pub on_today: Callback<()>,
    pub on_prev: Callback<()>,
    pub on_next: Callback<()>,
    pub on_new_event: Callback<()>,
    pub on_command: Callback<()>,
    pub on_schedule_link: Callback<()>,
    pub on_conflict: Callback<()>,
    pub on_focus_mode: Callback<()>,
    pub on_go_prefix: Callback<GoPrefix>,
    pub on_go_today: Callback<()>,
    pub on_go_next_free: Callback<()>,
    pub on_go_conflict: Callback<()>,
    pub on_vim_scroll: Callback<i32>,
    pub on_escape: Callback<()>,
}

#[component]
pub fn CalendarKeyboard(
    enabled: Signal<bool>,
    command_open: ReadSignal<bool>,
    go_prefix: ReadSignal<GoPrefix>,
    vim_mode: ReadSignal<bool>,
    handlers: KeyboardHandlers,
) -> impl IntoView {
    Effect::new(move |_| {
        if !enabled.get() {
            return;
        }
        let Some(window) = web_sys::window() else {
            return;
        };
        let handlers = handlers.clone();

        let keydown = Closure::<dyn Fn(ev::KeyboardEvent)>::new(move |ev: ev::KeyboardEvent| {
            if command_open.get_untracked() {
                return;
            }
            let target = ev.target();
            let in_input = target
                .and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok())
                .map(|el| {
                    let tag = el.tag_name().to_lowercase();
                    tag == "input" || tag == "textarea" || el.is_content_editable()
                })
                .unwrap_or(false);
            if in_input {
                return;
            }

            let key = ev.key();
            let meta = ev.meta_key() || ev.ctrl_key();
            let shift = ev.shift_key();

            if meta && key.as_str() == "k" {
                ev.prevent_default();
                handlers.on_command.run(());
                return;
            }

            if go_prefix.get_untracked() == GoPrefix::Active {
                ev.prevent_default();
                match key.to_ascii_lowercase().as_str() {
                    "t" => handlers.on_go_today.run(()),
                    "n" => handlers.on_go_next_free.run(()),
                    "c" => handlers.on_go_conflict.run(()),
                    _ => handlers.on_go_prefix.run(GoPrefix::None),
                }
                handlers.on_go_prefix.run(GoPrefix::None);
                return;
            }

            if vim_mode.get_untracked() {
                match key.as_str() {
                    "j" => {
                        ev.prevent_default();
                        handlers.on_vim_scroll.run(1);
                        return;
                    }
                    "k" => {
                        ev.prevent_default();
                        handlers.on_vim_scroll.run(-1);
                        return;
                    }
                    _ => {}
                }
            }

            if key.len() == 1 {
                if let Some(d) = key.chars().next().and_then(|c| c.to_digit(10))
                    && (1..=9).contains(&d)
                {
                    ev.prevent_default();
                    if ev.repeat() {
                        handlers.on_days_preview.run(Some(d as i32));
                    } else {
                        handlers.on_days.run(d as i32);
                        handlers.on_days_preview.run(None);
                    }
                    return;
                }
                match key.to_ascii_lowercase().as_str() {
                    "g" => {
                        ev.prevent_default();
                        handlers.on_go_prefix.run(GoPrefix::Active);
                    }
                    "d" => {
                        ev.prevent_default();
                        handlers.on_view.run(CalViewMode::Day);
                    }
                    "w" => {
                        ev.prevent_default();
                        handlers.on_view.run(CalViewMode::Week);
                    }
                    "m" => {
                        ev.prevent_default();
                        handlers.on_view.run(CalViewMode::Month);
                    }
                    "f" if !shift => {
                        ev.prevent_default();
                        handlers.on_focus_mode.run(());
                    }
                    "t" => {
                        ev.prevent_default();
                        handlers.on_today.run(());
                    }
                    "n" | "c" => {
                        ev.prevent_default();
                        handlers.on_new_event.run(());
                    }
                    "s" => {
                        ev.prevent_default();
                        handlers.on_schedule_link.run(());
                    }
                    "b" => {
                        ev.prevent_default();
                        handlers.on_conflict.run(());
                    }
                    _ => {}
                }
            }

            if key.as_str() == "ArrowLeft" {
                ev.prevent_default();
                handlers.on_prev.run(());
            } else if key.as_str() == "ArrowRight" {
                ev.prevent_default();
                handlers.on_next.run(());
            } else if key.as_str() == "Escape" {
                handlers.on_days_preview.run(None);
                handlers.on_escape.run(());
            }
        });

        let keyup = Closure::<dyn Fn(ev::KeyboardEvent)>::new(move |ev: ev::KeyboardEvent| {
            if let Some(d) = ev.key().chars().next().and_then(|c| c.to_digit(10))
                && (1..=9).contains(&d)
            {
                handlers.on_days_preview.run(None);
            }
        });

        let _ =
            window.add_event_listener_with_callback("keydown", keydown.as_ref().unchecked_ref());
        let _ = window.add_event_listener_with_callback("keyup", keyup.as_ref().unchecked_ref());
        keydown.forget();
        keyup.forget();
    });

    view! { <span class="hidden" aria-hidden="true"></span> }
}

impl Clone for KeyboardHandlers {
    fn clone(&self) -> Self {
        Self {
            on_days: self.on_days,
            on_days_preview: self.on_days_preview,
            on_view: self.on_view,
            on_today: self.on_today,
            on_prev: self.on_prev,
            on_next: self.on_next,
            on_new_event: self.on_new_event,
            on_command: self.on_command,
            on_schedule_link: self.on_schedule_link,
            on_conflict: self.on_conflict,
            on_focus_mode: self.on_focus_mode,
            on_go_prefix: self.on_go_prefix,
            on_go_today: self.on_go_today,
            on_go_next_free: self.on_go_next_free,
            on_go_conflict: self.on_go_conflict,
            on_vim_scroll: self.on_vim_scroll,
            on_escape: self.on_escape,
        }
    }
}
