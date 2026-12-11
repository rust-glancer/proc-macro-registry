extern crate gpui_kit as gpui;

use gpui::{IntoElement, ParentElement};
use zopra_gpui_view::{component, rsx, rsx_expand, rsx_permissive, rsx_strict};

#[component]
pub fn Greeting(name: &'static str) -> impl IntoElement {
    gpui::div().child(name)
}

pub fn div(name: &'static str) -> impl IntoElement {
    rsx! { <div>{name}</div> }
}

pub fn strict() -> impl IntoElement {
    rsx_strict! { <div /> }
}

pub fn permissive() -> impl IntoElement {
    rsx_permissive! { <div /> }
}

pub const PREVIEW: &str = rsx_expand! { <div /> };
