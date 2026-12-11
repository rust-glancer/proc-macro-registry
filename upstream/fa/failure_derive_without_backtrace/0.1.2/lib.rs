extern crate failure;
extern crate failure_derive_without_backtrace;

use failure_derive_without_backtrace::Fail;

#[derive(Debug, Fail)]
#[fail(display = "parse error")]
pub struct ParseError;

#[derive(Debug, Fail)]
#[fail(display = "input error")]
pub struct InputError {
    #[cause]
    source: ParseError,
}
