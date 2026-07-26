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
                <div class="overflow-hidden rounded-[1.25rem] sm:rounded-[1.5rem] border border-hairline bg-surface-card shadow-[0_4px_24px_rgba(0,0,0,0.35)] mb-16 sm:mb-20">
                    <img
                        src="https://res.cloudinary.com/dzulab559/image/upload/v1785077580/Mystic_Peak_Amidst_Autumnal_Forest_aamkch.png"
                        alt="Nexxupp"
                        width="1200"
                        height="600"
                        class="block h-auto w-full object-contain object-center"
                    />
                </div>
            </div>

            <div class="w-full max-w-none mx-auto px-5 sm:px-6 md:px-8 mb-16 sm:mb-20 relative z-10">
                <div class="max-w-4xl">
                    <span class="inline-block text-xs font-medium tracking-[0.08em] uppercase text-sage-light mb-4">Philosophy</span>
                    <h2 class="font-semibold text-[2rem] sm:text-[2.5rem] md:text-[3rem] lg:text-[4rem] leading-[1.1] tracking-[-0.02em] text-white mb-8">
                        "Our vision"
                    </h2>
                    <div class="space-y-6">
                        <p class="text-[17px] font-light leading-relaxed text-white/85 max-w-3xl">
                            We believe AI&apos;s biggest limitation isn&apos;t intelligence, <strong class="font-medium bg-white/10 px-1 rounded-[3px]">it&apos;s memory</strong>. Today&apos;s models can reason, write, and solve problems better than ever &mdash; but the moment a conversation ends, <strong class="font-medium bg-white/10 px-1 rounded-[3px]">all of that understanding disappears with it</strong>. You&apos;re left starting over, re-explaining context you&apos;ve already given a dozen times before.
                        </p>
                        <p class="text-[17px] font-light leading-relaxed text-white/85 max-w-3xl">
                            We think that&apos;s the wrong tradeoff, and it&apos;s not a limitation of intelligence &mdash; it&apos;s a limitation of <strong class="font-medium bg-white/10 px-1 rounded-[3px]">architecture</strong>. So we&apos;re building <strong class="font-medium bg-white/10 px-1 rounded-[3px]">Cortex</strong>: a memory system that lets AI carry <strong class="font-medium bg-white/10 px-1 rounded-[3px]">real context forward</strong>, across days, across projects, across every tool you use. Not a longer transcript bolted onto a chat window, but a <strong class="font-medium bg-white/10 px-1 rounded-[3px]">structured understanding</strong> of who you are, what you&apos;re working on, and what&apos;s already been decided &mdash; one that holds up over weeks and months, not just within a single session.
                        </p>
                        <p class="text-[17px] font-light leading-relaxed text-white/85 max-w-3xl">
                            Get this right, and AI stops being a tool you have to manage and becomes something closer to <strong class="font-medium bg-white/10 px-1 rounded-[3px]">a colleague who&apos;s actually been paying attention</strong>. That&apos;s the future we&apos;re building toward.
                        </p>
                    </div>
                </div>
            </div>

            <div class="w-full max-w-none mx-auto px-5 sm:px-6 md:px-8 mb-16 sm:mb-20 relative z-10">
                <div class="relative overflow-hidden rounded-2xl border border-line bg-canvas-muted p-10 sm:p-14 md:p-16 text-center max-w-5xl mx-auto">
                    <div class="pointer-events-none absolute inset-0" aria-hidden="true">
                        <div class="absolute top-[-40%] right-[-20%] h-[20rem] w-[20rem] rounded-full bg-[radial-gradient(circle_at_center,var(--color-orb-mint)_0%,transparent_70%)] opacity-40 blur-3xl"></div>
                        <div class="absolute bottom-[-30%] left-[-10%] h-[16rem] w-[16rem] rounded-full bg-[radial-gradient(circle_at_center,var(--color-orb-lavender)_0%,transparent_72%)] opacity-30 blur-3xl"></div>
                    </div>
                    <div class="relative z-10">
                        <div class="w-12 h-0.5 bg-white/20 mx-auto mb-6 rounded-full"></div>
                        <p class="text-xl sm:text-2xl md:text-3xl font-light leading-relaxed text-white/80 max-w-3xl mx-auto">
                            We are building AI that remembers responsibly. Memory should make your life easier &mdash; <strong class="font-semibold text-white">never make you the product</strong>.
                        </p>
                        <div class="w-12 h-0.5 bg-white/20 mx-auto mt-6 rounded-full"></div>
                    </div>
                </div>
            </div>

            <div class="w-full max-w-none mx-auto px-5 sm:px-6 md:px-8 mb-16 sm:mb-20 relative z-10">
                <div class="overflow-hidden rounded-[1.25rem] sm:rounded-[1.5rem] border border-hairline bg-surface-card shadow-[0_4px_24px_rgba(0,0,0,0.35)]">
                    <img
                        src="https://res.cloudinary.com/dzulab559/image/upload/v1785096001/Subdued_Mountain_Serenity_bkn3kx.png"
                        alt=""
                        width="1200"
                        height="600"
                        class="block h-auto w-full object-contain object-center"
                    />
                </div>
            </div>

            <div class="w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px] mb-16 sm:mb-20 relative z-10">
                <span class="inline-block text-xs font-medium tracking-[0.08em] uppercase text-sage-light mb-4">Platform</span>
                <div class="grid grid-cols-1 md:grid-cols-2 gap-8 md:gap-12">
                    <div class="relative overflow-hidden rounded-2xl border border-line bg-canvas-muted p-8 sm:p-10">
                        <div class="pointer-events-none absolute top-[-20%] right-[-20%] h-[12rem] w-[12rem] rounded-full bg-[radial-gradient(circle_at_center,var(--color-orb-mint)_0%,transparent_70%)] opacity-30 blur-3xl" aria-hidden="true"></div>
                        <div class="relative z-10">
                            <div class="flex items-center gap-2 mb-3">
                                <div class="w-1.5 h-1.5 rounded-full bg-white/30"></div>
                                <span class="text-xs font-medium tracking-[0.06em] uppercase text-sage-light">Product</span>
                            </div>
                            <h3 class="text-2xl sm:text-3xl font-semibold text-white mb-4">Cortex</h3>
                            <p class="text-[15px] font-light leading-relaxed text-white/80">
                                Cortex is the memory layer powering Luna, our AI agent, and every product across the Nexxupp platform. It&apos;s what lets Luna recall a decision from three weeks ago, know when a conversation has moved on to something new, and pull context from your email, calendar, and files without you having to explain any of it twice.
                            </p>
                        </div>
                    </div>
                    <div class="relative overflow-hidden rounded-2xl border border-line bg-canvas-muted p-8 sm:p-10">
                        <div class="pointer-events-none absolute top-[-20%] right-[-20%] h-[12rem] w-[12rem] rounded-full bg-[radial-gradient(circle_at_center,var(--color-orb-lavender)_0%,transparent_70%)] opacity-30 blur-3xl" aria-hidden="true"></div>
                        <div class="relative z-10">
                            <div class="flex items-center gap-2 mb-3">
                                <div class="w-1.5 h-1.5 rounded-full bg-white/30"></div>
                                <span class="text-xs font-medium tracking-[0.06em] uppercase text-sage-light">Agent</span>
                            </div>
                            <h3 class="text-2xl sm:text-3xl font-semibold text-white mb-4">Luna</h3>
                            <p class="text-[15px] font-light leading-relaxed text-white/80">
                                Luna is the agent you actually talk to. She manages your inbox, your calendar, your files, and your team&apos;s collaboration &mdash; powered by Cortex underneath, so every interaction builds on the last instead of starting from zero.
                            </p>
                        </div>
                    </div>
                </div>
            </div>

            <div class="w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px] mb-16 sm:mb-20 relative z-10">
                <span class="inline-block text-xs font-medium tracking-[0.08em] uppercase text-sage-light mb-4">Trust</span>
                <h2 class="font-semibold text-[1.75rem] sm:text-[2rem] md:text-[2.5rem] leading-[1.1] tracking-[-0.02em] text-white mb-10">
                    "Our approach to trust"
                </h2>
                <div class="grid grid-cols-1 sm:grid-cols-2 gap-6">
                    <div class="flex items-start gap-5 p-5 rounded-xl border border-line/50 bg-canvas-muted/50">
                        <div class="mt-0.5 shrink-0 w-6 h-6 rounded-full bg-white/15 flex items-center justify-center">
                            <svg class="w-3.5 h-3.5 text-white" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M5 13l4 4L19 7"/></svg>
                        </div>
                        <p class="text-[15px] font-light leading-relaxed text-white/80">
                            Your data is never sold, and never used to train models for anyone but you.
                        </p>
                    </div>
                    <div class="flex items-start gap-5 p-5 rounded-xl border border-line/50 bg-canvas-muted/50">
                        <div class="mt-0.5 shrink-0 w-6 h-6 rounded-full bg-white/15 flex items-center justify-center">
                            <svg class="w-3.5 h-3.5 text-white" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M5 13l4 4L19 7"/></svg>
                        </div>
                        <p class="text-[15px] font-light leading-relaxed text-white/80">
                            You can see what&apos;s remembered, and delete any of it, at any time.
                        </p>
                    </div>
                    <div class="flex items-start gap-5 p-5 rounded-xl border border-line/50 bg-canvas-muted/50">
                        <div class="mt-0.5 shrink-0 w-6 h-6 rounded-full bg-white/15 flex items-center justify-center">
                            <svg class="w-3.5 h-3.5 text-white" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M5 13l4 4L19 7"/></svg>
                        </div>
                        <p class="text-[15px] font-light leading-relaxed text-white/80">
                            Everything is encrypted in transit and at rest.
                        </p>
                    </div>
                    <div class="flex items-start gap-5 p-5 rounded-xl border border-line/50 bg-canvas-muted/50">
                        <div class="mt-0.5 shrink-0 w-6 h-6 rounded-full bg-white/15 flex items-center justify-center">
                            <svg class="w-3.5 h-3.5 text-white" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M5 13l4 4L19 7"/></svg>
                        </div>
                        <p class="text-[15px] font-light leading-relaxed text-white/80">
                            Real email addresses stay private through alias protection.
                        </p>
                    </div>
                </div>
            </div>

            <div class="w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px] mb-16 sm:mb-20 relative z-10">
                <div class="border-t border-line/50 pt-12 sm:pt-16">
                    <span class="inline-block text-xs font-medium tracking-[0.08em] uppercase text-sage-light mb-4">Roadmap</span>
                    <h2 class="font-semibold text-[1.75rem] sm:text-[2rem] md:text-[2.5rem] leading-[1.1] tracking-[-0.02em] text-white mb-6">
                        "Where we&apos;re headed"
                    </h2>
                    <p class="text-[17px] font-light leading-relaxed text-white/80 max-w-3xl">
                        Nexxupp is being built as one connected platform &mdash; email, calendar, files, and real-time collaboration &mdash; all running on Cortex as shared infrastructure. As the platform grows, the principle stays fixed: <strong class="font-medium text-white">what Cortex remembers belongs to the person it&apos;s about</strong>.
                    </p>
                </div>
            </div>

            <div class="w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px] pb-16 sm:pb-20 md:pb-24 relative z-10">
                <div class="relative overflow-hidden rounded-2xl border border-line bg-canvas-muted p-10 sm:p-14 md:p-16 text-center">
                    <div class="pointer-events-none absolute inset-0" aria-hidden="true">
                        <div class="absolute top-[-30%] left-[-10%] h-[16rem] w-[16rem] rounded-full bg-[radial-gradient(circle_at_center,var(--color-orb-mint)_0%,transparent_70%)] opacity-30 blur-3xl"></div>
                        <div class="absolute bottom-[-20%] right-[-10%] h-[14rem] w-[14rem] rounded-full bg-[radial-gradient(circle_at_center,var(--color-orb-sky)_0%,transparent_72%)] opacity-30 blur-3xl"></div>
                    </div>
                    <div class="relative z-10">
                        <h2 class="font-semibold text-[1.75rem] sm:text-[2rem] md:text-[2.5rem] leading-[1.1] tracking-[-0.02em] text-white mb-4">
                            "Join us"
                        </h2>
                        <p class="text-[17px] font-light leading-relaxed text-white/80 max-w-xl mx-auto mb-8">
                            Building AI that remembers responsibly takes people across research, engineering, and product. If that&apos;s a problem worth solving to you, we&apos;d like to hear from you.
                        </p>
                        <div class="flex flex-wrap justify-center gap-4">
                            <a href="/careers" class="inline-flex items-center justify-center h-11 px-6 rounded-full text-sm font-semibold bg-white text-black hover:bg-white/90 transition-colors">
                                View careers
                            </a>
                            <a href="/company/cortex" class="inline-flex items-center justify-center h-11 px-6 rounded-full text-sm font-semibold bg-transparent text-white border border-hairline hover:text-ink hover:border-line transition-colors">
                                Read about Cortex
                            </a>
                            <a href="/enable" class="inline-flex items-center justify-center h-11 px-6 rounded-full text-sm font-semibold bg-transparent text-white border border-hairline hover:text-ink hover:border-line transition-colors">
                                Try Nexxupp
                            </a>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}