use fuels::core::traits::{Parameterize, Tokenizable};
use fuels::types::{Token, errors::Error, param_types::ParamType};

#[derive(fuels::macros::Parameterize, fuels::macros::Tokenizable, fuels::macros::TryFrom)]
pub struct Receipt {
    pub amount: u64,
    #[Ignore]
    pub cached: bool,
}

#[derive(fuels::macros::Parameterize, fuels::macros::Tokenizable)]
pub enum Direction {
    Unset,
    Target(u64),
}

pub fn abi_type() -> ParamType {
    Receipt::param_type()
}

pub fn make_token(direction: Direction) -> Token {
    direction.into_token()
}

pub fn decode(bytes: &[u8]) -> Result<Receipt, Error> {
    Receipt::try_from(bytes)
}
