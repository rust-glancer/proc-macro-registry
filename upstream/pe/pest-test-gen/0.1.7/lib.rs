#[derive(pest_derive::Parser)]
#[grammar_inline = "number = { ASCII_DIGIT+ }"]
pub struct NumberParser;

#[pest_test_gen::pest_tests(
    crate::NumberParser,
    crate::Rule,
    "number",
    dir = ".",
    ext = "pest-case"
)]
#[cfg(test)]
mod parser_tests {}
