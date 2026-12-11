use flub::Error;

#[derive(Debug, Error)]
pub enum Fault {
    #[error("bad input")]
    Invalid,
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

pub fn convert(source: std::io::Error) -> Fault {
    source.into()
}

#[derive(Debug, Error)]
#[error("read failed")]
pub struct ReadError {
    #[from]
    cause: std::io::Error,
    trace: std::backtrace::Backtrace,
}

pub fn traced(source: std::io::Error) -> ReadError {
    source.into()
}
