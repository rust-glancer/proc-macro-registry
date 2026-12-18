#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error("could not read the file")]
    Io(#[from] std::io::Error),
    #[error("invalid text")]
    Text(#[source] std::str::Utf8Error),
}

#[test]
fn caller_can_convert_an_io_error() {
    let _: fn(std::io::Error) -> LoadError = |error| error.into();
}

// Enable this caller separately to see which conversion the compiler rejects.
#[cfg(feature = "check-negative")]
#[test]
fn caller_tries_to_convert_a_text_error() {
    let _: fn(std::str::Utf8Error) -> LoadError = |error| error.into(); // expected-error E0277
}

#[derive(Debug, thiserror::Error)]
#[error("load failed")]
pub struct LoadFailure {
    source: std::io::Error,
}

pub fn source(error: &LoadFailure) -> Option<&(dyn std::error::Error + 'static)> {
    std::error::Error::source(error)
}

fn describe(name: &&str) -> String {
    name.to_uppercase()
}

fn label(code: u8) -> String {
    code.to_string()
}

#[derive(Debug, thiserror::Error)]
#[error("unknown {}", describe(.name))]
pub struct Unknown<'a> {
    name: &'a str,
}

#[derive(Debug, thiserror::Error)]
pub enum InputError {
    #[error("expected {kind}", kind = crate::label(*.code))]
    Invalid { code: u8 },
}

#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct Wrapper<E>(#[from] E);

pub fn wrap(error: std::io::Error) -> impl std::error::Error {
    Wrapper::from(error)
}

#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct Boxed<E>(Box<E>);

pub fn boxed(error: std::io::Error) -> impl std::error::Error {
    Boxed(Box::new(error))
}
