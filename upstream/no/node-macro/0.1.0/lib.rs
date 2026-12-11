pub type Node = Box<AstNode>;

pub enum AstNode {
    Number(Number),
    Literal(Text),
}

pub trait IntoNode {
    fn into_node(self) -> Node;
}

#[derive(node_macro::IntoNode)]
pub struct Number;

#[derive(node_macro::IntoNode)]
#[node_variant("Literal")]
pub struct Text;
