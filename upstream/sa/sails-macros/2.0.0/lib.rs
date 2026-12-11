use sails_rs::{SailsEvent, event, export, meta::ProgramMeta, program, sails_type};

#[event(scale)]
#[sails_type]
pub enum CounterEvent {
    Updated(u32),
}

#[sails_type(no_reflect_hash)]
pub struct LegacyType {
    pub value: u32,
}

pub struct Counter {
    value: u32,
}

#[sails_rs::service(events = CounterEvent)]
impl Counter {
    #[export(route = "Counter")]
    pub fn count(&self) -> u32 {
        self.value
    }
}

pub struct App;

#[program]
impl App {
    pub fn new() -> Self {
        Self
    }

    pub fn counter(&self) -> Counter {
        Counter { value: 0 }
    }
}

pub fn read(counter: &CounterExposure<Counter>) -> u32 {
    counter.count()
}

pub fn event_name(event: &CounterEvent) -> &'static [u8] {
    event.encoded_event_name()
}

pub const IS_ASYNC: bool = <App as ProgramMeta>::ASYNC;
