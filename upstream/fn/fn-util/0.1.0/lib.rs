use fn_util::{bench, pause};

const BENCH_FLAG: &str = "REPORT_BENCHMARK";

#[bench]
pub fn double(value: u32) -> u32 {
    value * 2
}

#[pause(both)]
pub fn add_one(value: u32) -> u32 {
    value + 1
}
