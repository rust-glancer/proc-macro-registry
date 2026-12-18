use manyhow::manyhow;
use proc_macro2::TokenStream;

#[manyhow(proc_macro, input_as_dummy)]
pub fn passthrough(input: TokenStream) -> manyhow::Result<TokenStream> {
    Ok(input)
}

#[manyhow(proc_macro_derive(Marker, attributes(marker)), impl_fn)]
pub fn marker(_input: TokenStream) -> manyhow::Result<TokenStream> {
    Ok(TokenStream::new())
}

#[manyhow(item_as_dummy)]
#[proc_macro_attribute]
pub fn trace(_args: TokenStream, item: TokenStream) -> manyhow::Result<TokenStream> {
    Ok(item)
}

mod internal {
    pub fn expand(input: proc_macro2::TokenStream) -> proc_macro2::TokenStream {
        input
    }
}

#[manyhow(proc_macro)]
pub use internal::expand;
