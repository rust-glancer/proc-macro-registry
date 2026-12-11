use glsl_layout::{vec4, Uniform};

#[derive(Clone, Copy, Uniform)]
pub struct Material {
    pub opacity: f32,
    vector: vec4,
}

pub fn aligned(value: &Material) -> <Material as Uniform>::Std140 {
    value.std140()
}
