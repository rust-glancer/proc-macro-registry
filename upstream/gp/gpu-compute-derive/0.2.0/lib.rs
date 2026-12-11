#[repr(C)]
#[derive(gpu_compute_derive::ShaderType)]
pub struct Synth {
    pub first: u32,
    pub values: [f32; 3],
}
