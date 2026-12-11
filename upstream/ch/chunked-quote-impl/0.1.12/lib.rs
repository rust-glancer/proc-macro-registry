use proc_macro2::{Span, TokenStream, TokenTree};

pub fn stream(ty: proc_macro2::Ident, span: Span) -> TokenStream {
    let mut output = chunked_quote::quote!(#ty);
    chunked_quote::chunk!(output, #ty);
    chunked_quote::chunk_spanned!(output, span, keyword);
    chunked_quote::quote_spanned!(span, #output)
}

pub fn tokens(span: Span) -> TokenTree {
    chunked_quote::token!(42, span)
}
