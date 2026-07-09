use leptos::prelude::*;

use crate::components::{Hero, HomeProductsSpotlight};

#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <Hero />
        <HomeProductsSpotlight />
    }
}