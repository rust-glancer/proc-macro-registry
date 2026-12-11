use fmt_derive::{Debug, Display};
use fmt_derive_proc::Fmt;

#[derive(Debug)]
pub struct Record<T> {
    pub payload: T,
    #[debug(ignore)]
    pub secret: String,
}

#[derive(Display)]
pub enum Status {
    #[fmt("bad: {reason}")]
    Error {
        reason: String,
    },
    Success,
}

#[derive(Fmt)]
#[fmt("both")]
pub struct Both;
