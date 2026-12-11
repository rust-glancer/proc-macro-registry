use quote::ToTokens as _;
use syn::{LitInt, LitStr, token};

#[derive(structmeta::Parse, structmeta::ToTokens)]
struct Wrapped(#[to_tokens("[")] token::Bracket, LitInt);

#[derive(structmeta::StructMeta)]
#[struct_meta(name_filter = "snake_case")]
struct Args {
    #[struct_meta(unnamed)]
    path: LitStr,
    #[struct_meta(name = "show_steps")]
    verbose: bool,
}

pub fn roundtrip(tokens: proc_macro2::TokenStream) -> syn::Result<proc_macro2::TokenStream> {
    Ok(syn::parse2::<Wrapped>(tokens)?.into_token_stream())
}

pub fn arguments(tokens: proc_macro2::TokenStream) -> syn::Result<(String, bool)> {
    let args = syn::parse2::<Args>(tokens)?;
    Ok((args.path.value(), args.verbose))
}
