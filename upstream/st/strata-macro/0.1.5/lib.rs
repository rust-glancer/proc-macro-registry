use strata_dom::View;
use strata_macro::{component, dynamic, rsx, ReactiveStore, Store};

#[derive(Default, Store)]
pub struct State {
    pub counter: u32,
}

#[derive(Default, ReactiveStore)]
pub struct Payload {
    pub label: String,
}

#[component]
pub fn Banner(label: String) -> View {
    rsx! { {label} }
}

pub fn value() -> strata_js::JsValue {
    dynamic! { { active: true, values: [1, 2, 3] } }
}

pub fn label() -> View {
    Banner::builder().label("Hello").build()
}
