use lifetime::{IntoStatic, ToBorrowed};
use std::borrow::Cow;

#[derive(IntoStatic, ToBorrowed)]
pub struct Label<'name, 'color> {
    pub name: Cow<'name, str>,
    pub color: Cow<'color, str>,
}

fn borrowed<'a>(value: &'a Label<'_, '_>) -> Label<'a, 'a> {
    value.to_borrowed()
}

pub fn witness(value: Label<'_, '_>) -> Label<'static, 'static> {
    borrowed(&value).into_static()
}
