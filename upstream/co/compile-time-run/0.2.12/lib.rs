#[cfg(unix)]
pub const OUTPUT: &str = compile_time_run::run_command_str!("echo", "hello");

#[cfg(unix)]
pub const OUTPUT_BYTES: &[u8] = compile_time_run::run_command!("echo", "hello");
