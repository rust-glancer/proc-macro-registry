use miku_best_friend_macro_utils::{Builder, debug_println, unit};

#[derive(Builder)]
pub struct Report {
    name: String,
    count: u32,
}

#[unit]
pub struct Count(u32);

pub fn debug_count(count: u32) -> u32 {
    debug_println!(count)
}
