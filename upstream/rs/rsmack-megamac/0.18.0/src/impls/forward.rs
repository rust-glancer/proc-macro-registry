use darling::FromMeta;
use proc_macro2::TokenStream;
use quote::ToTokens;
use rsmack_utils::megamac::ExecEnv;

#[derive(Debug, FromMeta)]
pub struct Args {}

pub fn exec(_: Args, item: syn::ItemFn, _: ExecEnv) -> TokenStream {
    item.into_token_stream()
}
