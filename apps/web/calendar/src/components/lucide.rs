//! Lucide icons matching [Rust/UI Icons](https://rust-ui.com/icons) — same SVGs, Leptos 0.7 compatible.

use leptos::prelude::*;

#[component]
fn LucideSvg(#[prop(into, optional)] class: String, children: Children) -> impl IntoView {
    view! {
        <svg
            class=class
            xmlns="http://www.w3.org/2000/svg"
            width="24"
            height="24"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
        >
            {children()}
        </svg>
    }
}

#[component]
pub fn ChevronLeft(#[prop(into, optional)] class: String) -> impl IntoView {
    view! {
        <LucideSvg class=class>
            <path d="m15 18-6-6 6-6"/>
        </LucideSvg>
    }
}

#[component]
pub fn ChevronRight(#[prop(into, optional)] class: String) -> impl IntoView {
    view! {
        <LucideSvg class=class>
            <path d="m9 18 6-6-6-6"/>
        </LucideSvg>
    }
}

#[component]
pub fn GripVertical(#[prop(into, optional)] class: String) -> impl IntoView {
    view! {
        <LucideSvg class=class>
            <circle cx="9" cy="12" r="1"/>
            <circle cx="9" cy="5" r="1"/>
            <circle cx="9" cy="19" r="1"/>
            <circle cx="15" cy="12" r="1"/>
            <circle cx="15" cy="5" r="1"/>
            <circle cx="15" cy="19" r="1"/>
        </LucideSvg>
    }
}

#[component]
pub fn Check(#[prop(into, optional)] class: String) -> impl IntoView {
    view! {
        <LucideSvg class=class>
            <path d="M20 6 9 17l-5-5"/>
        </LucideSvg>
    }
}

#[component]
pub fn Plus(#[prop(into, optional)] class: String) -> impl IntoView {
    view! {
        <LucideSvg class=class>
            <path d="M5 12h14"/>
            <path d="M12 5v14"/>
        </LucideSvg>
    }
}

#[component]
pub fn X(#[prop(into, optional)] class: String) -> impl IntoView {
    view! {
        <LucideSvg class=class>
            <path d="M18 6 6 18"/>
            <path d="m6 6 12 12"/>
        </LucideSvg>
    }
}

#[component]
pub fn PanelLeft(#[prop(into, optional)] class: String) -> impl IntoView {
    view! {
        <LucideSvg class=class>
            <rect x="3" y="3" width="18" height="18" rx="2"/>
            <path d="M9 3v18"/>
        </LucideSvg>
    }
}

#[component]
pub fn ChevronDown(#[prop(into, optional)] class: String) -> impl IntoView {
    view! {
        <LucideSvg class=class>
            <path d="m6 9 6 6 6-6"/>
        </LucideSvg>
    }
}

#[component]
pub fn Settings(#[prop(into, optional)] class: String) -> impl IntoView {
    view! {
        <LucideSvg class=class>
            <path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z"/>
            <circle cx="12" cy="12" r="3"/>
        </LucideSvg>
    }
}

#[component]
pub fn Wrench(#[prop(into, optional)] class: String) -> impl IntoView {
    view! {
        <LucideSvg class=class>
            <path d="M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.77-3.77a6 6 0 0 1-7.94 7.94l-6.91 6.91a2.12 2.12 0 0 1-3-3l6.91-6.91a6 6 0 0 1 7.94-7.94l-3.76 3.76z"/>
        </LucideSvg>
    }
}

#[component]
pub fn Sparkles(#[prop(into, optional)] class: String) -> impl IntoView {
    view! {
        <LucideSvg class=class>
            <path d="M9.937 15.5A2 2 0 0 0 8.5 14.063l-6.135-1.582a.5.5 0 0 1 0-.962L8.5 9.936A2 2 0 0 0 9.937 8.5l1.582-6.135a.5.5 0 0 1 .963 0L14.063 8.5A2 2 0 0 0 15.5 9.937l6.135 1.581a.5.5 0 0 1 0 .964L15.5 14.063a2 2 0 0 0-1.437 1.437l-1.582 6.135a.5.5 0 0 1-.963 0z"/>
            <path d="M20 3v4"/><path d="M22 5h-4"/><path d="M4 17v2"/><path d="M5 18H3"/>
        </LucideSvg>
    }
}

#[component]
pub fn LogOut(#[prop(into, optional)] class: String) -> impl IntoView {
    view! {
        <LucideSvg class=class>
            <path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"/>
            <polyline points="16 17 21 12 16 7"/>
            <line x1="21" x2="9" y1="12" y2="12"/>
        </LucideSvg>
    }
}
