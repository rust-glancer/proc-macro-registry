use cubecl::prelude::*;

#[cube]
pub fn add(a: u32, b: u32) -> u32 {
    a + b
}

#[cube(launch)]
pub fn run(#[comptime] input: u32) {
    let _ = input;
}

#[derive_cube_comptime]
pub struct Options(u32);

#[derive(AutotuneKey, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Key {
    #[autotune(name = "Batch")]
    pub batch: usize,
    #[autotune(anchor)]
    pub len: usize,
}

#[derive(CubeType, CubeLaunch, IntoRuntime, CubeTypeMut)]
pub struct Matrix {
    pub value: u32,
}

#[derive(CubeLaunch, CubeType)]
pub struct HostData {
    array: Box<[f32]>,
    #[cube(comptime)]
    tag: String,
}

pub fn launch_data(array: <Box<[f32]> as LaunchArg>::RuntimeArg, tag: String) -> HostDataLaunch {
    HostDataLaunch::new(array, tag)
}

pub fn key() -> Key {
    Key::new(8, 29)
}

pub fn host_markers(value: u32) -> comptime_type!(u32) {
    let _ = comment!("Mix the values");
    terminate!();
    comptime! { value + 1 }
}

pub fn intrinsic_host() -> u32 {
    intrinsic! { |scope| compute(scope) }
}

pub fn host_assembly(input: u32) -> u32 {
    let output: u32;
    cubecl::gpu_asm!("some.custom.ptx {} {}", out(_) output, in(_) input);
    output
}
