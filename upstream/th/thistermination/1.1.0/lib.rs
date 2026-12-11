use std::fmt;

use thistermination::{Termination, TerminationFull, TerminationNoDebug};

#[derive(Termination)]
#[termination(exit_code(9))]
pub enum Simple {
    #[termination(exit_code(7), msg("failure"))]
    Failed,
    Other,
}

impl fmt::Display for Simple {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("simple")
    }
}

#[derive(TerminationNoDebug)]
pub enum Status {
    #[termination(exit_code(7))]
    Failed,
    Other,
}

#[derive(TerminationFull)]
#[termination(msg("failed"))]
pub enum Fault {
    #[termination(msg("failed {error:?}"))]
    Io {
        #[from]
        error: std::io::Error,
    },
    Parse(#[from] std::num::ParseIntError),
}

pub fn report(error: std::io::Error) -> (String, std::process::ExitCode) {
    use std::process::Termination as _;
    let fault = Fault::from(error);
    (fault.to_string(), fault.report())
}
