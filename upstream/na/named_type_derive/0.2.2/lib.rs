use named_type::NamedType;
use named_type_derive::NamedType;

#[derive(NamedType)]
pub struct Wrapper<T>(pub T)
where
    T: Clone;

#[derive(NamedType)]
#[named_type(short_suffix = "_v2", short_prefix = "Api")]
pub enum Event {
    Open,
    Close,
}

pub fn event_short_name() -> &'static str {
    Event::short_type_name()
}
