use leptos::prelude::*;
use leptos_router::{LazyRoute, lazy_route};

pub struct Blog {
    title: &'static str,
}

#[lazy_route]
impl LazyRoute for Blog {
    fn data() -> Self {
        Self { title: "Posts" }
    }

    fn view(route: Self) -> AnyView {
        route.title.into_any()
    }
}

pub async fn render() -> AnyView {
    Blog::view(Blog::data()).await
}

pub fn root_route() -> () {
    leptos_router::path!("/")
}
