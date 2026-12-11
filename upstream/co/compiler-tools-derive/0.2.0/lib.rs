use compiler_tools::{Spanned, TokenParse};
use compiler_tools_derive::token_parse;

#[token_parse]
#[derive(Clone, Copy, PartialEq)]
pub enum Token<'text> {
    Plus = "+",
    #[token(parse_fn = "read_word")]
    Word(&'text str),
    #[token(illegal)]
    Unknown,
}

fn read_word(text: &str) -> Option<(&str, &str)> {
    text.strip_prefix("word").map(|rest| ("word", rest))
}

pub fn next(input: &str) -> Option<Spanned<Token<'_>>> {
    Tokenizer::new(input).next()
}
