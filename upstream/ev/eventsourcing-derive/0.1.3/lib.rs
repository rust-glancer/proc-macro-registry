use eventsourcing::{Aggregate, AggregateState, Result};
use eventsourcing_derive::{Dispatcher, Event};
use serde::{Deserialize, Serialize};

const VERSION: &str = "1";

#[derive(Deserialize, Event, Serialize)]
#[event_type_version(VERSION)]
#[event_source("sample")]
pub enum Log {
    Created,
}

#[derive(Clone)]
pub struct State;

impl AggregateState for State {
    fn generation(&self) -> u64 {
        0
    }
}

pub struct Store;

impl Aggregate for Store {
    type Event = Log;
    type Command = ();
    type State = State;

    fn apply_event(_state: &Self::State, _event: &Self::Event) -> Result<Self::State> {
        Ok(State)
    }

    fn handle_command(_state: &Self::State, _command: &Self::Command) -> Result<Vec<Self::Event>> {
        Ok(vec![Log::Created])
    }
}

#[cfg(feature = "orgeventstore")]
#[derive(Dispatcher)]
#[aggregate(Store)]
pub struct Dispatch;
