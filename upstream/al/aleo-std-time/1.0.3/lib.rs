use aleo_std::prelude::time;

#[time]
pub fn work(value: u32) -> u32 {
    value + 1
}

#[time("never")]
#[inline]
pub async fn query() -> u32 {
    std::future::ready(7).await
}

#[time("info")]
pub fn load() -> u32 {
    work(8)
}
