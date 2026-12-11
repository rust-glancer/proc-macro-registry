use valuable::{Enumerable, Structable, Valuable, Value};

struct Opaque;

#[derive(Valuable)]
#[valuable(rename = "Interface")]
pub struct Record {
    #[valuable(rename = "kind")]
    pub event: u32,
    #[valuable(skip)]
    state: Opaque,
}

#[derive(Valuable)]
#[valuable(transparent)]
pub struct Outer<T: Valuable> {
    pub value: T,
}

#[derive(Valuable)]
#[valuable(transparent)]
pub struct Wrapper(pub u32);

#[derive(Valuable)]
pub enum Event {
    Clear,
    Send(u32),
}

#[derive(Valuable)]
pub struct Signal;

pub fn check(record: &Record, event: &Event, wrapper: &Wrapper) -> bool {
    let _ = &record.state;
    record.definition().name() == "Interface"
        && event.variant().name() == "Clear"
        && matches!(wrapper.as_value(), Value::U32(_))
        && Signal.definition().name() == "Signal"
}
