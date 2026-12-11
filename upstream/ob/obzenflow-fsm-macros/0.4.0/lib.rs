use obzenflow_fsm::{EventVariant, StateVariant};

#[derive(Clone, Debug, PartialEq, StateVariant)]
pub enum State<T> {
    Ready { data: T },
    Closed,
}

#[derive(Clone, Debug, EventVariant)]
pub enum Event {
    Add(i32),
    End,
}

pub fn event_name(event: &Event) -> &str {
    event.variant_name()
}
