use miden_diagnostics::{SourceSpan, Spanned};

#[derive(Spanned)]
pub struct Token {
    #[span]
    pub source: SourceSpan,
    pub label: String,
}

#[derive(Spanned)]
pub struct Located(Token);

#[derive(Spanned)]
pub enum Entry {
    Token(Token),
    Location(#[span] SourceSpan),
}

#[derive(Spanned)]
pub struct Labeled(String, #[span] SourceSpan);

pub fn span_of(record: &Labeled) -> SourceSpan {
    record.span()
}
