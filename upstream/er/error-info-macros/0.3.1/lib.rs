use error_info::ErrorInfo;
use http::StatusCode;

#[derive(ErrorInfo)]
pub enum Problem {
    #[error(status = StatusCode::NOT_FOUND, message = "Missing resource")]
    Missing,
    #[error(message = "Access denied", status = StatusCode::FORBIDDEN)]
    Forbidden,
}
