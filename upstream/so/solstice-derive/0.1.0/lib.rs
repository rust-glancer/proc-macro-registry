use solstice::shader::{UniformGetter, UniformLocation};
use solstice::vertex::{Vertex, VertexFormat};

#[derive(solstice_derive::Uniform)]
pub struct Transform {
    #[location]
    location: Option<UniformLocation>,
}

#[derive(solstice_derive::Shader)]
pub struct Config {
    #[uniform]
    transform: Transform,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, solstice_derive::Vertex)]
pub struct V {
    position: [f32; 2],
    texture: [f32; 2],
}

pub fn inspect(config: &Config) -> (&Transform, &'static [VertexFormat]) {
    (config.get_uniform(), V::build_bindings())
}
