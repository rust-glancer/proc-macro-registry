use luminance::shader::{types::Vec4, Uniform};
use luminance::{Semantics, UniformInterface, Vertex};

#[derive(Clone, Copy, Debug, Semantics)]
pub enum Inputs {
    #[sem(name = "position", repr = "[f32; 3]", wrapper = "VertexPosition")]
    Position,
    #[sem(name = "color", repr = "[f32; 4]", wrapper = "VertexColor")]
    Color,
}

#[derive(Clone, Copy, Vertex)]
#[vertex(sem = "Inputs")]
pub struct Label {
    pub position: VertexPosition,
    pub color: VertexColor,
}

#[derive(UniformInterface)]
pub struct Interface {
    pub phase: Uniform<f32>,
    #[uniform(name = "canvas_size", unbound)]
    pub size: Uniform<Vec4<f32>>,
}
