use masterror::{AppCode, AppErrorKind, Masterror, mapping::HttpMapping};
use masterror_derive::Error;

#[derive(Debug, Error)]
pub enum ReadError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("empty input")]
    Empty,
}

#[derive(Debug, Masterror)]
#[error("missing flag")]
#[masterror(code = AppCode::NotFound, category = AppErrorKind::NotFound, map.grpc = 5)]
pub struct MissingFlag;

pub fn mapping() -> HttpMapping {
    MissingFlag::HTTP_MAPPING
}
