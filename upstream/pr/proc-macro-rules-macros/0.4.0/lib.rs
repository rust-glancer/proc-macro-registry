pub fn identifier(tokens: proc_macro2::TokenStream) -> String {
    proc_macro_rules::rules! {
        tokens => { ($name:ident) => { name.to_string() } }
    }
}
