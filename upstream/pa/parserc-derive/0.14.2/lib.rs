use parserc::Input;
use parserc::syntax::{Char, Syntax};

#[derive(Syntax)]
pub struct Pair<I>
where
    I: Input<Item = char>,
{
    pub left: Char<I, '('>,
    pub right: Char<I, ')'>,
}
