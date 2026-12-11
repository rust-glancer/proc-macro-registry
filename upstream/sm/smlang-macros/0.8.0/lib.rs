use smlang::statemachine;

statemachine! {
    transitions: {
        *Idle + Tick [check] / record = _,
    }
}

pub struct Context(pub usize);

impl StateMachineContext for Context {
    fn check(&self) -> Result<bool, ()> {
        Ok(true)
    }

    fn record(&mut self) -> Result<(), ()> {
        self.0 += 1;
        Ok(())
    }
}

pub fn run() -> Result<usize, Error> {
    let mut machine = StateMachine::new(Context(0));
    machine.process_event(Events::Tick)?;
    Ok(machine.context().0)
}

statemachine! {
    name: Timer,
    transitions: {
        *Idle + Tick = _,
    },
}

impl TimerStateMachineContext for Context {}

pub fn run_timer() -> Result<(), TimerError> {
    let mut machine = TimerStateMachine::new(Context(0));
    machine.process_event(TimerEvents::Tick)?;
    Ok(())
}
