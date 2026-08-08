use leptos::prelude::*;

#[component]
pub fn CalendarShell(children: Children) -> impl IntoView {
    view! {
        <div class="cal-app h-screen min-h-0 flex flex-col overflow-hidden bg-canvas text-body selection:bg-surface-card selection:text-ink">
            <main class="flex-1 min-h-0 flex flex-col overflow-hidden">
                {children()}
            </main>
        </div>
    }
}
