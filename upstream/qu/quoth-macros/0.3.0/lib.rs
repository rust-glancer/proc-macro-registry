use quoth::{Parsable, ParsableExt, ParseStream, Result, Span, Spanned};

#[derive(Clone, Debug, PartialEq, Eq, Hash, ParsableExt, Spanned)]
pub struct Keyword(Span);

impl Parsable for Keyword {
    fn parse(stream: &mut ParseStream) -> Result<Self> {
        Ok(Self(stream.parse_istr("where")?.span()))
    }
}

#[derive(Spanned)]
pub struct Label {
    pub text: String,
    pub origin: quoth::Span,
}

pub fn parse_keyword(text: &str) -> Result<Keyword> {
    text.parse()
}
