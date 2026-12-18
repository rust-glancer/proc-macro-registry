#![allow(dead_code)]

use leptos::prelude::*;
use leptos_router::params::Params;

#[derive(Params, PartialEq)]
struct DocParams {
    id: Option<u64>,
}

#[derive(Default)]
struct AppState {
    active: (bool, usize),
}

fn fields() {
    let state = RwSignal::new(AppState::default());
    let count = memo!(state.active.1);
    let (shown, set_shown) = slice!(state.active.0);
    let _: usize = count.get();
    let _: bool = shown.get();
    set_shown.set(true);
}

#[lazy(load_visible)]
fn hidden() -> &'static str {
    "visible"
}

async fn show_hidden() -> &'static str {
    hidden().await
}

fn preload() {
    let _: ReadSignal<bool> = lazy_preload!(hidden);
}

#[component(transparent)]
fn Card(#[prop(default = "hello")] label: &'static str) -> impl IntoView {
    view! { { label } }
}

#[island]
fn LocalCard(children: Children) -> impl IntoView {
    children()
}

#[slot]
struct ButtonSlot {
    #[prop(default = "Next")]
    label: &'static str,
}

#[server(name = FindItem)]
pub async fn find_item(id: u64) -> Result<u64, ServerFnError> {
    Ok(id)
}

fn model_request() {
    let _ = FindItem { id: 42 };
}

fn view_examples() {
    let _: &str = view! { { "hello" } };
    let _ = template! { { "hello" } };
    let _ = include_view!("sample.rstml");
}

fn build_views(content: Children) {
    let card = CardProps::builder().build();
    let _: &'static str = card.label;
    let local = LocalCardProps::builder().children(content).build();
    let _: Children = local.children;
}

#[server]
pub async fn load_page(number: u32) -> Result<u32, ServerFnError> {
    Ok(number)
}

fn page_request() -> u32 {
    let page = LoadPage::from(3);
    page.number
}

#[component]
pub fn Input(#[prop(optional)] label: std::option::Option<String>) -> impl IntoView {
    label
}

pub fn labeled() -> impl IntoView {
    Input(InputProps::builder().label(Some(String::new())).build())
}
