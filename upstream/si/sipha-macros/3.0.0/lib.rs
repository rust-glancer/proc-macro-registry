use sipha::parse::builder::BuiltGraph;
use sipha::tree::red::SyntaxNode;
use sipha::{AstNode, SyntaxKinds, sipha_grammar};

#[repr(u16)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, SyntaxKinds)]
pub enum Kind {
    Root,
    Word,
}

#[derive(AstNode)]
#[ast(kind = Kind::Root)]
pub struct Root(SyntaxNode);

pub fn grammar() -> BuiltGraph {
    sipha_grammar! {
        word = #[node(Kind::Root)] "yes";
    }
}
