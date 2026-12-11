use derive_quote_to_tokens::ToTokens;
use syn::{Ident, Token};

#[derive(ToTokens)]
pub struct Tag {
    pub open: Token![<],
    pub name: Ident,
    pub close: Token![>],
}

#[derive(derive_quote_to_tokens::ToTokens)]
pub enum Atom {
    Unit,
    Name(proc_macro2::Ident),
    Pair {
        tokens: proc_macro2::Ident,
        value: proc_macro2::Literal,
    },
}

pub fn quote_atom(atom: &Atom) -> proc_macro2::TokenStream {
    quote::ToTokens::to_token_stream(atom)
}
