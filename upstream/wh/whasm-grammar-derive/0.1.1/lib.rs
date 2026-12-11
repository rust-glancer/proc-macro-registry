use whasm_grammar_derive::Grammar;

#[derive(Grammar)]
pub struct Header {
    pub length: u32,
}

#[derive(Grammar)]
pub struct Counts(u32, u32);
