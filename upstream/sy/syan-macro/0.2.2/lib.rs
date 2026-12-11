use syan::literal::Integer;
use syan::parse::{Parse, Unparse};
use syan::span::Spanned;
use syan::visit::Ast;

#[derive(Ast, Parse, Unparse)]
pub struct Pair {
    pub key: Integer,
    pub value: Integer,
}

pub fn parse_pair(source: &str) -> Option<Pair> {
    Parse::parse(source).ok()
}

pub fn check_marker<T: Ast>() {}

#[derive(Spanned)]
pub struct DelimitedTokens {
    pub opening: proc_macro2::TokenTree,
    pub closing: proc_macro2::TokenTree,
}
