use pinocchio_log::{log, log_cu_usage};

#[log_cu_usage]
pub fn run(value: u64) -> u64 {
    log!("ready");
    log!(96, "{}", value);
    value + 1
}

#[log_cu_usage]
pub fn echo<T: Copy>(value: T) -> T {
    value
}
