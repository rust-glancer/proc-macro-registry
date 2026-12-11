#[macro_use]
extern crate robin;

use robin::prelude::*;

jobs! {
    Notify,
}

impl Notify {
    fn perform(_payload: u32, _con: &WorkerConnection) -> JobResult {
        Ok(())
    }
}

#[derive(EachVariant)]
pub enum State {
    Draft,
    Sent,
}

pub fn states() -> Vec<State> {
    State::all_variants()
}
