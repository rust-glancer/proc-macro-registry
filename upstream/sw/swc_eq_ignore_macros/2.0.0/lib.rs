use swc_common::{EqIgnoreSpan, Span, TypeEq};

pub struct Metadata;

#[derive(TypeEq)]
pub struct TypeNode {
    #[not_type]
    pub metadata: Metadata,
    #[use_eq]
    pub category: u32,
    #[use_eq_ignore_span]
    pub span: Span,
}

#[derive(EqIgnoreSpan)]
pub enum Node {
    Leaf(#[not_spanned] u32, Span),
    Empty,
}

pub fn comparable_types(a: &TypeNode, b: &TypeNode) -> bool {
    a.type_eq(b)
}

pub fn comparable_nodes(a: &Node, b: &Node) -> bool {
    a.eq_ignore_span(b)
}
