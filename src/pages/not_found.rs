use leptos::prelude::*;
use leptos::web_sys;
use leptos_router::components::A;
use crate::components::{LangSwitcher, Logo, RevealButton};
use crate::i18n::{I18n, translate};

const SHELL: &str = "w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px]";
const HEADLINE: &str = "w-full max-w-none sm:max-w-[36rem] md:max-w-[38rem] lg:max-w-[36rem] xl:max-w-[38rem] text-[2.375rem] sm:text-[2.625rem] md:text-[2.875rem] lg:text-[3.125rem] xl:text-[3.375rem] font-semibold leading-[1.14] sm:leading-[1.12] lg:leading-[1.15] tracking-[-0.02em] lg:tracking-[-0.025em] text-left text-hero";
const PANEL: &str = "relative overflow-hidden block w-full min-h-[220px] sm:min-h-[280px] md:min-h-[360px] lg:min-h-[420px] rounded-2xl border border-line bg-canvas-muted shadow-[inset_0_1px_0_rgba(255,255,255,0.04)]";

#[component]
pub fn NotFoundPage() -> impl IntoView {
    let i18n = I18n::use_ctx();
    view! {
        <section class="w-full min-h-screen flex flex-col">
            <div class=format!("{SHELL} pt-6 sm:pt-8 flex items-center justify-between gap-4")>
                <A
                    href=move || i18n.localize("/")
                    attr:class="inline-flex opacity-90 hover:opacity-70 transition-opacity"
                >
                    <Logo />
                </A>
                <LangSwitcher />
            </div>
            <div class=format!(
                "{SHELL} pt-16 sm:pt-20 md:pt-24 lg:pt-28 pb-6 sm:pb-8 md:pb-10 animate-fade-up"
            )>
                <div class="flex flex-col items-start lg:flex-row lg:items-end lg:justify-between lg:gap-x-12 xl:gap-x-16">
                    <div class="w-full">
                        <p class="text-[11px] font-medium tracking-[0.14em] uppercase text-sage-light mb-6 sm:mb-8 md:mb-10 flex items-center gap-2.5">
                            <span class="inline-block w-1.5 h-1.5 rounded-full bg-sage-light/70" />
                            {move || translate(i18n.locale.get(), "notfound.label")}
                        </p>
                        <h1 class=HEADLINE>
                            {move || translate(i18n.locale.get(), "notfound.title_line1")}
                            <br />
                            {move || translate(i18n.locale.get(), "notfound.title_line2")}
                        </h1>
                    </div>
                    <RevealButton
                        href="/"
                        label_key="notfound.home"
                        class="mt-8 sm:mt-10 md:mt-12 lg:mt-0 lg:mb-1.5 lg:shrink-0"
                    />
                </div>
            </div>
            <div class=format!(
                "{SHELL} pb-8 sm:pb-10 md:pb-12 lg:pb-14 flex-1 animate-fade-up"
            )>
                <div class=format!("{PANEL} flex flex-col justify-between p-8 sm:p-10 md:p-12 lg:p-14")>
                    // subtle decorative grid texture, purely cosmetic
                    <div
                        class="pointer-events-none absolute inset-0 opacity-[0.06]"
                        style="background-image: radial-gradient(circle at 1px 1px, currentColor 1px, transparent 0); background-size: 24px 24px;"
                        aria-hidden="true"
                    />
                    // soft glow accent behind the 404 mark
                    <div
                        class="pointer-events-none absolute -top-10 -left-10 w-64 h-64 rounded-full bg-sage-light/10 blur-3xl"
                        aria-hidden="true"
                    />

                    <p
                        class="relative text-sage-faint font-mono text-[clamp(4.5rem,14vw,8rem)] font-semibold leading-none tracking-[-0.04em] select-none"
                        aria-hidden="true"
                    >
                        "404"
                    </p>
                    <div class="relative mt-auto pt-10 sm:pt-12 md:pt-16 lg:pt-20 max-w-xl">
                        <p class="text-base sm:text-lg font-light leading-[1.75] text-sage">
                            {move || translate(i18n.locale.get(), "notfound.body")}
                        </p>
                        <button
                            type="button"
                            class="group mt-6 sm:mt-8 inline-flex items-center gap-1.5 text-sm font-medium text-sage-light hover:text-brand bg-transparent border-none cursor-pointer p-0 transition-colors"
                            on:click=move |_| {
                                let _ = web_sys::window().unwrap().history().unwrap().back();
                            }
                        >
                            <span class="transition-transform group-hover:-translate-x-0.5">
                                "←"
                            </span>
                            {move || translate(i18n.locale.get(), "notfound.back")}
                        </button>
                    </div>
                </div>
            </div>
        </section>
    }
}