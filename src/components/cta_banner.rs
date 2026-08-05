use leptos::prelude::*;

use crate::components::RevealButton;
use crate::i18n::{I18n, translate};

// Match navbar shell: full width + same horizontal gutters (px-5 sm:px-6 md:px-8).
const SHELL: &str = "w-full max-w-none mx-auto px-5 sm:px-6 md:px-8";
const SECTION_Y: &str = "pb-16 sm:pb-20 md:pb-24";

const HEADLINE: &str = "mx-auto max-w-[20ch] font-sans font-semibold text-[2rem] sm:text-[2.5rem] md:text-[2.875rem] leading-[1.1] tracking-[-0.025em] text-ink";

#[component]
pub fn CtaBanner() -> impl IntoView {
    let i18n = I18n::use_ctx();

    view! {
        <section class="relative w-full overflow-x-clip">
            <div class=format!("{SHELL} {SECTION_Y}")>
                <div class="relative overflow-hidden rounded-xl bg-surface-card">
                    // Atmospheric orbs — same soft brand-tinted decoration as the hero
                    <div class="pointer-events-none absolute inset-0" aria-hidden="true">
                        <div class="absolute left-1/2 top-0 h-[24rem] w-[36rem] -translate-x-1/2 -translate-y-1/2 rounded-full bg-[radial-gradient(circle_at_center,var(--color-orb-mint)_0%,transparent_70%)] opacity-40 blur-3xl"></div>
                        <div class="absolute bottom-[-10rem] left-[-6rem] h-[20rem] w-[20rem] rounded-full bg-[radial-gradient(circle_at_center,var(--color-orb-lavender)_0%,transparent_72%)] opacity-30 blur-3xl"></div>
                    </div>
                    // Crisp top edge on the dark canvas
                    <div
                        class="pointer-events-none absolute inset-x-0 top-0 z-10 h-px bg-gradient-to-r from-transparent via-white/15 to-transparent"
                        aria-hidden="true"
                    ></div>

                    <div class="relative z-10 px-5 py-16 text-center sm:py-20 md:py-24">
                        <h2 class=HEADLINE>
                            {move || translate(i18n.locale.get(), "home.cta.title")}
                        </h2>
                        <div class="mt-8 flex justify-center">
                            <RevealButton
                                href="/auth?tab=register".to_string()
                                label_key="nav.start"
                            />
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}
