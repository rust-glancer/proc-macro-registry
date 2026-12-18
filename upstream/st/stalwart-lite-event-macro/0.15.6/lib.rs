use stalwart_lite_event_macro::{event_family, event_type, key_names};

#[event_type]
pub enum EvalEvent {
    Error,
}

pub const TOTAL_EVENT_COUNT: usize = 1;

#[event_family]
pub enum EventType {
    Eval(EvalEvent),
}

#[key_names]
pub enum Key {
    ReplyCode,
}

mod trc {
    use super::EvalEvent;

    #[derive(Clone, Copy)]
    pub enum EventType {
        Eval(EvalEvent),
    }

    impl EventType {
        pub const fn id(self) -> usize {
            match self {
                Self::Eval(event) => event.id(),
            }
        }
    }

    pub enum Key {
        Code,
    }

    pub type Value = u64;

    pub struct Collector;

    impl Collector {
        pub fn has_interest(_id: usize) -> bool {
            true
        }

        pub fn is_metric(_id: usize) -> bool {
            false
        }

        pub fn record_metric(_event: EventType, _id: usize, _keys: &[(Key, Value)]) {}
    }

    pub struct Event;

    impl Event {
        pub fn with_keys(_event: EventType, _keys: Vec<(Key, Value)>) -> Self {
            Self
        }

        pub fn send(self) {}
    }
}

pub fn emit(code: u64) {
    stalwart_lite_event_macro::event!(Eval(EvalEvent::Error), Code = code);
}
