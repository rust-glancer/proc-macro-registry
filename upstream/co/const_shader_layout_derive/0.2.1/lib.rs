#[repr(C, align(16))]
#[derive(
    const_shader_layout_derive::ShaderLayoutCompat,
    const_shader_layout_derive::ShaderLayoutCompatArrayElement,
)]
pub struct Coordinate {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

#[repr(C)]
#[derive(const_shader_layout_derive::ShaderLayout)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}
