use std::borrow::Cow;

#[derive(bounded_static_derive_more::ToStatic)]
pub struct Entry<'a> {
    pub title: Cow<'a, str>,
    pub id: u32,
}
