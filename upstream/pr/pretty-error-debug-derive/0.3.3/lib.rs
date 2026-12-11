use core::fmt;
use pretty_error_debug_derive::PrettyDebug;

#[derive(PrettyDebug)]
pub enum Failure<T> {
    Invalid(T),
}

impl<T> fmt::Display for Failure<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("invalid value")
    }
}

impl<T> core::error::Error for Failure<T> {}
