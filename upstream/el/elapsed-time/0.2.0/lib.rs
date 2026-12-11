use elapsed_time::elapsed;

#[elapsed]
pub fn calculate(value: u32) -> u32 {
    if value == 0 {
        return 1;
    }
    value * 2
}

#[elapsed]
pub fn timed_identity<T: Clone>(value: T) -> T
where
    T: std::fmt::Debug,
{
    value
}
