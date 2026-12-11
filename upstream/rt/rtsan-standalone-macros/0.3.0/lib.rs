use rtsan_standalone::{blocking, no_sanitize_realtime, nonblocking};

#[nonblocking]
pub fn process(value: u32) -> u32 {
    value + 1
}

#[blocking]
pub fn read_file() {
    let _ = std::fs::metadata("Cargo.toml");
}

#[no_sanitize_realtime]
pub fn report() {
    println!("report");
}
