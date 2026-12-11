use plex::{lexer, parser};

#[derive(Clone, Copy)]
pub enum Token {
    Number(u8),
}

lexer! {
    pub fn take_number(text: 'a) -> Token;
    "[0-9]+" => Token::Number(text.parse().expect("digits fit into a byte")),
}

use Token::Number;

parser! {
    pub fn parse_number(Token, ());
    start: u8 { Number(n) => n }
}
