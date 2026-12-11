use string_enum::StringEnum;

#[derive(StringEnum)]
pub enum Token {
    /// `canonical`
    #[string_enum(alias("old"))]
    Word,
    /// `symbol`
    Symbol,
}

pub fn parse(text: &str) -> Result<Token, ()> {
    text.parse()
}
