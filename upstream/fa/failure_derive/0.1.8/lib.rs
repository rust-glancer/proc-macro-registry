use failure::Fail;
use std::fmt;

#[derive(Debug, Fail)]
#[fail(display = "could not load: {}", inner)]
pub struct LoadError {
    #[cause]
    inner: std::io::Error,
}

#[derive(Debug, Fail)]
pub enum ReadError {
    #[fail(display = "I/O: {}", _0)]
    Io(#[fail(cause)] std::io::Error),
    #[fail(display = "missing")]
    Missing,
}

#[derive(Debug, Fail)]
pub struct Status(pub u64);

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "status {}", self.0)
    }
}

pub fn cause_and_message(error: &LoadError) -> (Option<&dyn Fail>, String) {
    (error.cause(), error.to_string())
}
