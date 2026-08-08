use std::cell::Cell;
use std::collections::HashSet;

use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use leptos::task::spawn_local;

thread_local! {
    static TOAST_SEQ: Cell<u64> = const { Cell::new(0) };
}

fn next_toast_id() -> u64 {
    TOAST_SEQ.with(|c| {
        let n = c.get().wrapping_add(1);
        c.set(n);
        n
    })
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ToastKind {
    Info,
    Success,
    Undo,
    Sync,
    Error,
}

#[derive(Clone)]
pub struct ToastItem {
    pub id: u64,
    pub message: String,
    pub kind: ToastKind,
    pub undo: Option<Callback<()>>,
    pub undo_ms: u32,
}

#[derive(Clone, Copy)]
pub struct ToastBus {
    toasts: ReadSignal<Vec<ToastItem>>,
    set_toasts: WriteSignal<Vec<ToastItem>>,
}

impl ToastBus {
    pub fn provide() -> Self {
        let (toasts, set_toasts) = signal(Vec::<ToastItem>::new());
        let bus = Self { toasts, set_toasts };
        provide_context(bus);
        bus
    }

    pub fn use_ctx() -> Self {
        expect_context::<Self>()
    }

    pub fn show(&self, message: impl Into<String>) {
        self.push(ToastItem {
            id: next_toast_id(),
            message: message.into(),
            kind: ToastKind::Info,
            undo: None,
            undo_ms: 2000,
        });
    }

    pub fn error(&self, message: impl Into<String>) {
        self.push(ToastItem {
            id: next_toast_id(),
            message: message.into(),
            kind: ToastKind::Error,
            undo: None,
            undo_ms: 4000,
        });
    }

    pub fn success(&self, message: impl Into<String>) {
        self.push(ToastItem {
            id: next_toast_id(),
            message: message.into(),
            kind: ToastKind::Success,
            undo: None,
            undo_ms: 2000,
        });
    }

    #[allow(dead_code)]
    pub fn sync_status(&self, message: impl Into<String>) {
        self.push(ToastItem {
            id: next_toast_id(),
            message: message.into(),
            kind: ToastKind::Sync,
            undo: None,
            undo_ms: 2000,
        });
    }

    pub fn undo(&self, message: impl Into<String>, on_undo: Callback<()>) {
        self.push(ToastItem {
            id: next_toast_id(),
            message: message.into(),
            kind: ToastKind::Undo,
            undo: Some(on_undo),
            undo_ms: 8000,
        });
    }

    fn push(&self, item: ToastItem) {
        self.set_toasts.update(|list| {
            list.push(item);
            while list.len() > 3 {
                list.remove(0);
            }
        });
    }

    pub fn dismiss(&self, id: u64) {
        self.set_toasts.update(|list| list.retain(|t| t.id != id));
    }
}

#[component]
pub fn ToastLayer() -> impl IntoView {
    let bus = ToastBus::use_ctx();
    let scheduled = StoredValue::new(HashSet::<u64>::new());

    Effect::new(move |_| {
        for item in bus.toasts.get() {
            if scheduled.with_value(|s| s.contains(&item.id)) {
                continue;
            }
            scheduled.update_value(|s| {
                s.insert(item.id);
            });
            let id = item.id;
            let ms = item.undo_ms;
            let bus = bus;
            spawn_local(async move {
                TimeoutFuture::new(ms).await;
                bus.dismiss(id);
                scheduled.update_value(|s| {
                    s.remove(&id);
                });
            });
        }
    });

    view! {
        <div class="cal-toast-layer" aria-live="polite" aria-relevant="additions">
            {move || {
                let items = bus.toasts.get();
                let len = items.len();
                items.into_iter().enumerate().map(|(idx, item)| {
                    let id = item.id;
                    let message = item.message.clone();
                    let kind = item.kind;
                    let undo = item.undo;
                    let undo_ms = item.undo_ms;
                    let stack_idx = len.saturating_sub(1).saturating_sub(idx);
                    let show_icon = kind == ToastKind::Success || kind == ToastKind::Error;
                    view! {
                        <div
                            class="cal-toast"
                            class:cal-toast--success=kind == ToastKind::Success
                            class:cal-toast--undo=kind == ToastKind::Undo
                            class:cal-toast--sync=kind == ToastKind::Sync
                            class:cal-toast--error=kind == ToastKind::Error
                            style=format!("--toast-stack: {stack_idx}")
                        >
                            {show_icon.then(|| {
                                if kind == ToastKind::Success {
                                    view! {
                                        <span class="cal-toast-icon" aria-hidden="true">
                                            <svg viewBox="0 0 16 16" fill="none">
                                                <path
                                                    d="M3.5 8.5 6.5 11.5 12.5 4.5"
                                                    stroke="currentColor"
                                                    stroke-width="1.5"
                                                    stroke-linecap="round"
                                                    stroke-linejoin="round"
                                                />
                                            </svg>
                                        </span>
                                    }.into_any()
                                } else {
                                    view! {
                                        <span class="cal-toast-icon" aria-hidden="true">
                                            <svg viewBox="0 0 16 16" fill="none">
                                                <circle cx="8" cy="8" r="6.25" stroke="currentColor" stroke-width="1.5"/>
                                                <path d="M8 5v3.5M8 11h.01" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
                                            </svg>
                                        </span>
                                    }.into_any()
                                }
                            })}
                            <span class="cal-toast-text">{message}</span>
                            {undo.map(|u| view! {
                                <button
                                    type="button"
                                    class="cal-toast-undo"
                                    on:click=move |_| {
                                        u.run(());
                                        bus.dismiss(id);
                                    }
                                >
                                    "Undo"
                                </button>
                            })}
                            {(kind == ToastKind::Undo).then(|| view! {
                                <div class="cal-toast-progress" style=format!("animation-duration: {undo_ms}ms")></div>
                            })}
                        </div>
                    }
                }).collect_view()
            }}
        </div>
    }
}
