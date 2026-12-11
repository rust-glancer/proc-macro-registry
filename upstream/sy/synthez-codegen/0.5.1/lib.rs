use synthez::{ParseAttrs, ToTokens, proc_macro2::TokenStream};

#[derive(ToTokens)]
#[to_tokens(append(first, second))]
pub struct Generator;

impl Generator {
    fn first(&self) -> TokenStream {
        synthez::quote::quote!(
            struct First;
        )
    }
    fn second(&self) -> TokenStream {
        synthez::quote::quote!(
            struct Second;
        )
    }
}

#[derive(Default, ParseAttrs)]
pub struct Options {
    #[parse(value)]
    pub name: Option<synthez::syn::LitStr>,
}
