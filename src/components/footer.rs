use leptos::prelude::*;
use leptos_router::components::A;

use crate::components::Logo;
use crate::i18n::{I18n, translate};
use crate::components::nav_links::main_links;

// Match navbar shell: full width + same horizontal gutters (px-5 sm:px-6 md:px-8).
const SHELL: &str = "w-full max-w-none mx-auto px-5 sm:px-6 md:px-8";

struct SocialLink {
    name: &'static str,
    href: &'static str,
    path: &'static str,
}

const SOCIAL_LINKS: &[SocialLink] = &[
    SocialLink {
        name: "X",
        href: "https://x.com/",
        path: "M18.901 1.153h3.68l-8.04 9.19L24 22.846h-7.406l-5.8-7.584-6.638 7.584H.474l8.6-9.83L0 1.154h7.594l5.243 6.932ZM17.61 20.644h2.039L6.486 3.24H4.298Z",
    },
    SocialLink {
        name: "YouTube",
        href: "https://www.youtube.com/",
        path: "M23.498 6.186a3.016 3.016 0 0 0-2.122-2.136C19.505 3.545 12 3.545 12 3.545s-7.505 0-9.377.505A3.017 3.017 0 0 0 .502 6.186C0 8.07 0 12 0 12s0 3.93.502 5.814a3.016 3.016 0 0 0 2.122 2.136c1.871.505 9.376.505 9.376.505s7.505 0 9.377-.505a3.015 3.015 0 0 0 2.122-2.136C24 15.93 24 12 24 12s0-3.93-.502-5.814zM9.545 15.568V8.432L15.818 12l-6.273 3.568z",
    },
    SocialLink {
        name: "GitHub",
        href: "https://github.com/",
        path: "M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12",
    },
    SocialLink {
        name: "Instagram",
        href: "https://www.instagram.com/",
        path: "M12 2.163c3.204 0 3.584.012 4.85.07 3.252.148 4.771 1.691 4.919 4.919.058 1.265.069 1.645.069 4.849 0 3.205-.012 3.584-.069 4.849-.149 3.225-1.664 4.771-4.919 4.919-1.266.058-1.644.07-4.85.07-3.204 0-3.584-.012-4.849-.07-3.26-.149-4.771-1.699-4.919-4.92-.058-1.265-.07-1.644-.07-4.849 0-3.204.013-3.583.07-4.849.149-3.227 1.664-4.771 4.919-4.919 1.266-.057 1.645-.069 4.849-.069zm0-2.163c-3.259 0-3.667.014-4.947.072-4.358.2-6.78 2.618-6.98 6.98-.059 1.281-.073 1.689-.073 4.948 0 3.259.014 3.668.072 4.948.2 4.358 2.618 6.78 6.98 6.98 1.281.058 1.689.072 4.948.072 3.259 0 3.668-.014 4.948-.072 4.354-.2 6.782-2.618 6.979-6.98.059-1.28.073-1.689.073-4.948 0-3.259-.014-3.667-.072-4.947-.196-4.354-2.617-6.78-6.979-6.98-1.281-.059-1.69-.073-4.949-.073zm0 5.838a6.162 6.162 0 1 0 0 12.324 6.162 6.162 0 0 0 0-12.324zM12 16a4 4 0 1 1 0-8 4 4 0 0 1 0 8zm6.406-11.845a1.44 1.44 0 1 0 0 2.881 1.44 1.44 0 0 0 0-2.881z",
    },
    SocialLink {
        name: "Bluesky",
        href: "https://bsky.app/",
        path: "M12 10.8c-1.087-2.114-4.046-6.053-6.798-7.995C2.566 1.048 1 1.958 1 4.19c0 .75.43 6.302.682 7.202.878 3.136 4.077 3.937 6.924 3.45-4.977.848-5.835 3.656-3.278 6.462C9.51 24.97 11.16 23.23 12 19.75c.84 3.48 2.49 5.22 4.672 2.554 2.557-2.806 1.699-5.614-3.278-6.462 2.847.487 6.046-.314 6.924-3.45.252-.9.682-6.452.682-7.202 0-2.232-1.566-3.142-4.202-1.385C16.046 4.747 13.087 8.686 12 10.8Z",
    },
];

