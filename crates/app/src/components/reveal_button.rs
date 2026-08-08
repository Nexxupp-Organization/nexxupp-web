use leptos::prelude::*;
use leptos_router::components::A;

use crate::i18n::{I18n, translate};

#[derive(Clone, Copy, PartialEq)]
pub enum RevealVariant {
    /// White pill; black fill rises on hover (inverts colors).
    Primary,
    /// Transparent ghost pill; white fill rises on hover.
    Secondary,
}

/// Primary CTA — white pill; on hover a black fill rises from the bottom and inverts colors.
#[component]
pub fn RevealButton(
    #[prop(into)] href: String,
    label_key: &'static str,
    #[prop(optional)] variant: Option<RevealVariant>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let i18n = I18n::use_ctx();
    let localized_href = move || i18n.localize(&href);

    let button_class = move || {
        let base = "reveal-btn group relative inline-flex h-11 w-fit max-w-full shrink-0 items-center justify-center gap-2.5 self-start overflow-hidden rounded-full px-6 text-[14px] font-semibold leading-none tracking-[-0.01em] transition-[transform,gap,box-shadow] duration-300 ease-[cubic-bezier(0.32,0.72,0,1)] hover:gap-3.5 hover:scale-[1.02] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-white/30 focus-visible:ring-offset-2 focus-visible:ring-offset-black active:scale-[0.98] lg:self-auto";
        let variant = variant.unwrap_or(RevealVariant::Primary);
        let variant_class = match variant {
            RevealVariant::Primary => {
                "bg-white text-black shadow-[0_0_0_1px_rgba(255,255,255,0.08),0_8px_24px_-8px_rgba(0,0,0,0.45)] hover:shadow-[0_0_0_1px_rgba(255,255,255,0.14),0_12px_28px_-8px_rgba(0,0,0,0.55)]"
            }
            RevealVariant::Secondary => {
                "bg-transparent text-white shadow-[0_0_0_1px_rgba(255,255,255,0.14)] hover:shadow-[0_0_0_1px_rgba(255,255,255,0.28)]"
            }
        };
        let variant_class = if variant == RevealVariant::Secondary {
            format!("{variant_class} reveal-btn--secondary")
        } else {
            variant_class.to_string()
        };
        let composed = format!("{base} {variant_class}");
        if class.is_empty() {
            composed
        } else {
            format!("{composed} {class}")
        }
    };

    view! {
        <style>
            "
            .reveal-btn__fill {
                position: absolute;
                inset: 0;
                z-index: 0;
                background: #000000;
                transform: translate3d(0, 101%, 0);
                transition: transform 420ms cubic-bezier(0.32, 0.72, 0, 1);
                border-radius: inherit;
                pointer-events: none;
            }
            .reveal-btn:hover .reveal-btn__fill,
            .reveal-btn:focus-visible .reveal-btn__fill {
                transform: translate3d(0, 0, 0);
            }
            .reveal-btn__label {
                position: relative;
                z-index: 1;
                color: #000000;
                transition: color 280ms cubic-bezier(0.32, 0.72, 0, 1) 40ms;
            }
            .reveal-btn:hover .reveal-btn__label,
            .reveal-btn:focus-visible .reveal-btn__label {
                color: #ffffff;
            }
            .reveal-btn__icon {
                position: relative;
                z-index: 1;
                display: inline-flex;
                height: 1.5rem;
                width: 1.5rem;
                flex-shrink: 0;
                align-items: center;
                justify-content: center;
                border-radius: 9999px;
                background: #000000;
                color: #ffffff;
                transition:
                    background-color 280ms cubic-bezier(0.32, 0.72, 0, 1) 40ms,
                    color 280ms cubic-bezier(0.32, 0.72, 0, 1) 40ms,
                    transform 300ms cubic-bezier(0.32, 0.72, 0, 1);
            }
            .reveal-btn:hover .reveal-btn__icon,
            .reveal-btn:focus-visible .reveal-btn__icon {
                background: #ffffff;
                color: #000000;
                transform: translateX(2px);
            }
            .reveal-btn:active .reveal-btn__icon {
                transform: scale(0.95);
            }
            /* Ghost/secondary variant — transparent pill, white fill rises on hover */
            .reveal-btn--secondary .reveal-btn__fill {
                background: #ffffff;
            }
            .reveal-btn--secondary .reveal-btn__label {
                color: #ffffff;
            }
            .reveal-btn--secondary:hover .reveal-btn__label,
            .reveal-btn--secondary:focus-visible .reveal-btn__label {
                color: #000000;
            }
            .reveal-btn--secondary .reveal-btn__icon {
                background: rgb(255 255 255 / 0.12);
                color: #ffffff;
            }
            .reveal-btn--secondary:hover .reveal-btn__icon,
            .reveal-btn--secondary:focus-visible .reveal-btn__icon {
                background: #000000;
                color: #ffffff;
            }
            @media (prefers-reduced-motion: reduce) {
                .reveal-btn__fill,
                .reveal-btn__label,
                .reveal-btn__icon {
                    transition: none !important;
                }
                .reveal-btn:hover .reveal-btn__fill,
                .reveal-btn:focus-visible .reveal-btn__fill {
                    transform: none;
                }
            }
            "
        </style>

        <A href=localized_href attr:class=button_class>
            <span class="reveal-btn__fill" aria-hidden="true"></span>

            <span class="reveal-btn__label">
                {move || translate(i18n.locale.get(), label_key)}
            </span>

            <span class="reveal-btn__icon" aria-hidden="true">
                <svg
                    class="h-3 w-3 rtl:rotate-180"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="2.25"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                >
                    <path d="M5 12h14"/>
                    <path d="m12 5 7 7-7 7"/>
                </svg>
            </span>
        </A>
    }
}
