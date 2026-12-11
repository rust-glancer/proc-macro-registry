#[macro_log_macros::param]
pub fn increase(n: u32) -> u32 {
    n + 1
}

#[macro_log_macros::debug]
pub fn decrease(n: u32) -> u32 {
    n.saturating_sub(1)
}

#[macro_log::debug]
pub fn add(left: u32, right: u32) -> u32 {
    left + right
}
