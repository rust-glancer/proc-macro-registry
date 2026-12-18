use snafu::{ErrorCompat, Snafu as Describe};

#[derive(Describe, Debug)]
#[snafu(visibility(pub))]
pub enum DecodeError {
    #[snafu(display("Missing field {name}"), context(name(MissingField)))]
    Missing { name: String },
    #[snafu(transparent)]
    Read { source: std::io::Error },
}

#[derive(Describe, Debug)]
pub struct PublicError(DecodeError);

pub fn missing() -> PublicError {
    let error = MissingField { name: "version" }.build();
    let _ = error.backtrace();
    error.into()
}

pub fn failed() -> Result<(), DecodeError> {
    MissingField { name: "id" }.fail()
}

pub fn wrap(io: std::io::Error) -> DecodeError {
    io.into()
}

#[cfg(feature = "check-negative")]
fn cannot_skip_the_inner_error(io: std::io::Error) -> PublicError {
    io.into() // expected-error E0277
}
