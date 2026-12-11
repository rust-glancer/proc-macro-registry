extern crate proc_macro;

#[derive(zyn::Attribute)]
#[zyn("config", unique)]
struct Config {
    #[zyn(default = String::new())]
    name: String,
}

#[derive(zyn::Attribute)]
enum Mode {
    Fast,
    Slow,
}

#[zyn::derive("Marked", attributes(marked))]
fn marked() -> zyn::TokenStream {
    let item = zyn::TokenStream::new();
    zyn::zyn! { {{ item }} }
}

#[zyn::attribute]
fn tagged() -> zyn::TokenStream {
    zyn::zyn! {}
}
