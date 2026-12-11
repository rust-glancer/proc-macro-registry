use from_value_derive::From;
use serde_json::{Map, Value};

#[derive(From)]
pub struct Entry {
    pub name: String,
    pub port: Option<u16>,
}

pub fn convert(entry: Entry) -> Value {
    entry.into()
}

#[derive(From)]
pub struct Tuple(pub String, pub usize);

pub fn convert_tuple(tuple: Tuple) -> Value {
    tuple.into()
}
