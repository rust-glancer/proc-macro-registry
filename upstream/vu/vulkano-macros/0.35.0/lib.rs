use vulkano::buffer::BufferContents;
use vulkano::pipeline::graphics::vertex_input::{Vertex, VertexBufferDescription};

#[repr(C)]
#[derive(BufferContents, Vertex)]
pub struct Mesh {
    #[format(R32_SFLOAT)]
    #[name("point", "position")]
    x: f32,
}

pub fn check() -> VertexBufferDescription {
    let _ = Mesh::LAYOUT;
    Mesh::per_instance_with_divisor(2)
}
