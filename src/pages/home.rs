use leptos::prelude::*;

use crate::components::{Hero, HomeNewsSpotlight};

#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <Hero />
        <HomeNewsSpotlight />
    }
}
