use leptos::prelude::*;
use wasm_bindgen::JsCast;

/// Which overlay panel is currently open (at most one).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CalOverlay {
    None,
    Sidebar,
    Settings,
    Tools,
    Event,
}

#[derive(Clone, Copy)]
pub struct OverlayState {
    pub sidebar: RwSignal<bool>,
    pub settings: RwSignal<bool>,
    pub tools: RwSignal<bool>,
    pub event_open: RwSignal<bool>,
}

impl OverlayState {
    pub fn provide(
        sidebar: RwSignal<bool>,
        settings: RwSignal<bool>,
        tools: RwSignal<bool>,
        event_open: RwSignal<bool>,
    ) -> Self {
        let state = Self {
            sidebar,
            settings,
            tools,
            event_open,
        };
        provide_context(state);
        state
    }

    #[allow(dead_code)]
    pub fn use_ctx() -> Self {
        expect_context::<Self>()
    }

    /// Non-reactive snapshot (handlers / callbacks).
    pub fn active(&self) -> CalOverlay {
        if self.event_open.get_untracked() {
            CalOverlay::Event
        } else if self.settings.get_untracked() {
            CalOverlay::Settings
        } else if self.tools.get_untracked() {
            CalOverlay::Tools
        } else if self.sidebar.get_untracked() {
            CalOverlay::Sidebar
        } else {
            CalOverlay::None
        }
    }

    /// Reactive: any panel open. Must use `.get()` so derives re-run when panels toggle.
    pub fn any_open(&self) -> bool {
        self.event_open.get() || self.settings.get() || self.tools.get() || self.sidebar.get()
    }

    pub fn open_only(&self, panel: CalOverlay) {
        self.sidebar.set(panel == CalOverlay::Sidebar);
        self.settings.set(panel == CalOverlay::Settings);
        self.tools.set(panel == CalOverlay::Tools);
        self.event_open.set(panel == CalOverlay::Event);
    }

    pub fn close_topmost(&self) {
        match self.active() {
            CalOverlay::Event => self.event_open.set(false),
            CalOverlay::Settings => self.settings.set(false),
            CalOverlay::Tools => self.tools.set(false),
            CalOverlay::Sidebar => self.sidebar.set(false),
            CalOverlay::None => {}
        }
    }

    pub fn close_all(&self) {
        self.open_only(CalOverlay::None);
    }
}

#[component]
pub fn SharedOverlayBackdrop(open: Signal<bool>, on_close: Callback<()>) -> impl IntoView {
    view! {
        <div
            class="cal-popup-backdrop cal-popup-backdrop--shared"
            class:cal-popup-backdrop--open=move || open.get()
            // Only close when the scrim itself is clicked — not when a native
            // <select> dropdown closes and the mouseup lands on the dim layer.
            on:click=move |ev| {
                let Some(target) = ev.target() else {
                    return;
                };
                let Some(current) = ev.current_target() else {
                    return;
                };
                let Ok(target_el) = target.dyn_into::<web_sys::Element>() else {
                    return;
                };
                let Ok(current_el) = current.dyn_into::<web_sys::Element>() else {
                    return;
                };
                if target_el == current_el {
                    on_close.run(());
                }
            }
        ></div>
    }
}
