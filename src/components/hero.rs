use leptos::prelude::*;

use crate::components::RevealButton;
use crate::i18n::{I18n, translate};

const HERO_IMAGE: &str = "/hero/hero.png";

const SHELL: &str = "w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px]";
const HEADER_Y: &str = "pt-16 sm:pt-20 md:pt-24 lg:pt-28 pb-6 sm:pb-8 md:pb-10";
const STAGE_Y: &str = "pb-8 sm:pb-10 md:pb-12 lg:pb-14";
const HEADLINE: &str = "w-full max-w-none sm:max-w-[36rem] md:max-w-[38rem] lg:max-w-[36rem] xl:max-w-[38rem] text-[2.375rem] sm:text-[2.625rem] md:text-[2.875rem] lg:text-[3.125rem] xl:text-[3.375rem] font-semibold leading-[1.14] sm:leading-[1.12] lg:leading-[1.15] tracking-[-0.02em] lg:tracking-[-0.025em] text-left text-hero";

#[component]
pub fn Hero() -> impl IntoView {
    let i18n = I18n::use_ctx();

    view! {
        <section class="w-full">
            <div class=format!("{SHELL} {HEADER_Y}")>
                <div class="flex flex-col items-start lg:flex-row lg:items-end lg:justify-between lg:gap-x-12 xl:gap-x-16">
                    <h1 class=HEADLINE>
                        {move || translate(i18n.locale.get(), "home.hero.tagline_line1")}
                        <br />
                        {move || translate(i18n.locale.get(), "home.hero.tagline_line2")}
                        <br />
                        {move || translate(i18n.locale.get(), "home.hero.tagline_line3")}
                    </h1>

                    <RevealButton
                        href="/news".to_string()
                        label_key="home.hero.explore_news"
                        class="mt-6 sm:mt-8 md:mt-10 lg:mt-0 lg:mb-1.5 lg:shrink-0"
                    />
                </div>
            </div>

            <div class=format!("{SHELL} {STAGE_Y}")>
                <img
                    src=HERO_IMAGE
                    alt="Nexxupp research environment"
                    class="block w-full min-h-[220px] sm:min-h-[280px] md:min-h-[360px] lg:min-h-[420px] rounded-2xl object-cover object-center"
                />
            </div>
        </section>
    }
}