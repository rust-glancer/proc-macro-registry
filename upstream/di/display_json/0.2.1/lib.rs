use display_json::{
    DebugAsJson, DebugAsJsonPretty, DisplayAsJson, DisplayAsJsonPretty, FromStrAsJson,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, DisplayAsJson, DebugAsJson, FromStrAsJson)]
pub struct Compact<T> {
    value: T,
}

#[derive(Serialize, DisplayAsJsonPretty, DebugAsJsonPretty)]
pub enum Pretty {
    Text(String),
}

pub fn round_trip(input: &str) -> Result<String, serde_json::Error> {
    let value: Compact<u8> = input.parse()?;
    Ok(format!("{} / {:?}", value, value))
}
