use leptos::prelude::*;

use crate::i18n::{I18n, translate};

#[component]
pub fn AboutPage() -> impl IntoView {
    let i18n = I18n::use_ctx();

    view! {
        <div class="w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px] py-12 sm:py-16 md:py-20">
            <div class="max-w-3xl">
            <h1 class="text-4xl md:text-5xl font-semibold text-hero tracking-tight mb-8">
                {move || translate(i18n.locale.get(), "about.title")}
            </h1>
            <p class="text-sage text-lg leading-relaxed mb-6">
                {move || translate(i18n.locale.get(), "about.p1")}
            </p>
            <p class="text-sage text-lg leading-relaxed mb-12">
                {move || translate(i18n.locale.get(), "about.p2")}
            </p>

            <div class="grid grid-cols-1 md:grid-cols-2 gap-8">
                <div class="rounded-3xl border border-line bg-canvas-muted p-8">
                    <h3 class="text-lg font-semibold text-brand mb-2">
                        {move || translate(i18n.locale.get(), "about.reactivity.title")}
                    </h3>
                    <p class="text-sage text-sm leading-relaxed">
                        {move || translate(i18n.locale.get(), "about.reactivity.desc")}
                    </p>
                </div>
                <div class="rounded-3xl border border-line bg-canvas-muted p-8">
                    <h3 class="text-lg font-semibold text-brand mb-2">
                        {move || translate(i18n.locale.get(), "about.wasm.title")}
                    </h3>
                    <p class="text-sage text-sm leading-relaxed">
                        {move || translate(i18n.locale.get(), "about.wasm.desc")}
                    </p>
                </div>
            </div>
            </div>
        </div>
    }
}
