use parsyng::proc_macro::{Span, TokenStream};

pub fn tokens(value: u8) -> TokenStream {
    parsyng::quote! { const ANSWER: u8 = #value; }
}

pub fn spanned(span: Span, value: u8) -> TokenStream {
    parsyng::quote_spanned! { span => const ANSWER: u8 = #value; }
}
