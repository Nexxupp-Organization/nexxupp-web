use leptos::prelude::*;

use crate::i18n::{I18n, translate};

#[component]
pub fn AboutPage() -> impl IntoView {
    let i18n = I18n::use_ctx();

    view! {
        <section class="relative w-full overflow-hidden">
            <div class="pointer-events-none absolute inset-0 -z-0" aria-hidden="true">
                <div class="absolute -top-24 right-[-8%] h-[28rem] w-[28rem] rounded-full bg-[radial-gradient(circle_at_center,var(--color-orb-mint)_0%,transparent_68%)] opacity-50 blur-2xl"></div>
                <div class="absolute top-[30%] left-[-10%] h-[22rem] w-[22rem] rounded-full bg-[radial-gradient(circle_at_center,var(--color-orb-peach)_0%,transparent_70%)] opacity-40 blur-2xl"></div>
                <div class="absolute bottom-[10%] right-[20%] h-[18rem] w-[18rem] rounded-full bg-[radial-gradient(circle_at_center,var(--color-orb-lavender)_0%,transparent_72%)] opacity-30 blur-3xl"></div>
            </div>

            <div class="w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px] pt-12 sm:pt-16 md:pt-20 relative z-10">
                <header class="mx-auto max-w-3xl text-center pt-4 sm:pt-8 md:pt-12 pb-10 sm:pb-12 md:pb-14">
                    <p class="text-[14px] font-medium tracking-tight text-white mb-4 sm:mb-5">
                        {move || translate(i18n.locale.get(), "company.label")}
                    </p>
                    <h1 class="text-[2rem] sm:text-[2.5rem] md:text-[3rem] lg:text-[4rem] font-semibold leading-[1.1] tracking-[-0.02em] text-hero mb-4 sm:mb-5">
                        {move || translate(i18n.locale.get(), "company.about")}
                    </h1>
                    <p class="mx-auto max-w-2xl text-[17px] font-light leading-relaxed text-white">
                        {move || translate(i18n.locale.get(), "company.mission")}
                    </p>
                </header>
            </div>

            <div class="w-full max-w-none mx-auto px-5 sm:px-6 md:px-8 relative z-10">
                <div class="overflow-hidden rounded-lg border border-hairline bg-surface-card shadow-[0_4px_24px_rgba(0,0,0,0.35)] mb-16 sm:mb-20">
                    <img
                        src="https://res.cloudinary.com/dzulab559/image/upload/v1785077580/Mystic_Peak_Amidst_Autumnal_Forest_aamkch.png"
                        alt="Nexxupp"
                        width="1200"
                        height="600"
                        class="block h-auto w-full object-contain object-center"
                    />
                </div>
            </div>

            <div class="w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px] flex justify-center pb-16 sm:pb-20 relative z-10">
                <a href="/news/nws-natural-workflow-system-preview" class="inline-flex items-center justify-center h-11 px-6 rounded-full text-sm font-semibold bg-white text-black hover:bg-white/90 transition-colors">
                    Learn more
                </a>
            </div>

            <div class="w-full max-w-none mx-auto px-5 sm:px-6 md:px-8 mb-16 sm:mb-20 relative z-10">
                <div class="max-w-4xl">
                    <span class="inline-block text-xs font-medium tracking-[0.08em] uppercase text-white mb-4">Philosophy</span>
                    <h2 class="font-semibold text-[54px] leading-[1.1] tracking-[-0.02em] text-white mb-8">
                        "Our vision"
                    </h2>
                    <div class="space-y-6">
                        <p class="text-[17px] font-light leading-relaxed text-white max-w-3xl">
                            We believe AI&apos;s biggest limitation isn&apos;t intelligence, <strong class="font-medium bg-white/10 px-1 rounded-[3px]">it&apos;s memory</strong>. Today&apos;s models can reason, write, and solve problems better than ever &mdash; but the moment a conversation ends, <strong class="font-medium bg-white/10 px-1 rounded-[3px]">all of that understanding disappears with it</strong>. You&apos;re left starting over, re-explaining context you&apos;ve already given a dozen times before.
                        </p>
                    </div>
                </div>
            </div>
        </section>
    }
}
