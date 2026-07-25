use leptos::prelude::*;

use crate::components::{CtaBanner, Hero, HomeNewsSpotlight};

#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <Hero />
        <HomeNewsSpotlight />
        <CtaBanner />
    }
}
