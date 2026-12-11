use fack_macro::Error;

#[derive(Debug, Error)]
#[error("read failed")]
#[error(source(io))]
pub struct ReadFailed {
    pub io: std::io::Error,
}

#[derive(Debug, Error)]
#[error(transparent)]
pub struct Transparent(pub std::io::Error);
