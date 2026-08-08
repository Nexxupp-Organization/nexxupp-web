use leptos::prelude::*;

use crate::i18n::translate;

/// Split-screen auth layout: left emerald hero panel with onboarding steps,
/// right solid-black form panel. Mirrors the SaaS sign-up design language.
#[component]
pub fn AuthSplitShell(
    /// Active onboarding step: 1 = sign in, 2 = enable product, 3 = create calendar.
    active_step: u8,
    children: Children,
) -> impl IntoView {
    let steps: [(&'static str, u8); 3] = [
        ("calendar.gate.step1", 1),
        ("calendar.gate.step2", 2),
        ("calendar.gate.step3", 3),
    ];

    view! {
        <div class="auth-split">
            <aside class="auth-hero">
                <div class="auth-hero-copy">
                    <h1 class="auth-hero-title">{move || translate("calendar.gate.hero_title")}</h1>
                    <p class="auth-hero-sub">{move || translate("calendar.gate.hero_sub")}</p>
                </div>

                <div class="auth-steps">
                    {steps.into_iter().map(|(key, n)| {
                        let is_active = active_step == n;
                        view! {
                            <div class="auth-step" class:auth-step--active=is_active>
                                <span class="auth-step-num">{n}</span>
                                <span class="auth-step-label">{move || translate(key)}</span>
                            </div>
                        }
                    }).collect_view()}
                </div>
            </aside>

            <div class="auth-form">
                <div class="auth-panel">
                    {children()}
                </div>
            </div>
        </div>
    }
}

/// Standard form heading (title + supporting text) used inside the right panel.
#[component]
pub fn AuthFormHeading(title_key: &'static str, body_key: &'static str) -> impl IntoView {
    view! {
        <h2 class="auth-form-title">{move || translate(title_key)}</h2>
        <p class="auth-form-body">{move || translate(body_key)}</p>
    }
}
