use spyne_syntax::token::TokenTree;

pub fn facade_quote() -> Vec<TokenTree> {
    spyne::macros::quote!(alpha beta)
}

pub fn internal_quote() -> Vec<TokenTree> {
    spyne_quote::quote_internal!(alpha)
}
