use procmeta::prelude::{
    quote, Attribute, Converter, Error, GetTokenStream, Meta, MetaParser, ParseStream, Span,
    Spanned, TokenStream,
};
use syn::LitStr;

#[derive(MetaParser)]
pub enum DebugOption {
    #[name("label")]
    Label(#[converter(LitStr)] String),
    #[name("enable")]
    Enable,
}

#[derive(MetaParser)]
pub struct Named {
    pub label: LitStr,
}

#[derive(GetTokenStream)]
pub struct OptionPair {
    pub value: i32,
    pub name: String,
}

#[derive(GetTokenStream)]
pub enum Element {
    Label(String),
    Enable,
}

pub fn parse() -> syn::Result<DebugOption> {
    syn::parse_str("label(\"demo\")")
}

pub fn emit() -> TokenStream {
    OptionPair {
        value: 4,
        name: "demo".to_owned(),
    }
    .get_token_stream()
}
