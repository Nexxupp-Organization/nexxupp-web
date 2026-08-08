use futures::StreamExt;
use gloo_timers::future::IntervalStream;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::NavigateOptions;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::hooks::{use_location, use_navigate};
use leptos_router::path;

use crate::auth_session::AuthSession;
use crate::components::{Footer, Navbar};
use crate::i18n::{
    I18n, is_known_route, preferred_locale, resolve_initial_locale, set_document_locale,
    strip_locale_prefix, switch_locale_path,
};
use crate::pages::{
    AboutPage, AccountPage, AuthPage, AuthRedirectPage, ContactPage, EnablePage, HomePage,
    LegalPage, NewsPage, NewsPostPage, NotFoundPage, OAuthAuthorizePage, ProductDetailPage,
    ProductsPage, api_with_device,
};
use nexxupp_api::ApiClient;

#[component]
pub fn App() -> impl IntoView {
    console_error_panic_hook::set_once();

    view! {
        <Router>
            <AppContent />
        </Router>
    }
}

#[component]
fn AppContent() -> impl IntoView {
    let location = use_location();
    let navigate = use_navigate();

    let initial_path = web_sys::window()
        .and_then(|w| w.location().pathname().ok())
        .unwrap_or_else(|| "/".to_string());
    let initial = resolve_initial_locale(&initial_path);
    let i18n = I18n::provide_with_initial(initial);
    let api = api_with_device(&ApiClient::new());
    provide_context(api.clone());
    let session = AuthSession::provide(&api);
    set_document_locale(initial);

    // Refresh access token before the 15-minute cookie expires (refresh token ~30 days).
    Effect::new(move |_| {
        let api = api.clone();
        let session = session;
        spawn_local(async move {
            let mut ticker = IntervalStream::new(12 * 60 * 1000);
            while ticker.next().await.is_some() {
                if !session.logged_in.get_untracked() {
                    continue;
                }
                if api.refresh_session().await.is_err() {
                    session.mark_logged_out();
                }
            }
        });
    });

    Effect::new(move |_| {
        let path = location.pathname.get();
        let search = location.search.get();
        let preferred = preferred_locale(&path);

        let expected_path = switch_locale_path(&path, preferred);
        if path != expected_path {
            let expected = nexxupp_core::url_util::path_with_search(&expected_path, &search);
            navigate(
                &expected,
                NavigateOptions {
                    replace: true,
                    scroll: false,
                    ..Default::default()
                },
            );
            return;
        }

        if i18n.locale.get_untracked() != preferred {
            i18n.locale.set(preferred);
        }
        set_document_locale(preferred);

        if let Some(window) = web_sys::window() {
            window.scroll_to_with_x_and_y(0.0, 0.0);
        }
    });

    let is_404 = move || !is_known_route(&location.pathname.get());
    let show_navbar = move || {
        if is_404() {
            return false;
        }
        let (stripped, _) = strip_locale_prefix(&location.pathname.get());
        stripped != "/auth"
    };

    view! {
        <div class="font-sans min-h-screen flex flex-col bg-canvas text-sage antialiased selection:bg-brand/15 selection:text-brand">
            <Show when=show_navbar>
                <Navbar />
            </Show>

            <main class="flex-grow">
                <Routes fallback=|| view! { <NotFoundPage /> }>
                    // English (no prefix)
                    <Route path=path!("/") view=HomePage />
                    <Route path=path!("/company") view=AboutPage />
                    <Route path=path!("/news") view=NewsPage />
                    <Route path=path!("/news/:slug") view=NewsPostPage />
                    <Route path=path!("/products") view=ProductsPage />
                    <Route path=path!("/products/:slug") view=ProductDetailPage />
                    <Route path=path!("/enable") view=EnablePage />
                    <Route path=path!("/oauth/authorize") view=OAuthAuthorizePage />
                    <Route path=path!("/auth") view=AuthPage />
                    <Route path=path!("/auth/reset-password") view=AuthPage />
                    <Route path=path!("/auth/verify") view=AuthPage />
                    <Route path=path!("/login") view=|| view! { <AuthRedirectPage register=false /> } />
                    <Route path=path!("/signup") view=|| view! { <AuthRedirectPage register=true /> } />
                    <Route path=path!("/account") view=AccountPage />
                    <Route path=path!("/reset-password") view=AuthPage />
                    <Route path=path!("/verify") view=AuthPage />
                    <Route path=path!("/contact") view=ContactPage />
                    <Route path=path!("/legal/:slug") view=LegalPage />

                    // Spanish
                    <Route path=path!("/es") view=HomePage />
                    <Route path=path!("/es/company") view=AboutPage />
                    <Route path=path!("/es/news") view=NewsPage />
                    <Route path=path!("/es/news/:slug") view=NewsPostPage />
                    <Route path=path!("/es/products") view=ProductsPage />
                    <Route path=path!("/es/products/:slug") view=ProductDetailPage />
                    <Route path=path!("/es/enable") view=EnablePage />
                    <Route path=path!("/es/oauth/authorize") view=OAuthAuthorizePage />
                    <Route path=path!("/es/auth") view=AuthPage />
                    <Route path=path!("/es/auth/reset-password") view=AuthPage />
                    <Route path=path!("/es/auth/verify") view=AuthPage />
                    <Route path=path!("/es/login") view=|| view! { <AuthRedirectPage register=false /> } />
                    <Route path=path!("/es/signup") view=|| view! { <AuthRedirectPage register=true /> } />
                    <Route path=path!("/es/account") view=AccountPage />
                    <Route path=path!("/es/reset-password") view=AuthPage />
                    <Route path=path!("/es/verify") view=AuthPage />
                    <Route path=path!("/es/contact") view=ContactPage />
                    <Route path=path!("/es/legal/:slug") view=LegalPage />

                    // French
                    <Route path=path!("/fr") view=HomePage />
                    <Route path=path!("/fr/company") view=AboutPage />
                    <Route path=path!("/fr/news") view=NewsPage />
                    <Route path=path!("/fr/news/:slug") view=NewsPostPage />
                    <Route path=path!("/fr/products") view=ProductsPage />
                    <Route path=path!("/fr/products/:slug") view=ProductDetailPage />
                    <Route path=path!("/fr/enable") view=EnablePage />
                    <Route path=path!("/fr/oauth/authorize") view=OAuthAuthorizePage />
                    <Route path=path!("/fr/auth") view=AuthPage />
                    <Route path=path!("/fr/auth/reset-password") view=AuthPage />
                    <Route path=path!("/fr/auth/verify") view=AuthPage />
                    <Route path=path!("/fr/login") view=|| view! { <AuthRedirectPage register=false /> } />
                    <Route path=path!("/fr/signup") view=|| view! { <AuthRedirectPage register=true /> } />
                    <Route path=path!("/fr/account") view=AccountPage />
                    <Route path=path!("/fr/reset-password") view=AuthPage />
                    <Route path=path!("/fr/verify") view=AuthPage />
                    <Route path=path!("/fr/contact") view=ContactPage />
                    <Route path=path!("/fr/legal/:slug") view=LegalPage />

                    // German
                    <Route path=path!("/de") view=HomePage />
                    <Route path=path!("/de/company") view=AboutPage />
                    <Route path=path!("/de/news") view=NewsPage />
                    <Route path=path!("/de/news/:slug") view=NewsPostPage />
                    <Route path=path!("/de/products") view=ProductsPage />
                    <Route path=path!("/de/products/:slug") view=ProductDetailPage />
                    <Route path=path!("/de/enable") view=EnablePage />
                    <Route path=path!("/de/oauth/authorize") view=OAuthAuthorizePage />
                    <Route path=path!("/de/auth") view=AuthPage />
                    <Route path=path!("/de/auth/reset-password") view=AuthPage />
                    <Route path=path!("/de/auth/verify") view=AuthPage />
                    <Route path=path!("/de/login") view=|| view! { <AuthRedirectPage register=false /> } />
                    <Route path=path!("/de/signup") view=|| view! { <AuthRedirectPage register=true /> } />
                    <Route path=path!("/de/account") view=AccountPage />
                    <Route path=path!("/de/reset-password") view=AuthPage />
                    <Route path=path!("/de/verify") view=AuthPage />
                    <Route path=path!("/de/contact") view=ContactPage />
                    <Route path=path!("/de/legal/:slug") view=LegalPage />

                    // Portuguese (Brazil)
                    <Route path=path!("/pt-BR") view=HomePage />
                    <Route path=path!("/pt-BR/company") view=AboutPage />
                    <Route path=path!("/pt-BR/news") view=NewsPage />
                    <Route path=path!("/pt-BR/news/:slug") view=NewsPostPage />
                    <Route path=path!("/pt-BR/products") view=ProductsPage />
                    <Route path=path!("/pt-BR/products/:slug") view=ProductDetailPage />
                    <Route path=path!("/pt-BR/enable") view=EnablePage />
                    <Route path=path!("/pt-BR/oauth/authorize") view=OAuthAuthorizePage />
                    <Route path=path!("/pt-BR/auth") view=AuthPage />
                    <Route path=path!("/pt-BR/auth/reset-password") view=AuthPage />
                    <Route path=path!("/pt-BR/auth/verify") view=AuthPage />
                    <Route path=path!("/pt-BR/login") view=|| view! { <AuthRedirectPage register=false /> } />
                    <Route path=path!("/pt-BR/signup") view=|| view! { <AuthRedirectPage register=true /> } />
                    <Route path=path!("/pt-BR/account") view=AccountPage />
                    <Route path=path!("/pt-BR/reset-password") view=AuthPage />
                    <Route path=path!("/pt-BR/verify") view=AuthPage />
                    <Route path=path!("/pt-BR/contact") view=ContactPage />
                    <Route path=path!("/pt-BR/legal/:slug") view=LegalPage />

                    // Hindi
                    <Route path=path!("/hi") view=HomePage />
                    <Route path=path!("/hi/company") view=AboutPage />
                    <Route path=path!("/hi/news") view=NewsPage />
                    <Route path=path!("/hi/news/:slug") view=NewsPostPage />
                    <Route path=path!("/hi/products") view=ProductsPage />
                    <Route path=path!("/hi/products/:slug") view=ProductDetailPage />
                    <Route path=path!("/hi/enable") view=EnablePage />
                    <Route path=path!("/hi/oauth/authorize") view=OAuthAuthorizePage />
                    <Route path=path!("/hi/auth") view=AuthPage />
                    <Route path=path!("/hi/auth/reset-password") view=AuthPage />
                    <Route path=path!("/hi/auth/verify") view=AuthPage />
                    <Route path=path!("/hi/login") view=|| view! { <AuthRedirectPage register=false /> } />
                    <Route path=path!("/hi/signup") view=|| view! { <AuthRedirectPage register=true /> } />
                    <Route path=path!("/hi/account") view=AccountPage />
                    <Route path=path!("/hi/reset-password") view=AuthPage />
                    <Route path=path!("/hi/verify") view=AuthPage />
                    <Route path=path!("/hi/contact") view=ContactPage />
                    <Route path=path!("/hi/legal/:slug") view=LegalPage />

                    // Japanese
                    <Route path=path!("/ja") view=HomePage />
                    <Route path=path!("/ja/company") view=AboutPage />
                    <Route path=path!("/ja/news") view=NewsPage />
                    <Route path=path!("/ja/news/:slug") view=NewsPostPage />
                    <Route path=path!("/ja/products") view=ProductsPage />
                    <Route path=path!("/ja/products/:slug") view=ProductDetailPage />
                    <Route path=path!("/ja/enable") view=EnablePage />
                    <Route path=path!("/ja/oauth/authorize") view=OAuthAuthorizePage />
                    <Route path=path!("/ja/auth") view=AuthPage />
                    <Route path=path!("/ja/auth/reset-password") view=AuthPage />
                    <Route path=path!("/ja/auth/verify") view=AuthPage />
                    <Route path=path!("/ja/login") view=|| view! { <AuthRedirectPage register=false /> } />
                    <Route path=path!("/ja/signup") view=|| view! { <AuthRedirectPage register=true /> } />
                    <Route path=path!("/ja/account") view=AccountPage />
                    <Route path=path!("/ja/reset-password") view=AuthPage />
                    <Route path=path!("/ja/verify") view=AuthPage />
                    <Route path=path!("/ja/contact") view=ContactPage />
                    <Route path=path!("/ja/legal/:slug") view=LegalPage />

                    // Arabic
                    <Route path=path!("/ar") view=HomePage />
                    <Route path=path!("/ar/company") view=AboutPage />
                    <Route path=path!("/ar/news") view=NewsPage />
                    <Route path=path!("/ar/news/:slug") view=NewsPostPage />
                    <Route path=path!("/ar/products") view=ProductsPage />
                    <Route path=path!("/ar/products/:slug") view=ProductDetailPage />
                    <Route path=path!("/ar/enable") view=EnablePage />
                    <Route path=path!("/ar/oauth/authorize") view=OAuthAuthorizePage />
                    <Route path=path!("/ar/auth") view=AuthPage />
                    <Route path=path!("/ar/auth/reset-password") view=AuthPage />
                    <Route path=path!("/ar/auth/verify") view=AuthPage />
                    <Route path=path!("/ar/login") view=|| view! { <AuthRedirectPage register=false /> } />
                    <Route path=path!("/ar/signup") view=|| view! { <AuthRedirectPage register=true /> } />
                    <Route path=path!("/ar/account") view=AccountPage />
                    <Route path=path!("/ar/reset-password") view=AuthPage />
                    <Route path=path!("/ar/verify") view=AuthPage />
                    <Route path=path!("/ar/contact") view=ContactPage />
                    <Route path=path!("/ar/legal/:slug") view=LegalPage />

                    // Chinese (Simplified)
                    <Route path=path!("/zh-CN") view=HomePage />
                    <Route path=path!("/zh-CN/company") view=AboutPage />
                    <Route path=path!("/zh-CN/news") view=NewsPage />
                    <Route path=path!("/zh-CN/news/:slug") view=NewsPostPage />
                    <Route path=path!("/zh-CN/products") view=ProductsPage />
                    <Route path=path!("/zh-CN/products/:slug") view=ProductDetailPage />
                    <Route path=path!("/zh-CN/enable") view=EnablePage />
                    <Route path=path!("/zh-CN/oauth/authorize") view=OAuthAuthorizePage />
                    <Route path=path!("/zh-CN/auth") view=AuthPage />
                    <Route path=path!("/zh-CN/auth/reset-password") view=AuthPage />
                    <Route path=path!("/zh-CN/auth/verify") view=AuthPage />
                    <Route path=path!("/zh-CN/login") view=|| view! { <AuthRedirectPage register=false /> } />
                    <Route path=path!("/zh-CN/signup") view=|| view! { <AuthRedirectPage register=true /> } />
                    <Route path=path!("/zh-CN/account") view=AccountPage />
                    <Route path=path!("/zh-CN/reset-password") view=AuthPage />
                    <Route path=path!("/zh-CN/verify") view=AuthPage />
                    <Route path=path!("/zh-CN/contact") view=ContactPage />
                    <Route path=path!("/zh-CN/legal/:slug") view=LegalPage />

                    // Korean
                    <Route path=path!("/ko") view=HomePage />
                    <Route path=path!("/ko/company") view=AboutPage />
                    <Route path=path!("/ko/news") view=NewsPage />
                    <Route path=path!("/ko/news/:slug") view=NewsPostPage />
                    <Route path=path!("/ko/products") view=ProductsPage />
                    <Route path=path!("/ko/products/:slug") view=ProductDetailPage />
                    <Route path=path!("/ko/enable") view=EnablePage />
                    <Route path=path!("/ko/oauth/authorize") view=OAuthAuthorizePage />
                    <Route path=path!("/ko/auth") view=AuthPage />
                    <Route path=path!("/ko/auth/reset-password") view=AuthPage />
                    <Route path=path!("/ko/auth/verify") view=AuthPage />
                    <Route path=path!("/ko/login") view=|| view! { <AuthRedirectPage register=false /> } />
                    <Route path=path!("/ko/signup") view=|| view! { <AuthRedirectPage register=true /> } />
                    <Route path=path!("/ko/account") view=AccountPage />
                    <Route path=path!("/ko/reset-password") view=AuthPage />
                    <Route path=path!("/ko/verify") view=AuthPage />
                    <Route path=path!("/ko/contact") view=ContactPage />
                    <Route path=path!("/ko/legal/:slug") view=LegalPage />
                </Routes>
            </main>

            <Show when=show_navbar>
                <Footer />
            </Show>
        </div>
    }
}
