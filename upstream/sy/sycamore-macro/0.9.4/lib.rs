use sycamore::prelude::*;

#[derive(Props)]
pub struct LabelProps {
    pub label: String,
}

#[component(inline_props)]
pub fn LabelWithSize(label: String, size: usize) -> View {
    let text = format!("{label} {size}");
    view! { (text) }
}

#[component]
pub async fn AsyncLabel() -> View {
    view! { "loaded" }
}

#[cfg_ssr]
pub fn backend() -> &'static str {
    "server"
}

#[cfg_not_ssr]
pub fn backend() -> &'static str {
    "client"
}

pub fn caller() -> (LabelProps, View, &'static str) {
    (
        LabelProps::builder().label(String::from("hello")).build(),
        view! { custom-label { "hello" } },
        backend(),
    )
}
