use partial_ref::{IntoPartialRef, PartialRef};
use partial_ref_derive::PartialRefTarget;

partial_ref::part!(pub Colors: Vec<usize>);
partial_ref::part!(pub Weights: Vec<f32>);

#[derive(PartialRefTarget)]
pub struct Graph {
    #[part(Colors)]
    pub colors: Vec<usize>,
    #[part(Weights)]
    pub weights: Vec<f32>,
}

pub fn first_color(graph: &Graph) -> Option<usize> {
    graph.into_partial_ref().part(Colors).first().copied()
}
