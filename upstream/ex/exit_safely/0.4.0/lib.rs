use std::process::{ExitCode, Termination};

#[derive(exit_safely::Termination)]
#[repr(u8)]
pub enum Outcome<T: Termination> {
    Okay(T) = 0,
    Invalid(String) = 22,
    Interrupted = 130,
}

pub fn status(outcome: Outcome<ExitCode>) -> ExitCode {
    outcome.report()
}
