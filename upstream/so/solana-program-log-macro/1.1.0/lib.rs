use solana_program_log::{log, log_cu_usage};

pub fn report(count: u32) {
    log!("recorded");
    log!("count: {}", count);
}

#[log_cu_usage]
pub fn instrumented(value: u32) -> u32 {
    value + 1
}

#[log_cu_usage(crate = solana_program_log)]
pub fn renamed() {
    solana_program_log_macro::log!(solana_program_log, "done");
}
