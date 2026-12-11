use logging_timer::{stime, time};

#[time]
pub fn step(input: u32) -> u32 {
    input + 1
}

#[stime]
pub async fn prepare() {}
