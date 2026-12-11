use parse_that_egraph::{Id, Language};
use parse_that_egraph_derive::Language;

#[derive(Clone, PartialEq, Eq, Hash, Language)]
pub enum Node {
    Empty,
    Add([Id; 2]),
    Wrap { value: Id },
    Text(String),
    List(Vec<Id>),
}

pub fn children(node: &mut Node) -> &mut [Id] {
    node.children_mut()
}
