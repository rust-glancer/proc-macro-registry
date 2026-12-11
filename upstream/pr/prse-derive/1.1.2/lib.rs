use prse_derive::{parse, try_parse, Parse};

#[derive(Parse)]
#[prse = "({})"]
pub struct Value(pub u32);

pub fn number(input: &str) -> u32 {
    parse!(input, "{}")
}

pub fn maybe_number(input: &str) -> Result<u32, prse::ParseError> {
    try_parse!(input, "{}")
}
