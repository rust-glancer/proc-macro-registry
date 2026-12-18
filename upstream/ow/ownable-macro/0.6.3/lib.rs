use ownable::{IntoOwned, ToBorrowed, ToOwned};
use std::borrow::Cow;

#[derive(ToBorrowed)]
pub struct Label<'a> {
    pub value: Cow<'a, str>,
}

#[derive(ToOwned)]
#[ownable(function = false)]
pub struct TraitOnly<'a> {
    pub name: Cow<'a, str>,
}

#[derive(IntoOwned)]
pub enum Value<'a> {
    Empty,
    Name(Cow<'a, str>),
}
