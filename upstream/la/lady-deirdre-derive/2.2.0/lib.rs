use lady_deirdre::analysis::Feature;
use lady_deirdre::lexis::Token;
use lady_deirdre::syntax::Node;

#[derive(Clone, Copy, PartialEq, Eq, Token)]
#[repr(u8)]
pub enum Lexeme {
    Eoi = 0,
    Unknown = 1,
    #[rule('a')]
    Letter,
}

#[derive(Node)]
#[token(Lexeme)]
pub enum Syntax {
    #[root]
    #[rule($Letter)]
    Root,
}

#[derive(Feature)]
#[node(Syntax)]
pub struct Empty;
