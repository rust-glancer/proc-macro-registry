#[comptime::comptime_fn]
pub fn answer() -> u32 {
    [21, 21].iter().sum::<u32>()
}

pub fn checked_answer() -> u32 {
    answer()
}
