use anchor_lang::prelude::*;

#[error_code(offset = 7000)]
pub enum BadInput {
    #[msg("Record is missing")]
    Missing,
    Invalid = 10,
}

pub fn missing() -> anchor_lang::error::Error {
    error!(BadInput::Missing)
}
