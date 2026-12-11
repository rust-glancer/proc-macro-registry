use miden_crypto_derive::{SilentDebug, SilentDisplay, WordWrapper};

#[derive(SilentDebug, SilentDisplay, WordWrapper)]
pub struct Digest(miden_field::Word);

pub fn raw() -> miden_field::Word {
    Digest::from_raw(miden_field::Word::default()).as_word()
}
