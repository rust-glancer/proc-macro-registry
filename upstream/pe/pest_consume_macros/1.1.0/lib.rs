use pest_consume::{match_nodes, Error, Parser};

#[derive(Parser)]
#[grammar_inline = "phrase = { word }\nword = @{ ASCII_ALPHA+ }"]
pub struct Grammar;

type Node<'i> = pest_consume::Node<'i, Rule, ()>;

#[pest_consume::parser]
impl Grammar {
    fn word(input: Node<'_>) -> Result<String, Error<Rule>> {
        Ok(input.as_str().into())
    }

    fn phrase(input: Node<'_>) -> Result<String, Error<Rule>> {
        match_nodes!(input.into_children(); [word(text)] => Ok(text))
    }
}

pub fn check(text: &str) -> Result<String, Error<Rule>> {
    let input = Grammar::parse(Rule::phrase, text)?;
    Grammar::phrase(input.single()?)
}
