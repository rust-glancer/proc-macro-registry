use rusty_value::{Fields, RustyValue, Struct, Value};
use rusty_value_derive::RustyValue as DeriveRustyValue;

#[derive(DeriveRustyValue)]
pub struct Pair<T, U>
where
    T: Copy,
{
    pub a: T,
    pub b: U,
}

#[derive(DeriveRustyValue)]
pub struct Tuple(pub u8, pub String);

pub fn pair_value() -> Value {
    Pair {
        a: 7u8,
        b: String::from("editor"),
    }
    .into_rusty_value()
}

pub fn tuple_value() -> Value {
    Tuple(7, String::from("editor")).into_rusty_value()
}
