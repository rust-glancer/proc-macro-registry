use locspan_derive::{
    StrippedEq, StrippedHash, StrippedOrd, StrippedPartialEq, StrippedPartialOrd,
};

#[derive(StrippedPartialEq, StrippedEq, StrippedPartialOrd, StrippedOrd, StrippedHash)]
pub struct Node {
    #[locspan(stripped)]
    pub value: String,
    #[locspan(ignore)]
    pub location: locspan::Span,
}

pub fn compare(left: &Node, right: &Node) -> std::cmp::Ordering {
    locspan::StrippedOrd::stripped_cmp(left, right)
}
