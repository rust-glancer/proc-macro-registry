use lgwks_macros::Error;

#[derive(Debug, Error)]
#[error("invalid byte {byte}")]
pub struct ReadError {
    byte: u8,
}

pub fn text(error: ReadError) -> String {
    error.to_string()
}
