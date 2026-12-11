#[derive(parse_variants::Parse)]
pub enum Entry {
    Ident(syn::Ident),
    Pair {
        left: syn::LitInt,
        right: syn::Ident,
    },
}
