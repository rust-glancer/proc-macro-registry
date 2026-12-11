use darling::FromMeta;
use proc_macro2::TokenStream;
use rsmack_utils::megamac::ExecEnv;

#[derive(Debug, FromMeta)]
pub struct Args {}

pub fn exec(_: Args, _: ExecEnv) -> TokenStream {
    "const GREETING: &str = \"hello\";"
        .parse()
        .expect("fixture emits a valid constant")
}
