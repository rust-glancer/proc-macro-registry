#[okstd::impls(Send, core::fmt::Debug)]
pub enum Action {
    Set(u32),
    Pair(bool, String),
}

#[okstd::log(debug)]
async fn compute(n: u32) -> u32 {
    n + 1
}

#[okstd::log(off)]
pub fn paused(n: u32) -> u32 {
    n
}

pub async fn use_logger(n: u32) -> u32 {
    compute(n).await
}
