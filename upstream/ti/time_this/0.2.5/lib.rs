use time_this::{time, time_this};

#[time_this]
pub fn calculate(value: u32) -> u32 {
    value * 2
}

pub fn measured(value: u32) -> u32 {
    time!(calculate(value))
}
