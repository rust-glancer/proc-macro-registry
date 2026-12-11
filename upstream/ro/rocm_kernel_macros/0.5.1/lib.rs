use rocm_kernel_macros::amdgpu_kernel_init;

amdgpu_kernel_init!(path = "demo", gfx = "gfx1103", dir = "gpu_kernels");

pub fn host_helpers(mut sample: u32) -> (u32, u32) {
    let item = workitem_id_x();
    let group = workgroup_id_y();
    let value = read_by_workitem_id_x(&sample);
    write_by_workgroup_id_y(&mut sample, value);
    (item, group)
}
