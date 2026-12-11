use deep_flat::DeepFlatten;

#[derive(deep_flatten_derive::DeepFlatten)]
pub struct Leaf(pub i32);

pub fn values(leaf: Leaf) -> Vec<Leaf> {
    leaf.deep_flatten()
}
