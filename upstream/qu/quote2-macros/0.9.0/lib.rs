use quote2::proc_macro2::{Ident, Span, TokenStream};
use quote2::Quote;

pub fn tokens(ident: Ident, span: Span) -> TokenStream {
    let mut tokens = TokenStream::new();
    quote2::quote!(tokens, { pub struct #ident });
    quote2::quote_spanned!(span, tokens, { impl });
    quote2::quote!(tokens, { std::ffi::CString });
    quote2::quote_spanned!(span, tokens, { core::fmt });
    tokens
}
