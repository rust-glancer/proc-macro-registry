use std::alloc::System;

#[hotpath::main(
    percentiles = [50, 99.9],
    allocator = System,
    format = "none",
    threads_limit = 3
)]
fn main() {
    let _ = next();
}

#[hotpath_macros::measure(log = true, future = true, label = "witness_fetch")]
async fn fetch() -> u32 {
    3
}

#[hotpath::future_fn(log = false)]
async fn next() -> u32 {
    fetch().await
}
