use rustfsm::{StateMachine, TransitionResult};
use rustfsm_procmacro::fsm;
use std::convert::Infallible;

#[derive(Clone)]
pub struct Locked;

#[derive(Clone)]
pub struct Unlocked;

pub enum Command {}

fsm! {
    pub name Gate; command Command; error Infallible;
    Locked --(Open, on_open) --> Unlocked;
}

impl Locked {
    fn on_open(self) -> GateTransition<Unlocked> {
        TransitionResult::ok(vec![], Unlocked)
    }
}

pub fn gate() -> Gate {
    Gate::from_parts((), GateState::Locked(Locked))
}
