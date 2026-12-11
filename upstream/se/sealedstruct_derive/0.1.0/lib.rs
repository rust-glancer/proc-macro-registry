use sealedstruct::{IntoNested, Sealable};

#[derive(IntoNested, PartialEq)]
pub struct Word(pub String);

pub fn check(word: Word) -> sealedstruct::Result<Word> {
    word.seal().map(Word::open)
}
