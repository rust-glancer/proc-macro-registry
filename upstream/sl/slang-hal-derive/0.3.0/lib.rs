use slang_hal::backend::Backend;
use slang_hal::function::GpuFunction;
use slang_hal::{Shader, ShaderArgs};

#[derive(Shader)]
#[shader(module = "operators::add", specialize = ["target::scalar"])]
pub struct GpuAdd<B: Backend> {
    pub add: GpuFunction<B>,
}

#[derive(ShaderArgs)]
pub struct Args<'a, B: Backend> {
    pub data: &'a B::Buffer<f32>,
    pub flags: (),
}
