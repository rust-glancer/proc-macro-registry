use jrsonnet_evaluator::{IStr, Result, Val};
use jrsonnet_macros::{FromUntyped, IntoUntyped, Typed, builtin, format_istr};

#[derive(Typed, IntoUntyped, FromUntyped)]
pub struct Record {
    #[typed(rename = "description")]
    pub label: String,
    #[typed(hide)]
    pub count: Option<u32>,
}

#[builtin]
pub fn default_value() -> u32 {
    7
}

pub fn decode(value: Val) -> Result<Record> {
    <Record as jrsonnet_evaluator::typed::FromUntyped>::from_untyped(value)
}

pub fn encode(record: Record) -> Result<Val> {
    <Record as jrsonnet_evaluator::typed::IntoUntyped>::into_untyped(record)
}

pub fn label(value: u32) -> IStr {
    format_istr!("value={}", value)
}
