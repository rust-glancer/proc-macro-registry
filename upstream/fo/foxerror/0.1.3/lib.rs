#[derive(Debug, foxerror::FoxError)]
pub enum Failure<'a> {
    Invalid,
    #[err(msg = "external", from)]
    External(&'a str),
}
