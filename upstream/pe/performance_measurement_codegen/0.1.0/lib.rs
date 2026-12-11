#[performance_measurement_codegen::performance_measurement(prefix_name = "calculator")]
pub fn sum(a: u64, b: u64) -> u64 {
    a + b
}
