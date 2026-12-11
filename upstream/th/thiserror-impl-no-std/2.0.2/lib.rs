#![no_std]
#![allow(dead_code)]

use thiserror_no_std::Error;

#[derive(Debug, Error)]
#[error("invalid data")]
struct Cause;

#[derive(Debug, Error)]
enum Load {
    #[error("could not load")]
    Input(#[from] Cause),
    #[error("invalid text")]
    Text(#[source] core::str::Utf8Error),
}

#[derive(Debug, Error)]
#[error("wrapped cause is optional")]
struct Optional {
    #[from]
    cause: Option<Cause>,
}

#[derive(Debug, Error)]
#[error(transparent)]
struct Wrapped(#[from] Cause);

fn check() {
    let load: Load = Cause.into();
    let _: core::fmt::Arguments<'_> = format_args!("{load}");
    let _: Optional = Cause.into();
    let _: Wrapped = Cause.into();
}
