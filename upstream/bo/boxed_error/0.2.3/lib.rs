use boxed_error::Boxed;
use std::fmt;

#[derive(Debug)]
pub struct FailureKind;

impl fmt::Display for FailureKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("failure")
    }
}

impl std::error::Error for FailureKind {}

#[derive(Debug, Boxed)]
pub struct Failure(Box<FailureKind>);

pub fn boxed() -> (Failure, Failure) {
    (FailureKind.into_box(), Failure::from(FailureKind))
}
