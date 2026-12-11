use rustfsm::{StateMachine, TransitionResult};
use squads_rustfsm_procmacro::fsm;
use std::convert::Infallible;

pub enum Command {}

#[derive(Clone)]
pub struct One;

#[derive(Clone)]
pub struct Two;

impl One {
    fn on_event(self, _payload: String) -> MachineTransition<Two> {
        TransitionResult::ok(Vec::new(), Two)
    }
}

fsm! {
    pub name Machine; command Command; error Infallible;
    One --(Payload(String), on_event)--> Two;
}

pub fn make_machine() -> Machine {
    Machine::from_parts(MachineState::One(One), ())
}
