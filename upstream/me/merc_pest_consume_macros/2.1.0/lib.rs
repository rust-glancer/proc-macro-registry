use merc_pest_consume::{Error, Node};

#[derive(merc_pest_consume::Parser)]
#[grammar_inline = "word = { ASCII_ALPHA+ }"]
pub struct Words;

merc_pest_consume::declare_parser!(parser = Words);

#[merc_pest_consume::parser_methods]
impl Words {
    pub fn word(input: Node<'_, Rule, ()>) -> Result<String, Error<Rule>> {
        Ok(input.as_str().into())
    }
}

mod combined {
    use super::{Error, Node};

    #[derive(merc_pest_consume::Parser)]
    #[grammar_inline = "word = { ASCII_ALPHA+ }"]
    pub struct Words;

    #[merc_pest_consume::parser]
    impl Words {
        pub fn word(input: Node<'_, Rule, ()>) -> Result<String, Error<Rule>> {
            Ok(input.as_str().into())
        }
    }
}
