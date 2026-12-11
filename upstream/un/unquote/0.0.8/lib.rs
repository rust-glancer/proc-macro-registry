use syn::{parse::ParseStream, Ident, Result};
use unquote::unquote;

pub fn parse_word(input: ParseStream<'_>) -> Result<Ident> {
    unquote!(input, #let word);
    Ok(word)
}

pub fn parse_named(input: ParseStream<'_>) -> Result<Ident> {
    let word: Ident;
    unquote!(input, static #word);
    Ok(word)
}
