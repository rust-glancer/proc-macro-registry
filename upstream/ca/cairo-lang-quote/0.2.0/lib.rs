use cairo_lang_macro::{quote, quote_format, TokenStream};

pub fn module(module_name: TokenStream) -> TokenStream {
    quote! { #[plugin] mod #module_name {} }
}

pub fn function(name: TokenStream, body: TokenStream) -> TokenStream {
    quote! { fn #name() { #body } }
}

pub fn reorder(left: TokenStream, right: TokenStream) -> TokenStream {
    quote_format!("{1} {0}", left, right)
}
