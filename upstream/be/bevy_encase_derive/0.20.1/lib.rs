use bevy::render::render_resource::{ShaderSize, ShaderType};

#[derive(ShaderType)]
pub struct Uniforms {
    pub power: f32,
    pub scale: f32,
}

pub fn size() -> u64 {
    Uniforms::SHADER_SIZE.get()
}