#[component]
pub fn Footer() -> impl IntoView {
    let i18n = I18n::use_ctx();
    let home_href = move || i18n.localize("/");

    view! {
        <style>
            "
            /* All links white by default; once the mouse is inside a column
               (gap-safe), non-hovered links dim to gray while the hovered one
               stays white. */
            .footer-link-col:hover a:not(:hover) {
                color: rgb(138 138 138);
            }
            .footer-link-col a,
            .footer-legal a {
                transition: color 160ms ease;
            }
            @media (prefers-reduced-motion: reduce) {
                .footer-link-col a,
                .footer-legal a {
                    transition: none !important;
                }
            }
            "
        </style>

        <footer class="relative w-full overflow-x-clip bg-canvas">
            <div class=format!("{SHELL} pt-14 pb-8 sm:pt-16 sm:pb-10 md:pt-20 md:pb-12")>
                // Brand block
                <div class="mb-12 flex flex-col items-start gap-4">
                    <A href=home_href attr:class="shrink-0">
                        <Logo />
                    </A>
                    <p class="max-w-[38ch] text-sm leading-relaxed text-white">
                        {move || translate(i18n.locale.get(), "footer.tagline")}
                    </p>
                </div>

                // Link columns — mirror the primary nav groups
                <nav class="grid grid-cols-2 gap-x-8 gap-y-10 sm:grid-cols-3 lg:grid-cols-6" aria-label="Footer">
                    {main_links()
                        .into_iter()
                        .map(|link| {
                            let heading = link.name_key;
                            let children = link.children.clone();
                            view! {
                                <div>
                                    <h3 class="mb-3 text-[13px] font-medium tracking-[0.08em] text-white/40">
                                        {move || translate(i18n.locale.get(), heading)}
                                    </h3>
                                    <ul class="footer-link-col space-y-2.5">
                                        {children
                                            .into_iter()
                                            .map(|sub| {
                                                let href = sub.href.clone();
                                                let name = sub.name.clone();
                                                view! {
                                                    <li>
                                                        <A
                                                            href=move || i18n.localize(&href)
                                                            attr:class="text-[13px] leading-none text-white"
                                                        >
                                                            {move || translate(i18n.locale.get(), &name)}
                                                        </A>
                                                    </li>
                                                }
                                            })
                                            .collect_view()}
                                    </ul>
                                </div>
                            }
                        })
                        .collect_view()}
                    // Footer-only legal column
                    <div>
                        <h3 class="mb-3 text-[13px] font-medium tracking-[0.08em] text-white/40">
                            {move || translate(i18n.locale.get(), "legal.kicker")}
                        </h3>
                        <ul class="footer-link-col space-y-2.5">
                            <li>
                                <A
                                    href=move || i18n.localize("/legal/terms-of-service")
                                    attr:class="text-[13px] leading-none text-white"
                                >
                                    {move || translate(i18n.locale.get(), "footer.terms")}
                                </A>
                            </li>
                        </ul>
                    </div>
                </nav>

                // Social + copyright bar
                <div class="mt-14 flex flex-col items-center gap-6 sm:flex-row sm:items-end sm:justify-between">
                    <ul
                        class="flex flex-wrap items-center justify-center gap-5 sm:justify-self-start"
                        aria-label="Social"
                    >
                        {SOCIAL_LINKS
                            .iter()
                            .map(|social| {
                                let name = social.name;
                                let href = social.href;
                                let path = social.path;
                                view! {
                                    <li>
                                        <a
                                            href=href
                                            target="_blank"
                                            rel="noopener noreferrer"
                                            aria-label=name
                                            class="inline-flex items-center justify-center text-white transition-colors duration-200 hover:text-white/60 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-white/30"
                                        >
                                                <svg viewBox="0 0 24 24" fill="currentColor" class="h-4 w-4" aria-hidden="true">
                                                <path d=path />
                                            </svg>
                                        </a>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                    <p class="shrink-0 text-[15px] leading-none tracking-[0.02em] text-white">
                        {"NexxUpp © 2025–2026"}
                    </p>
                </div>
            </div>
        </footer>
    }
}
