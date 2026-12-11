use postcard_bindgen::{__private::JsBindings, PostcardBindings};
use serde::Serialize;

#[derive(PostcardBindings, Serialize)]
pub struct Row {
    #[serde(rename = "rowId")]
    row_id: u32,
    #[serde(skip)]
    session: Option<u8>,
    active: bool,
}

pub fn check() {
    let mut registry = postcard_bindgen::__private::BindingsRegistry::default();
    Row::create_bindings(&mut registry);
}

#[derive(PostcardBindings, Serialize)]
pub enum Event {
    #[serde(rename = "ready")]
    Ready,
    Count(u32),
    Record {
        #[serde(rename = "ok")]
        passed: bool,
    },
}
