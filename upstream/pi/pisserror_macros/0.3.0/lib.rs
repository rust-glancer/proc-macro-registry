use pisserror::Error;

#[derive(Debug, Error)]
pub enum Problem {
    #[error("missing")]
    Missing,
    #[error(transparent)]
    Io(#[from] std::io::Error),
}
