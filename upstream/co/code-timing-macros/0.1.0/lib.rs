use code_timing_macros::{time_function, time_snippet};

#[time_function("compute")]
pub async fn compute() -> u32 {
    42
}

pub fn double(value: u32) -> u32 {
    time_snippet!("double", { value * 2 })
}
