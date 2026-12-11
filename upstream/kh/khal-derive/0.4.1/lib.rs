use khal::{Shader, ShaderArgs, ShaderArgsType};
use khal_std::macros::{spirv, spirv_bindgen};

#[spirv_bindgen(ReadKernel)]
#[spirv(compute(threads(1)))]
pub fn read_kernel(#[spirv(storage_buffer, descriptor_set = 0, binding = 0)] input: &[u32]) {
    let _ = input.first();
}

static SPIRV_DIR: khal::re_exports::include_dir::Dir<'static> =
    khal::re_exports::include_dir::Dir::new("", &[]);

#[derive(Shader)]
pub struct Shaders {
    #[entry_point = "read_kernel"]
    pub read: ReadKernel,
}

#[derive(ShaderArgs)]
#[workgroup_size(8, 4)]
pub struct ManualArgs<'a> {
    #[storage(set = 0, index = 0)]
    pub data: khal::backend::GpuBufferSlice<'a, u32>,
    #[push_constant]
    pub offset: u32,
}

pub fn workgroup_size() -> [u32; 3] {
    ManualArgs::WORKGROUP_SIZE
}
