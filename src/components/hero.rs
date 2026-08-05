use leptos::prelude::*;

use crate::components::RevealButton;
use crate::i18n::{I18n, translate};

const HERO_IMAGE: &str = "/hero/hero.png";

// Match navbar shell: full width + same horizontal gutters (px-5 sm:px-6 md:px-8).
const SHELL: &str = "w-full max-w-none mx-auto px-5 sm:px-6 md:px-8";
const HEADER_Y: &str = "pt-16 sm:pt-20 md:pt-24 lg:pt-28 pb-8 sm:pb-10";
const STAGE_Y: &str = "pb-16 sm:pb-20 md:pb-24";

const HEADLINE: &str = "font-sans font-semibold text-[2rem] sm:text-[2.5rem] md:text-[2.875rem] lg:text-[3.25rem] xl:text-[3.5rem] leading-[1.1] sm:leading-[1.08] tracking-[-0.025em] text-ink max-w-[18ch] sm:max-w-[20ch] md:max-w-[22ch]";

#[component]
pub fn Hero() -> impl IntoView {
    let i18n = I18n::use_ctx();

    view! {
        <section class="relative w-full overflow-hidden">
            // Atmospheric orbs — soft brand-tinted decoration only
            <div class="pointer-events-none absolute inset-0 -z-10" aria-hidden="true">
                <div class="absolute -top-24 right-[-8%] h-[28rem] w-[28rem] rounded-full bg-[radial-gradient(circle_at_center,var(--color-orb-mint)_0%,transparent_68%)] opacity-70 blur-2xl"></div>
                <div class="absolute top-[20%] left-[-10%] h-[22rem] w-[22rem] rounded-full bg-[radial-gradient(circle_at_center,var(--color-orb-peach)_0%,transparent_70%)] opacity-50 blur-2xl"></div>
                <div class="absolute bottom-0 right-[20%] h-[18rem] w-[18rem] rounded-full bg-[radial-gradient(circle_at_center,var(--color-orb-lavender)_0%,transparent_72%)] opacity-40 blur-3xl"></div>
            </div>

            <div class=format!("relative z-10 {SHELL} {HEADER_Y}")>
                <div class="flex flex-col items-start gap-8 lg:flex-row lg:items-end lg:justify-between lg:gap-x-16">
                    <div class="min-w-0 shrink">
                        <h1 class=HEADLINE>
                            {move || translate(i18n.locale.get(), "home.hero.tagline_line1")}
                            <br />
                            {move || translate(i18n.locale.get(), "home.hero.tagline_line2")}
                            <br />
                            {move || translate(i18n.locale.get(), "home.hero.tagline_line3")}
                        </h1>
                    </div>

                    <RevealButton
                        href="/news".to_string()
                        label_key="home.hero.explore_news"
                        class="lg:mb-1.5"
                    />
                </div>
            </div>

            <div class=format!("relative z-10 {SHELL} {STAGE_Y}")>
                // Full image visible (natural 2:1) — no crop on desktop.
                <div class="relative overflow-hidden rounded-lg border border-hairline bg-surface-card">
                    // Crisp top edge on the dark canvas instead of an invisible drop shadow
                    <div
                        class="pointer-events-none absolute inset-x-0 top-0 z-10 h-px bg-gradient-to-r from-transparent via-white/15 to-transparent"
                        aria-hidden="true"
                    ></div>
                    <img
                        src=HERO_IMAGE
                        alt=move || translate(i18n.locale.get(), "home.hero.image_alt")
                        width="1200"
                        height="600"
                        class="block h-auto w-full object-contain object-center"
                    />
                </div>
            </div>
        </section>
    }
}
