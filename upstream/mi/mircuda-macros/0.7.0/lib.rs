use mircuda::{DeviceBuffer, cuda_export, cuda_kernel};

cuda_export!(pub Fill = "fill"(output: &mut DeviceBuffer<f32>, value: f32));

pub fn source() -> mircuda::KernelSource {
    cuda_kernel!(
        r#"extern "C" __global__ void fill(float* output, float value) { *output = value; }"#
    )
}
