pub type Image2d = spirv_std::Image!(2D, type = f32, sampled);

#[derive(spirv_std_macros::ScalarComposite)]
pub struct Pair {
    pub x: f32,
    pub y: f32,
}

#[spirv_std::spirv(compute(threads(1, 1, 1)))]
pub fn shader() {
    spirv_std_macros::debug_printf!("%f", 1.0f32);
    spirv_std_macros::debug_printfln!("%d", 1i32);
}
