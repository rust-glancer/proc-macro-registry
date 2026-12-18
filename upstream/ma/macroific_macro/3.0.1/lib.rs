use macroific::attr_parse::prelude::*;

#[derive(AttributeOptions)]
pub struct Options {
    #[attr_opts(rename = "count", default = false)]
    pub count: u8,
    #[attr_opts(default = default_label)]
    pub label: String,
}

#[derive(ParseOption)]
pub struct Nested {
    pub limit: u8,
}

#[derive(ParseOption)]
#[attr_opts(from_parse)]
pub struct Word(pub syn::Ident);

impl syn::parse::Parse for Word {
    fn parse(stream: syn::parse::ParseStream) -> syn::Result<Self> {
        stream.parse().map(Self)
    }
}

fn default_label() -> String {
    String::from("owner")
}

#[derive(AttributeOptions, ParseOption)]
pub struct Marker();
