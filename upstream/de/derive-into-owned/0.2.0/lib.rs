use std::borrow::Cow;

use derive_into_owned::{Borrowed, IntoOwned};

#[derive(IntoOwned, Borrowed)]
pub struct Buffer<'data> {
    pub path: Cow<'data, str>,
    pub names: Vec<Cow<'data, str>>,
    pub hint: Option<Cow<'data, str>>,
    pub count: u32,
}

#[derive(IntoOwned, Borrowed)]
pub enum Value<'a> {
    Text(Cow<'a, str>),
    Missing,
}

pub fn owned_value(value: Value<'_>) -> Value<'static> {
    value.into_owned()
}

pub fn borrowed_value<'a>(value: &'a Value<'_>) -> Value<'a> {
    value.borrowed()
}
