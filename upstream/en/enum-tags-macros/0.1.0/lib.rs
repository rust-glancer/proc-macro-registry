use enum_tags::{Tag, TaggedEnum};

#[derive(Tag)]
pub enum Status {
    Ready = 2,
    Done = 7,
}

#[derive(Tag)]
pub enum Event<T>
where
    T: ?Sized,
{
    Tuple(Box<T>),
    Fields { status: bool },
    None,
}

pub fn get_tag<T: ?Sized>(event: &Event<T>) -> EventTag {
    event.tag()
}
