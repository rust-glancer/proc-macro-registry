use jkcenum::{FromInt, JkcEnum};

#[derive(JkcEnum)]
#[jenum(lowercase)]
pub enum Action {
    #[jenum(alias = "r")]
    Read = 1,
    Write,
    #[jenum(range = "3..=5")]
    Special,
    #[jenum(default)]
    Unknown,
}

pub fn parse_number(value: isize) -> Result<Action, jkcenum::errors::FromIntParseError> {
    Action::from_int(value)
}
