use macerator::{with_simd, Simd};

#[with_simd]
pub fn calculate<S: Simd>(value: u32) -> u32 {
    value + 1
}

#[with_simd(arch = macerator::AutoArch::new())]
pub fn pick<S: Simd>(value: u32) -> u32 {
    value
}
