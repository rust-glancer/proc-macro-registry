use wesl_macros::{query, query_mut};

pub struct Leaf {
    pub name: String,
}

pub enum Node {
    Leaf(Leaf),
    Other,
}

pub struct Module {
    pub nodes: Vec<Node>,
}

pub fn names(module: &Module) -> impl Iterator<Item = &String> {
    query!(module.nodes.[].Node::Leaf.name)
}

pub fn names_mut(module: &mut Module) -> impl Iterator<Item = &mut String> {
    query_mut!(module.nodes.[].Node::Leaf.name)
}

pub fn tuple_field(value: &(u32, String)) -> impl Iterator<Item = &String> {
    query!(value.1)
}

pub fn tuple_field_mut(value: &mut (u32, String)) -> impl Iterator<Item = &mut String> {
    query_mut!(value.1)
}
