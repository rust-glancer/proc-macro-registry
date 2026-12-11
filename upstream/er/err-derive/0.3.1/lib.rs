#[derive(Debug, err_derive::Error)]
#[error(no_from)]
pub enum Failure {
    #[error(display = "storage failed: {}", _0)]
    Io(#[error(source, from)] Box<std::io::Error>),
    #[error(display = "format failed: {}", _0)]
    Format(#[source] std::fmt::Error),
}

pub fn convert(error: std::io::Error) -> Failure {
    error.into()
}

pub fn describe(error: &Failure) -> String {
    error.to_string()
}

pub fn source(error: &Failure) -> Option<&(dyn std::error::Error + 'static)> {
    std::error::Error::source(error)
}
