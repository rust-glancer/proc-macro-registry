use logos::Logos;
use logos_display::{Debug, Display};

#[derive(Logos, Debug, Display)]
#[display_concat(" or ")]
pub enum Token {
    #[token("if")]
    #[token("else")]
    Keyword,
    #[regex("[0-9]", |lex| lex.slice().as_bytes()[0])]
    #[display_override("number")]
    Number(u8),
}

pub fn describe(token: Token) -> String {
    format!("{token} {token:?}")
}
