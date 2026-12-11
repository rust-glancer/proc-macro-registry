mod payload {
    #[macro_magic::export_tokens]
    pub struct Input;

    #[macro_magic::export_tokens_no_emit]
    struct Descriptor;
}

pub fn import_input() -> macro_magic::__private::TokenStream2 {
    macro_magic::import_tokens!(let input = payload::Input);
    input
}
