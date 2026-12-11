use error_utils_derive::Errors;

#[derive(Debug, Errors)]
pub enum Failure {
    #[error("no route")]
    NoRoute,
    #[error("coordinates {}, {}")]
    Coordinates(i32, i32),
    #[error(from)]
    Io(std::io::Error),
}

pub fn render(error: std::io::Error) -> String {
    Failure::from(error).to_string()
}
