use leptos::prelude::*;
#[component]
pub fn CtaBanner() -> impl IntoView {
    view! {
        <section class="relative w-full overflow-x-clip">
            <div class="bg-[#0a0a0a] py-20 sm:py-28 rounded-xl mx-5 sm:mx-6 md:mx-8">
                <div class="w-full max-w-none mx-auto px-5 sm:px-6 md:px-8 text-center">
                <h2 class="font-sans font-semibold text-[2rem] sm:text-[2.5rem] md:text-[2.875rem] leading-[1.1] tracking-[-0.025em] text-white max-w-[18ch] sm:max-w-[20ch] mx-auto">
                    Get started with Nexxupp
                </h2>
                <a href="/register"
                   class="mt-8 inline-flex items-center justify-center rounded-lg bg-white px-8 py-3 text-[15px] font-semibold text-black transition hover:bg-white/90"
                >
                    Try NexxUpp
                </a>
            </div>
            </div>
        </section>
    }
}