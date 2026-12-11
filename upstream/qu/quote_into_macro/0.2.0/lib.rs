use proc_macro2::TokenStream;
use quote_into::quote_into;

pub fn append(mut output: TokenStream, value: TokenStream) -> TokenStream {
    let _: () = quote_into!(output += #value, #value);
    output
}
