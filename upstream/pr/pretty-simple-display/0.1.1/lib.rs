use pretty_simple_display::{DebugPretty, DebugSimple, DisplayPretty, DisplaySimple};
use serde::Serialize;

#[derive(Serialize, DebugPretty, DisplayPretty)]
pub struct Pretty {
    value: u8,
}

#[derive(Serialize, DebugSimple, DisplaySimple)]
pub enum Simple {
    Value(u8),
}

pub fn format_values() -> String {
    let pretty = Pretty { value: 1 };
    let simple = Simple::Value(2);
    format!("{pretty:?} {pretty} {simple:?} {simple}")
}
