use trackable::error::TrackableError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    Failed,
}
impl trackable::error::ErrorKind for ErrorKind {}

#[derive(Debug, trackable::TrackableError)]
pub struct Error(TrackableError<ErrorKind>);

pub fn error() -> Error {
    ErrorKind::Failed.into()
}

pub fn underlying(value: Error) -> TrackableError<ErrorKind> {
    value.into()
}

mod kinds {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Alternate {
        Failed,
    }
    impl trackable::error::ErrorKind for Alternate {}
}

#[derive(Debug, trackable::TrackableError)]
#[trackable(error_kind = "kinds::Alternate")]
pub struct CustomError(TrackableError<kinds::Alternate>);

pub fn custom_error() -> CustomError {
    kinds::Alternate::Failed.into()
}

pub fn custom_underlying(value: CustomError) -> TrackableError<kinds::Alternate> {
    value.into()
}
