use genco::prelude::*;

pub fn word() -> rust::Tokens {
    quote! { token }
}

pub fn code(message: &str) -> rust::Tokens {
    quote! {
        fn greet() {
            println!($[str]($[const](message)));
        }
    }
}

pub fn add_word(stream: &mut rust::Tokens) {
    quote_in! { *stream => token }
}

pub fn deferred() -> impl FormatInto<Rust> {
    quote_fn! { token }
}
