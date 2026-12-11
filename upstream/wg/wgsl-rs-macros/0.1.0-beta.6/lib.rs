#![allow(dead_code)]

use wgsl_rs::std::{
    ReadWrite, Sampler, SamplerComparison, Storage, Texture2D, TextureDepth2D, Uniform, Wgsl,
    Workgroup, ptr, sampler, storage, texture, uniform, workgroup,
};

pub use wgsl_rs as runtime;

#[derive(Wgsl)]
struct Data {
    size: u32,
}

#[derive(Wgsl)]
#[wgsl_path(crate::runtime)]
enum Value {
    Zero,
}

uniform!(group(0), binding(1), CONFIG: u32);
storage!(group(0), binding(2), read_write, OUTPUT: [f32; 32]);
workgroup!(CACHE: [u32; 16]);
sampler!(group(0), binding(3), COLOR_SAMPLER: Sampler, unfilterable);
sampler!(group(0), binding(4), SHADOW_SAMPLER: SamplerComparison);
texture!(group(0), binding(5), COLOR: Texture2D<f32>);
texture!(group(0), binding(6), DEPTH: TextureDepth2D);

fn update(value: ptr!(private, u32)) {
    *value += 1;
}

#[wgsl_rs::wgsl(crate_path = wgsl_rs)]
mod shader {
    use wgsl_rs::std::*;

    #[compute]
    #[workgroup_size(16, 8, 1)]
    pub fn run() {}
}
