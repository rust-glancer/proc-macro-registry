use flamer::{flame, noflame};

#[flame]
pub fn increment(count: u32) -> u32 {
    count + 1
}

#[flame("server", "work")]
pub async fn fetch() -> u32 {
    increment(9)
}

#[flame]
#[inline]
#[noflame]
pub fn plain() -> u32 {
    1
}
