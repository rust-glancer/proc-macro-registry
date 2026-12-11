use enum_from_str::ParseEnumVariantError;
use enum_from_str_derive::FromStr;

#[derive(FromStr)]
pub enum Mode {
    #[from_str = "quick"]
    Fast,
    Slow,
}

pub fn parse(text: &str) -> Result<Mode, ParseEnumVariantError> {
    text.parse()
}
