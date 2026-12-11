use std::borrow::Cow;

use bounded_static::{IntoBoundedStatic, ToBoundedStatic, ToStatic};

#[derive(ToStatic)]
pub struct Entry<'a, T> {
    pub name: Cow<'a, str>,
    pub value: T,
}

pub fn convert(entry: Entry<'_, String>) -> (Entry<'static, String>, Entry<'static, String>) {
    (entry.to_static(), entry.into_static())
}
