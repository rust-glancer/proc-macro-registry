#[derive(ugli_derive::Uniforms)]
pub struct Globals {
    pub opacity: f32,
}

#[derive(ugli_derive::Vertex)]
#[repr(C)]
pub struct Vertex {
    pub x: f32,
    pub y: f32,
}
