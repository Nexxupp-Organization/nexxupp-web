use leptos::prelude::*;

use crate::i18n::{I18n, translate};

#[component]
pub fn ContactPage() -> impl IntoView {
    let i18n = I18n::use_ctx();
    let (submitted, set_submitted) = signal(false);

    let handle_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        set_submitted.set(true);
    };

    view! {
        <div class="w-full max-w-[1120px] mx-auto px-5 sm:px-6 md:px-8 lg:px-[22px] py-12 sm:py-16 md:py-20">
            <div class="max-w-xl mx-auto">
            <h1 class="text-4xl md:text-5xl font-semibold text-hero tracking-tight mb-4 text-center">
                {move || translate(i18n.locale.get(), "contact.title")}
            </h1>
            <p class="text-sage text-center mb-12">
                {move || translate(i18n.locale.get(), "contact.subtitle")}
            </p>

            <div class="rounded-3xl border border-line bg-canvas-muted p-8 shadow-lg shadow-brand/5">
                {move || if submitted.get() {
                    view! {
                        <div class="text-center py-8">
                            <span class="text-4xl">"🎉"</span>
                            <h2 class="text-2xl font-semibold text-hero mt-4">
                                {translate(i18n.locale.get(), "contact.success.title")}
                            </h2>
                            <p class="text-sage mt-2">
                                {translate(i18n.locale.get(), "contact.success.body")}
                            </p>
                            <button
                                on:click=move |_| set_submitted.set(false)
                                class="mt-6 px-6 py-2.5 rounded-xl bg-canvas-elevated border border-line text-sm font-semibold text-sage-dark hover:text-brand transition"
                            >
                                {translate(i18n.locale.get(), "contact.success.again")}
                            </button>
                        </div>
                    }.into_any()
                } else {
                    view! {
                        <form on:submit=handle_submit class="space-y-6">
                            <div>
                                <label for="name" class="block text-xs font-semibold uppercase tracking-wider text-sage-light mb-2">
                                    {translate(i18n.locale.get(), "contact.form.name")}
                                </label>
                                <input
                                    type="text"
                                    id="name"
                                    required
                                    class="w-full min-h-[44px] px-4 py-3 rounded-xl border border-line bg-canvas text-brand placeholder-sage-faint focus:outline-none focus:border-brand/40 focus:ring-2 focus:ring-brand/15 transition duration-200"
                                    placeholder=translate(i18n.locale.get(), "contact.form.name_placeholder")
                                />
                            </div>

                            <div>
                                <label for="email" class="block text-xs font-semibold uppercase tracking-wider text-sage-light mb-2">
                                    {translate(i18n.locale.get(), "contact.form.email")}
                                </label>
                                <input
                                    type="email"
                                    id="email"
                                    required
                                    class="w-full min-h-[44px] px-4 py-3 rounded-xl border border-line bg-canvas text-brand placeholder-sage-faint focus:outline-none focus:border-brand/40 focus:ring-2 focus:ring-brand/15 transition duration-200"
                                    placeholder=translate(i18n.locale.get(), "contact.form.email_placeholder")
                                />
                            </div>

                            <div>
                                <label for="message" class="block text-xs font-semibold uppercase tracking-wider text-sage-light mb-2">
                                    {translate(i18n.locale.get(), "contact.form.message")}
                                </label>
                                <textarea
                                    id="message"
                                    required
                                    rows="4"
                                    class="w-full min-h-[120px] px-4 py-3 rounded-xl border border-line bg-canvas text-brand placeholder-sage-faint focus:outline-none focus:border-brand/40 focus:ring-2 focus:ring-brand/15 transition duration-200 resize-y"
                                    placeholder=translate(i18n.locale.get(), "contact.form.message_placeholder")
                                ></textarea>
                            </div>

                            <button
                                type="submit"
                                class="w-full min-h-[44px] py-3.5 rounded-xl font-semibold bg-accent hover:bg-accent-dark text-canvas shadow-md shadow-accent/15 active:scale-[0.98] transition duration-200 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-brand/25 focus-visible:ring-offset-2 focus-visible:ring-offset-canvas"
                            >
                                {translate(i18n.locale.get(), "contact.form.submit")}
                            </button>
                        </form>
                    }.into_any()
                }}
            </div>
            </div>
        </div>
    }
}
