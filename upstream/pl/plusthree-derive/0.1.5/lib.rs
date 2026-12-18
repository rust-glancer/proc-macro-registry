use plusthree::prelude::*;

#[derive(Context, Clone, Default)]
pub struct Ctx {
    pub count: u32,
}

#[derive(Event, Clone)]
pub enum Ev {
    #[event(rename = "start.now")]
    Start,
}

#[derive(Debug)]
pub enum Fx {
    Print,
}

plusthree::machine! {
    pub Counter { context: Ctx, events: Ev, effects: Fx }
    id: "counter",
    initial: ready,
    states: { ready: {} }
}

pub fn build() -> Result<plusthree::Machine<Counter>, plusthree::ir::BuildError> {
    Counter::build()
}
