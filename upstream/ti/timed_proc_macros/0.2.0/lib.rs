use std::time::Duration;

#[timed::timed]
pub fn add(n: u32) -> u32 {
    n + 1
}

#[timed::timed(duration(disabled = true))]
pub async fn quiet() -> u32 {
    add(3)
}

fn record(_: &str, _: &str, _: Duration) {}

#[timed::timed(duration(printer = "record"))]
pub fn work() -> i32 {
    42
}
