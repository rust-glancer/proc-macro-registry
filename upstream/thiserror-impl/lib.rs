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
