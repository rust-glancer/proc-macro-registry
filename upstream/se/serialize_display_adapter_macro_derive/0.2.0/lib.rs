use serde::Serialize;
use serialize_display_adapter_macro_derive::{
    JsonSerializeDisplayAdapter, PrettyJsonSerializeDisplayAdapter,
};

#[derive(Serialize, JsonSerializeDisplayAdapter)]
pub struct Compact<T>(pub T);

#[derive(Serialize, PrettyJsonSerializeDisplayAdapter)]
pub enum Pretty<'a> {
    Label(&'a str),
}

pub fn render() -> (String, String) {
    (Compact(42).to_string(), Pretty::Label("ready").to_string())
}
