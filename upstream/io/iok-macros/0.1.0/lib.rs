use iok::{Span as _, ast_node};

#[ast_node]
pub struct Node {
    pub text: String,
}

#[ast_node]
pub enum Syntax {
    Missing,
    Token(Node),
}

pub fn missing(span: std::ops::Range<usize>) -> Syntax {
    Syntax::Missing(span.into())
}
