pub mod inline {
    use pest::Parser;
    use pest_derive::Parser as GrammarParser;

    #[derive(GrammarParser)]
    #[grammar_inline = r#"word = { "a" }"#]
    pub struct Words;

    pub fn parse(
        input: &str,
    ) -> Result<pest::iterators::Pairs<'_, Rule>, pest::error::Error<Rule>> {
        Words::parse(Rule::word, input)
    }

    pub fn rules() -> &'static [Rule] {
        Rule::all_rules()
    }
}

pub mod file {
    use pest::Parser;
    use pest_derive::Parser as GrammarParser;

    #[derive(GrammarParser)]
    #[grammar = "grammar.pest"]
    #[non_exhaustive]
    pub struct Words<T: Clone>(T);

    pub fn parse(
        input: &str,
    ) -> Result<pest::iterators::Pairs<'_, Rule>, pest::error::Error<Rule>> {
        Words::<String>::parse(Rule::word, input)
    }
}
