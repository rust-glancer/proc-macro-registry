use canbench_rs::{bench, BenchResult};

#[bench]
pub fn simple() {
    std::hint::black_box(17);
}

#[bench(raw)]
pub fn raw_result() -> BenchResult {
    canbench_rs::bench_fn(|| std::hint::black_box(17))
}

pub fn query() -> fn() -> BenchResult {
    __canbench__simple
}
