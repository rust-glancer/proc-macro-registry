#[derive(pest_derive::Parser)]
#[grammar_inline = "word = { ASCII_ALPHA+ }"]
pub struct Parser;

#[derive(pest_ast::FromPest)]
#[pest_ast(rule(Rule::word))]
pub struct Word<'pest> {
    #[pest_ast(outer(with(span_text)))]
    pub text: &'pest str,
}

fn span_text<'pest>(span: pest::Span<'pest>) -> &'pest str {
    span.as_str()
}
