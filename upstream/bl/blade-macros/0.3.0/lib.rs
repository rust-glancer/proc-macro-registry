#[derive(blade_macros::ShaderData)]
pub struct ShaderParams {
    pub sampler: blade_graphics::Sampler,
}

#[derive(blade_macros::Vertex)]
pub struct VertexPoint {
    pub position: [f32; 3],
}

#[derive(blade_macros::Flat)]
pub struct FlatData<'a> {
    pub value: &'a [u16],
}

#[derive(blade_macros::Flat, Clone, Copy)]
#[repr(transparent)]
pub struct Handle(pub u32);

#[derive(blade_macros::AsPrimitive)]
#[repr(u32)]
pub enum Flag {
    Off,
    On,
}
