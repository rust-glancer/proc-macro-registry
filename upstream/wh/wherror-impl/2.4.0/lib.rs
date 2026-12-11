use wherror::Error;

#[derive(Debug, Error)]
pub enum Failure {
    #[error("io error at {at}: {source}")]
    Io {
        #[from]
        source: std::io::Error,
        at: &'static std::panic::Location<'static>,
    },
    #[error("other error")]
    Other,
}

pub fn caller(error: std::io::Error) -> Option<&'static std::panic::Location<'static>> {
    Failure::from(error).location()
}
