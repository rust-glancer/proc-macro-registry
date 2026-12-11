#[derive(thiserror::Error, thiserror_ext::ReportDebug, thiserror_ext::Box)]
#[thiserror_ext(newtype(name = Failure))]
pub enum FailureKind {
    #[error("missing")]
    Missing,
}

#[derive(Debug, thiserror::Error, thiserror_ext::Arc)]
#[thiserror_ext(newtype(name = Shared))]
#[error("shared cause")]
pub struct Cause;

pub fn own_error() -> FailureKind {
    let error = Failure::from(FailureKind::Missing);
    error.into_inner()
}

pub fn shared_error() -> Shared {
    let error = Shared::from(Cause);
    let _ = error.inner();
    error.clone()
}
