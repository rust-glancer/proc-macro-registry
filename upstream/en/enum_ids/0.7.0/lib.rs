use enum_ids::enum_ids;

#[enum_ids]
#[derive(Debug)]
pub enum Kind<T> {
    Ready,
    Item(T),
    Named { label: String },
}

#[enum_ids(name = "Key", getter = "key")]
#[derive(PartialEq)]
pub enum State {
    Start,
    Data(u8),
    Named { count: u32 },
}

#[enum_ids(iterator, display_variant_snake)]
pub enum Event {
    StartNow,
    End,
}

pub fn query(value: State) -> (Key, Vec<Event>, String) {
    (
        value.key(),
        Event::as_vec(),
        Event::StartNow.id().to_string(),
    )
}
