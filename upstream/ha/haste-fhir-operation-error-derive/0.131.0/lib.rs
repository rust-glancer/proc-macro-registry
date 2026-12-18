use haste_fhir_operation_error::OperationOutcomeError;
use haste_fhir_operation_error::derive::OperationOutcomeError;

#[derive(OperationOutcomeError)]
pub enum LookupError {
    #[error(code = "not-found", diagnostic = "{arg0}")]
    Missing(String),
    #[fatal(code = "exception")]
    Io(#[from] std::io::Error),
}

pub fn io_outcome(error: std::io::Error) -> OperationOutcomeError {
    LookupError::from(error).into()
}
