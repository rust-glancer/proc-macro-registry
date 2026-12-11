use cairo_lang_macro::{
    attribute_macro, derive_macro, executable_attribute, fingerprint, inline_macro, post_process,
    PostProcessContext, ProcMacroResult, TokenStream,
};

#[attribute_macro(parent = "examples")]
fn decorate(_args: TokenStream, body: TokenStream) -> ProcMacroResult {
    ProcMacroResult::new(body)
}

#[inline_macro]
fn touch(tokens: TokenStream) -> ProcMacroResult {
    ProcMacroResult::new(tokens)
}

#[derive_macro]
fn model(tokens: TokenStream) -> ProcMacroResult {
    ProcMacroResult::new(tokens)
}

#[post_process]
fn report(_context: PostProcessContext) {}

#[fingerprint]
fn cache_key() -> u64 {
    42
}

executable_attribute!("test_only");
