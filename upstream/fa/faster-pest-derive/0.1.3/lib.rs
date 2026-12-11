use faster_pest::{Error, IdentTrait, Pairs2, Parser};

#[derive(Parser)]
#[grammar = "grammar.pest"]
pub struct Reader;

pub fn parse(input: &str) -> Result<Pairs2<'_, Ident<'_>>, Error> {
    Reader::parse(Rule::word, input)
}
