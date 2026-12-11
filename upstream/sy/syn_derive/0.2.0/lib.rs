#[derive(syn_derive::Parse, syn_derive::ToTokens)]
pub struct Named {
    pub key: syn::Ident,
    #[syn(parenthesized)]
    pub group: syn::token::Paren,
    #[syn(in = group)]
    pub value: syn::LitStr,
}

#[derive(syn_derive::Parse, syn_derive::ToTokens)]
pub struct Argument {
    #[parse(syn::Pat::parse_multi, boxed)]
    pub pattern: Box<syn::Pat>,
    #[to_tokens(append)]
    pub name: syn::Ident,
}

fn append(tokens: &mut proc_macro2::TokenStream, name: &syn::Ident) {
    quote::ToTokens::to_tokens(name, tokens);
}
