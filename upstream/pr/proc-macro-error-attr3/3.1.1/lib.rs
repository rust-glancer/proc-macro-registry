use proc_macro::TokenStream;
use proc_macro_error3::proc_macro_error;

#[proc_macro_error]
#[proc_macro]
pub fn echo(input: TokenStream) -> TokenStream {
    helper(input)
}

#[proc_macro_error(allow_not_macro, assert_unwind_safe)]
fn helper(input: TokenStream) -> TokenStream {
    input
}
