use quasiquote::{proc_macro2::TokenStream, quasiquote};

pub fn template(name: quasiquote::proc_macro2::Ident) -> TokenStream {
    quasiquote! { pub fn #{name.clone()}() { let _ = stringify!(#name); } }
}
