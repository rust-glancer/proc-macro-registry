#![allow(dead_code)]

use yew::prelude::*;

fn fallback() -> String {
    "fallback".to_owned()
}

#[derive(Properties, PartialEq)]
struct CardProps {
    title: String,
    #[prop_or(1)]
    count: u64,
    #[prop_or_else(fallback)]
    text: String,
    #[prop_or_default]
    selected: bool,
}

#[function_component(Card)]
fn card(props: &CardProps) -> Html {
    html! { { props.text.clone() } }
}

#[hook]
fn use_count() -> u64 {
    1
}

#[hook]
fn use_offset(count: u64) -> u64 {
    count + 1
}

#[hook]
fn use_cleanup() {}

#[function_component]
fn Root() -> HtmlResult {
    let count = use_count();
    let count = use_offset(count);
    use_cleanup();
    let prepared = use_prepared_state!(count, |&dep| -> u64 { dep + 1 })?;
    let transitive = use_transitive_state!(count, |&dep| -> u64 { dep + 1 })?;
    let _ = (prepared, transitive);
    Ok(html! {})
}

fn helpers() {
    let _ = CardProps::builder();
    let _: CardProps = yew::props!(CardProps { title: "title" });
    let _: yew::virtual_dom::VText = yew::html_nested! { { "nested" } };
    let _: Classes = yew_macro::classes!("base", Some("optional"));
}
