use rust_fsm::state_machine;

pub enum Event {
    Start,
    Reset,
    Stop,
}

pub enum State {
    On,
    Off,
}

pub enum Signal {
    Started,
}

state_machine! {
    /// A signal.
    #[state_machine(input(crate::Event), state(crate::State), output(crate::Signal))]
    pub signal(Off)
    Off => { Start => On [Started], Reset => Off },
    On(Stop) => Off,
}

pub fn new_signal() -> signal::StateMachine {
    signal::StateMachine::new()
}
