use syn::ext::IdentExt;

#[derive(derive_syn_parse::Parse)]
pub struct Binding {
    pub name: syn::Ident,
    pub ty: syn::Type,
}

#[derive(derive_syn_parse::Parse)]
pub struct Grouped {
    #[paren]
    pub group: syn::token::Paren,
    #[inside(group)]
    #[call(syn::Ident::parse_any)]
    pub name: syn::Ident,
}

#[derive(derive_syn_parse::Parse)]
pub enum Entry {
    #[peek(syn::Ident, name = "identifier")]
    Name(syn::Ident),
}

pub fn binding() -> syn::Result<Binding> {
    syn::parse_str("number u32")
}

pub fn grouped() -> syn::Result<Grouped> {
    syn::parse_str("(type)")
}

pub fn entry() -> syn::Result<Entry> {
    syn::parse_str("name")
}

#[derive(derive_syn_parse::Parse)]
pub struct Name<T: Clone> {
    pub item: T,
}

pub fn parse_name() -> syn::Result<Name<syn::Ident>> {
    syn::parse_str("example")
}
